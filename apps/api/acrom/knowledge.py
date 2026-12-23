"""Le Space Knowledge : l'ensemble des infos du projet, publiables comme un site de documentation (VitePress).

Chaque projet en a un, créé avec lui. Ses fichiers Markdown citent les autres Spaces avec `{{space:fichier#fact}}`
au lieu de recopier, donc le site montre toujours la valeur d'aujourd'hui. La publication prend les fichiers lisibles par tous :
ce qui est protégé en lecture reste dehors, et une valeur qui ne se résout pas n'est jamais inventée.
"""
import json
import logging
import re
import secrets
import threading
from collections import OrderedDict

from . import artefacts as A
from . import db
from . import files as F
from . import projects as P
from . import protection, refs

PAGE = re.compile(r"\.md$", re.I)
SKIP = re.compile(r"(^|/)(SPACE\.md|\.[^/]+)(/|$)")  # la fiche du Space et les dossiers cachés ne se publient pas
HOLE = "[non publié]"


def space_of(project: str) -> str | None:
    """Le Space Knowledge du projet (il n'y en a qu'un)."""
    known = P.known_projects().get(project) or {}
    return next((s["key"] for s in known.get("spaces", []) if s["type"] == "Knowledge"), None)


def _title(path: str, text: str) -> str:
    m = re.search(r"^#[ \t]+(\S.*)$", text, re.M)
    return (m.group(1).strip() if m else path.rsplit("/", 1)[-1][:-3].replace("-", " ").replace("_", " ")).strip()


def _clean(text: str) -> str:
    """Pas de `{{` dans le Markdown publié : VitePress les lirait comme du code."""
    return P._redact(text).replace("{{", "&#123;&#123;")


def pages(project: str, space: str) -> tuple[list[dict], list[str], list[str]]:
    """(pages publiables, fichiers gardés privés, références sans valeur)."""
    folder = F.space_dir(project, space)
    from . import wiki  # importé ici : wiki lit ce module

    out: list[dict] = []
    private: list[str] = []
    broken: list[str] = []
    public: dict[str, str] = {}
    withheld = _withheld(project, space)
    for e in F.listing(folder):
        p = e["path"]
        if e["folder"] or not PAGE.search(p) or SKIP.search(p):
            continue
        if p in withheld or protection.locked(project, space, "read", p):  # même une page écrite avant la protection
            private.append(p)
            continue
        public[p] = (folder / p).read_text("utf-8", "replace")
    idx = wiki._index(public)  # un lien [[...]] ne mène qu'à une page publiée
    for p, raw in public.items():
        text, _, bad = refs.render(project, space, raw, reader="")  # publié : rien de protégé, même du Space lui-même
        broken += [f"{p} : {b}" for b in bad]
        for b in bad:  # une référence refusée ou inconnue ne laisse pas sa syntaxe dans le site
            text = text.replace(b.split(" (")[0], HOLE)
        text = wiki.publish(text, idx, public)
        out.append({"path": p, "title": _title(p, text), "content": _clean(text)})
    return out, private, broken


def _sidebar(items: list[dict]) -> list[dict]:
    """Les pages à la racine, puis une rubrique par dossier."""
    root = [{"text": i["title"], "link": "/" + i["path"][:-3]} for i in items if "/" not in i["path"]]
    groups: OrderedDict[str, list[dict]] = OrderedDict()
    for i in items:
        if "/" in i["path"]:
            groups.setdefault(i["path"].split("/", 1)[0], []).append({"text": i["title"], "link": "/" + i["path"][:-3]})
    return root + [{"text": k.replace("-", " ").replace("_", " "), "items": v} for k, v in groups.items()]


def site(project: str) -> dict:
    """Les sources d'un site VitePress, prêtes à déposer dans un dépôt ou à déployer."""
    space = space_of(project)
    if not space:
        raise LookupError("Ce projet n'a pas de Space Knowledge")
    items, private, broken = pages(project, space)
    name = P.project_name(project) or project
    home = next((i for i in items if i["path"].lower() in ("index.md", "readme.md")), None)
    files = [{"path": i["path"], "content": i["content"]} for i in items if i is not home]
    files.append({"path": "index.md", "content": home["content"] if home else f"# {name}\n\n" + "\n".join(f"- [{i['title']}](/{i['path'][:-3]})" for i in items) + "\n"})
    side = _sidebar([i for i in items if i is not home])
    cfg = {"title": name, "themeConfig": {"sidebar": side}}
    files.append({"path": ".vitepress/config.mjs", "content": "export default " + json.dumps(cfg, ensure_ascii=False, indent=1) + "\n"})
    files.append({"path": "package.json", "content": json.dumps({"private": True, "scripts": {"build": "vitepress build"}, "devDependencies": {"vitepress": "^1.0.0"}}, indent=1) + "\n"})
    return {"space": space, "files": files, "pages": len(items), "private": private, "broken": broken, "menu": side}


# ---- la collecte : le Space Knowledge se nourrit des harnais, de l'historique et des contrats des autres Spaces

START, END = "<!-- auto:start -->", "<!-- auto:end -->"
AUTO = re.compile(re.escape(START) + r".*?" + re.escape(END), re.S)


def _chief(project: str, space: str) -> str:
    known = (P.known_projects().get(project) or {}).get("spaces", [])
    return next((f"THREE-{s['name']}" for s in known if s["key"] == space), "THREE-Knowledge")


def _page(s: dict) -> str:
    """La page du Knowledge qui rassemble le harnais d'un Space."""
    rubric = "Réseaux et stats" if s["type"] == "Communication" else "Spaces"
    return f"{rubric}/" + re.sub(r"[^\w .-]", "_", s["name"]).strip() + ".md"


def _withheld(project: str, own: str) -> set[str]:
    """Les pages du Knowledge qui viennent d'un Space protégé en lecture : elles ne se publient jamais, même écrites avant la protection."""
    known = (P.known_projects().get(project) or {}).get("spaces", [])
    return {_page(s) for s in known if s["key"] != own and protection.locked(project, s["key"], "read", type_=s["type"])}


def _retire(folder, path: str) -> bool:
    """Retire le bloc automatique d'une page. Ce qui est écrit à la main reste ; une page qui n'avait que le bloc va à la corbeille."""
    full = folder / path
    if not full.exists():
        return False
    text = full.read_text("utf-8")
    if not AUTO.search(text):
        return False  # reprise à la main : on n'y touche pas (elle n'est pas publiée tant que sa source est protégée)
    rest = AUTO.sub("", text, count=1).strip()
    if not rest or re.fullmatch(r"#[^\n]*", rest):
        F.trash(folder, path)
    else:
        F.save(folder, path, rest + "\n")
    return True


def _sources(project: str, own: str) -> list[dict]:
    """Les autres Spaces du projet, sauf ceux dont la lecture est protégée : leur contenu ne sort pas de chez eux."""
    known = (P.known_projects().get(project) or {}).get("spaces", [])
    return [s for s in known if s["key"] != own and not protection.locked(project, s["key"], "read", type_=s["type"])]


def _readable(project: str, space: str, path: str) -> bool:
    return not SKIP.search(path) and not protection.locked(project, space, "read", path)


def _rules(folder) -> str:
    f = folder / "SPACE.md"
    found = re.search(r"## Objectif et règles\n([\s\S]*?)\n\n## Chiffres", f.read_text("utf-8")) if f.exists() else None
    return F._SPECS.sub("", found.group(1)).strip() if found else ""


def _harness(project: str, s: dict) -> str:
    folder = F.space_dir(project, s["key"])
    rules = _rules(folder)
    lines = [f"Type : {s['type']}", ""]
    if rules and not rules.startswith("(à remplir"):
        lines += ["## Objectif et règles", "", rules, ""]
    arts = [a for a in A.in_space(project, s["key"]) if _readable(project, s["key"], a["path"])]
    if arts:
        lines += ["## Fichiers", ""] + [f"- {a['path']} : {'stable' if a['stable_version'] else 'brouillon'}" for a in arts] + [""]
    facts = [(a["path"], f) for a in arts for f in A.facts(a["id"]) if f["status"] == "stable" and not protection.locked(project, s["key"], "read", a["path"], f["name"])]
    if facts:
        lines += ["## Faits validés", ""] + [f"- **{f['name']}** ({path}) : {f['value']}" for path, f in facts] + [""]
    return P._redact("\n".join(lines))


def _history(project: str, sources: list[dict]) -> str:
    """Les missions des chefs de Space et de TWO, sauf celles des Spaces protégés en lecture."""
    hidden = {f"THREE-{s['name']}" for s in (P.known_projects().get(project) or {}).get("spaces", []) if s not in sources}
    rows = [m for m in db.all_("select level, agent_name, task, status, created_at, summary from missions where project_id=? and level in ('two','three') and task is not null order by created_at desc limit 300", project)
            if m["agent_name"] not in hidden and m["agent_name"] != _chief(project, space_of(project) or "")]
    if not rows:
        return "Rien n'a encore été fait dans ce projet."
    return "\n".join(f"- {m['created_at'][:10]} · {m['agent_name']} · {m['status']} · {' '.join(m['task'].split())[:140]}" for m in rows[:100])


def _changelog(project: str, sources: list[dict]) -> str:
    keys = {s["key"] for s in sources}
    rows = [r for r in db.all_("select a.space, a.path, v.ts, v.author from artefacts a join artefact_versions v on v.artefact_id=a.id and v.version=a.stable_version "
                               "where a.project=? and a.deleted=0 and a.stable_version is not null order by v.ts desc limit 300", project)
            if r["space"] in keys and _readable(project, r["space"], r["path"])]
    if not rows:
        return "Aucun fichier n'est encore stable."
    names = {s["key"]: s["name"] for s in sources}
    out: list[str] = []
    day = ""
    for r in rows:
        if r["ts"][:10] != day:
            day = r["ts"][:10]
            out += ["", f"### {day}", ""]
        out.append(f"- {names[r['space']]} : {r['path']} est passé en stable ({r['author']})")
    return "\n".join(out).strip()


def _contract(project: str, sources: list[dict]) -> str | None:
    """Le contrat d'interface : les routes de la description OpenAPI du projet, si elle existe."""
    for s in sources:
        folder = F.space_dir(project, s["key"])
        for e in F.listing(folder):
            if e["folder"] or not re.search(r"(^|/)openapi[^/]*\.json$", e["path"], re.I) or not _readable(project, s["key"], e["path"]):
                continue
            try:
                spec = json.loads((folder / e["path"]).read_text("utf-8"))
                rows = [f"| {m.upper()} | `{path}` | {op.get('summary', '')} |" for path, ops in (spec.get("paths") or {}).items() for m, op in ops.items() if isinstance(op, dict)]
            except (ValueError, AttributeError):
                continue
            if rows:
                return f"Source : {s['name']} / {e['path']}\n\n| Méthode | Route | Rôle |\n|---|---|---|\n" + "\n".join(rows)
    return None


def _brand(project: str, sources: list[dict]) -> str | None:
    """La charte de marque : elle cite le fichier du Space qui la tient, donc montre toujours celle d'aujourd'hui."""
    for s in sources:
        for a in A.in_space(project, s["key"]):
            if a["path"].rsplit("/", 1)[-1].lower() == "design_system.md" and _readable(project, s["key"], a["path"]):
                return "{{" + f"{s['key']}:{a['path']}" + "}}"
    return None


def _text(folder, path: str, title: str, body: str) -> tuple[str, str | None] | None:
    """Le texte que la page aurait, ou None si elle ne doit pas changer (déjà à jour, ou reprise à la main sans bloc automatique)."""
    full = folder / path
    block = f"{START}\n{body.rstrip()}\n{END}"
    if not full.exists():
        return f"# {title}\n\n{block}\n", None
    before = full.read_text("utf-8")
    if not AUTO.search(before):
        return None  # la page a été reprise à la main : on n'y touche plus
    text = AUTO.sub(lambda _: block, before, count=1)
    return None if text == before else (text, before)


_busy = threading.local()


def auto(project: str, agent: str = "") -> None:
    """Appelé quand un Space finit un travail ou qu'un fichier passe en stable : le Space Knowledge se met à jour seul. Jamais bloquant pour l'appelant."""
    if getattr(_busy, "on", False) or agent.startswith("SIX-"):
        return
    own = space_of(project)
    if not own or agent == _chief(project, own):
        return
    _busy.on = True
    try:
        collect(project)
    except Exception:
        logging.getLogger(__name__).exception("mise à jour du Space Knowledge en échec")
    finally:
        _busy.on = False


def collect(project: str) -> dict:
    """Le chef du Space Knowledge confie à SIX, sans modèle, de rassembler ce que les autres Spaces savent. Les pages restent des brouillons.
    S'il n'y a rien de nouveau, rien n'est écrit et aucune mission n'est créée."""
    own = space_of(project)
    if not own:
        raise LookupError("Ce projet n'a pas de Space Knowledge")
    chief = _chief(project, own)
    worker = "SIX-" + chief.removeprefix("THREE-")  # un Worker porte le nom de son Space, comme son chef
    folder = F.space_dir(project, own)
    sources = _sources(project, own)
    plan: list[tuple[str, str, str]] = []
    for s in sources:
        plan.append((_page(s), s["name"], _harness(project, s)))
    plan += [("Historique.md", "Historique", _history(project, sources)), ("Changelog.md", "Changelog", _changelog(project, sources))]
    for path, title, body in (("Design/Charte-de-marque.md", "Charte de marque", _brand(project, sources)), ("Interfaces/Contrat-d-interface.md", "Contrat d'interface", _contract(project, sources))):
        if body:
            plan.append((path, title, body))
    todo = [(path, text) for path, title, body in plan if (text := _text(folder, path, title, body))]
    planned = {p for p, _, _ in plan}
    # Ce qu'une source protégée (ou disparue) avait donné avant : on le retire.
    stale = [p for p in sorted(_withheld(project, own) | {"Design/Charte-de-marque.md", "Interfaces/Contrat-d-interface.md"} - planned)
             if (folder / p).exists() and AUTO.search((folder / p).read_text("utf-8"))]
    if not todo and not stale:
        return {"space": own, "written": [], "removed": [], "mission": None}
    parent = db.create_mission(project, "three", chief, chief, "Mettre à jour la connaissance du projet", verifier="Toi")
    work = db.create_mission(project, "six", worker, chief, "Rassembler les harnais, l'historique et les contrats des Spaces", verifier=chief, parent=parent)
    written: list[str] = []
    removed: list[str] = []
    try:
        with A.acting(worker, work):
            for path, (text, _) in todo:
                F.save(folder, path, text)
                written.append(path)
            removed = [p for p in stale if _retire(folder, p)]
        db.mission_event(work, "done", worker)
        db.set_mission(work, status="done", ended_at=db.now(), summary=f"{len(written)} page(s) mises à jour, {len(removed)} retirée(s)")
        db.mission_event(parent, "checked", chief, f"{len(written)} page(s) rassemblées par {worker}, {len(removed)} retirée(s)")
        db.set_mission(parent, status="waiting", summary=", ".join(written + removed)[:300])
    except Exception:
        db.set_mission(work, status="blocked", ended_at=db.now())
        db.set_mission(parent, status="blocked", ended_at=db.now())
        raise
    return {"space": own, "written": written, "removed": removed, "mission": parent}


# ---- la publication : le site VitePress part en ligne, la personne reçoit une adresse à partager


def published(project: str) -> dict:
    """Où la documentation est en ligne : l'adresse Vercel, et le jeton de l'adresse d'Acrom."""
    vercel = db.one("select url, ts, pages from docs_sites where project=?", project) or {}
    own = db.one("select token, ts from docs_public where project=?", project) or {}
    return {**vercel, **({"token": own["token"], "acromTs": own["ts"]} if own else {})}


def publish(project: str, target: str = "acrom", by: str = "Toi") -> dict:
    """Met la documentation en ligne, là où la personne l'a choisi : « acrom » (une adresse de cette instance) ou « vercel ».
    Le geste de la personne est la validation : rien ne part seul."""
    from . import human

    own = space_of(project)
    if not own:
        raise LookupError("Ce projet n'a pas de Space Knowledge")
    collect(project)  # le site reprend ce que les autres Spaces savent aujourd'hui
    out = site(project)
    if not out["pages"]:
        raise ValueError("Rien à publier : aucun fichier lisible par tous")
    name = P.project_name(project) or project
    chief = _chief(project, own)
    mission = db.create_mission(project, "three", chief, by, f"Publier la documentation de {name}", verifier=by)
    if target == "vercel":
        step = human.publish_docs(project, name, out["files"])
    else:
        token = (db.one("select token from docs_public where project=?", project) or {}).get("token") or secrets.token_urlsafe(16)
        pages = {f["path"][:-3]: f["content"] for f in out["files"] if f["path"].endswith(".md")}
        db.run("insert into docs_public(project,token,ts,pages) values(?,?,?,?) on conflict(project) do update set token=excluded.token, ts=excluded.ts, pages=excluded.pages",
               project, token, db.now(), json.dumps({"name": name, "pages": pages, "menu": out["menu"]}, ensure_ascii=False))
        step = {"name": "Adresse d'Acrom", "ok": True, "kind": "site", "detail": "en ligne", "token": token}
    db.mission_event(mission, "published" if step["ok"] else "blocked", chief, step["detail"])
    db.set_mission(mission, status="done" if step["ok"] else "blocked", ended_at=db.now(), summary=f"{step['detail']} {step.get('url', '')}".strip()[:300])
    if target == "vercel" and step["ok"] and step.get("url"):
        db.run("insert into docs_sites(project,url,ts,pages) values(?,?,?,?) on conflict(project) do update set url=excluded.url, ts=excluded.ts, pages=excluded.pages", project, step["url"], db.now(), out["pages"])
    return {**step, "pages": out["pages"], "private": len(out["private"])}


# ---- l'adresse d'Acrom : la documentation publiée est servie en lecture seule, à qui connaît l'adresse

_PAGE_CSS = ("body{margin:0;display:flex;font:16px/1.6 system-ui,sans-serif;color:#222}nav{width:240px;flex:none;padding:20px;border-right:1px solid #ddd;min-height:100vh;box-sizing:border-box}"
             "nav a{display:block;color:#444;text-decoration:none;padding:3px 0}nav b{display:block;margin-top:14px}main{max-width:760px;padding:24px 32px}"
             "table{border-collapse:collapse}td,th{border:1px solid #ccc;padding:4px 8px}code{background:#f3f3f3;padding:1px 4px}pre{background:#f3f3f3;padding:10px;overflow:auto}")


def _relative(text: str, depth: int) -> str:
    """Les liens de pages sont écrits depuis la racine (/Page) : on les rend relatifs, pour qu'ils marchent derrière n'importe quel préfixe."""
    up = "../" * depth
    return re.sub(r"\]\(/([^)]*)\)", lambda m: f"]({up}{m.group(1)})", text)


def render_public(token: str, path: str) -> str | None:
    """La page HTML demandée de la documentation publiée, ou None. Le HTML brut du Markdown est refusé : tout y est échappé."""
    from html import escape
    from urllib.parse import quote

    from markdown_it import MarkdownIt

    row = db.one("select pages from docs_public where token=?", token)
    if not row:
        return None
    data = json.loads(row["pages"])
    key = path.strip("/")
    key = key[:-5] if key.endswith(".html") else key
    pages = data["pages"]
    text = pages.get(key or "index")
    if text is None:
        return None
    depth = key.count("/")
    up = "../" * depth

    def menu(items: list[dict]) -> str:
        return "".join(f"<b>{escape(i['text'])}</b>{menu(i['items'])}" if "items" in i else f"<a href=\"{up}{quote(i['link'].lstrip('/'))}\">{escape(i['text'])}</a>" for i in items)

    body = MarkdownIt("commonmark", {"html": False}).enable("table").render(_relative(text, depth))
    return (f"<!doctype html><html lang=\"fr\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>{escape(data['name'])}</title>"
            f"<style>{_PAGE_CSS}</style><nav><a href=\"{up or './'}\"><b>{escape(data['name'])}</b></a>{menu(data['menu'])}</nav><main>{body}</main></html>")
