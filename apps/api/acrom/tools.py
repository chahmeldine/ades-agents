"""Les outils des agents. Chaque niveau ne reçoit que les siens ; tout chemin est confiné au Space."""
import ipaddress
import json
import re
import shutil
import socket
import tempfile
import time
from pathlib import Path
from urllib.parse import urlparse

import httpx

from . import artefacts as A
from . import files as F
from . import protection
from . import reactive
from . import refs
from .db import one, say
from .llm import Tool

from .spacetypes import LEGACY_PROTECTED as PROTECTED  # noqa: E402  (anciens Spaces Legal et Finance : protégés tant que la personne ne change rien)


def read_locked(space: dict) -> bool:
    """Lecture protégée : les autres Spaces ne le voient pas. Le réglage vient de protection.annotate ; sans lui, l'ancienne règle."""
    p = space.get("protect")
    return bool(p["read"]) if p else bool(PROTECTED.search(space["type"]) or PROTECTED.search(space["key"]))


def write_locked(space: dict) -> bool:
    """Écriture protégée : rien n'y devient stable, rien n'y est modifié de l'extérieur sans la personne."""
    p = space.get("protect")
    return bool(p["write"]) if p else bool(PROTECTED.search(space["type"]) or PROTECTED.search(space["key"]))


def is_protected(space: dict) -> bool:
    return read_locked(space) or write_locked(space)


def mark(written: dict, path: str, **spot) -> None:
    written[path] = {**written.get(path, {}), "path": path, **{k: v for k, v in spot.items() if v}}


def _first_change(before: str, after: str) -> int:
    a, b = before.split("\n"), after.split("\n")
    i = 0
    while i < len(a) and i < len(b) and a[i] == b[i]:
        i += 1
    return i + 1


def read_tools(folder: Path, seen: set | None = None) -> list[Tool]:
    def read(a: dict) -> str:
        text = F.extract_text(F.inside(folder, a["path"]))[:40000]
        if seen is not None:
            seen.add(a["path"])
        return text

    return [
        Tool("list_files", "Liste les fichiers du Space.", {}, lambda a: "\n".join(e["path"] + ("/" if e["folder"] else "") for e in F.listing(folder)) or "(aucun fichier)"),
        Tool("read_file", "Lit un fichier (texte, PDF, Word, Excel).", {"path": "texte"}, read),
    ]


def visible_files(project: str, reader: str, space: str) -> list[str]:
    """Les fichiers d'un Space que `reader` a le droit de voir, dossiers compris."""
    return [e["path"] + ("/" if e["folder"] else "") for e in F.listing(F.space_dir(project, space)) if not protection.hidden(project, reader, space, e["path"])]


def read_published(project: str, space: str, path: str, pinned: int | None = None, reader: str = "") -> str:
    """Ce qu'un Space donne à lire : la version stable si elle existe, sinon le brouillon, signalé."""
    path = protection.canonical(project, space, path)
    if protection.hidden(project, reader, space, path):
        raise ValueError("Protégé en lecture")
    full = F.inside(F.space_dir(project, space), path)
    a = A.adopt(project, space, path, full)
    if not a or not a["version"]:
        return F.extract_text(full)[:40000]
    version, stable = (pinned, True) if pinned else A.published(a)
    if version == a["version"] and full.exists():
        text = F.extract_text(full)
    else:
        with tempfile.TemporaryDirectory(prefix="acrom-art-") as tmp:
            f = Path(tmp) / f"v{Path(path).suffix}"
            f.write_bytes(A.content_of(a["id"], version))
            text = F.extract_text(f)
    facts = [x for x in A.facts(a["id"]) if not protection.hidden(project, reader, space, path, x["name"])]
    # La version servie à tous montre les valeurs d'aujourd'hui ; une version choisie (lien figé) garde celles de son époque.
    row = one("select ts from artefact_versions where artefact_id=? and version=?", a["id"], version) if pinned else None
    when = row["ts"] if row else None
    text, used, _ = refs.render(project, space, text, when, reader)  # {{chemin#fact}} : la valeur d'aujourd'hui, jamais une valeur recopiée
    if not pinned:
        for u in used:  # ce document dépend de ces facts : s'ils changent, ce qu'il a servi à produire est à revoir
            reactive.record_read(u["artefact"], u["artefact"]["version"], only=u["fact"]["name"] if u["fact"] else None)  # sans fact : le fichier entier
    if not pinned:  # un lien figé a choisi sa version : la source peut changer sans le toucher
        reactive.record_read(a, version)  # ce que cette mission a lu : si la source change, on sait ce qui est touché
    head = f"[{a['id']} · {path} · version {version} · {'stable' if stable else 'en-cours, pas encore validé par l’utilisateur'}]"
    if facts:
        head += "\nFacts :\n" + "\n".join(f"- {x['name']} = {x['value']}" + ("" if x["status"] == "stable" else " (à confirmer)") + (f" (proposé : {x['proposal']})" if x["proposal"] else "") for x in facts)
    return f"{head}\n\n{text[:40000]}"


def project_tools(project: str, others: list[dict]) -> list[Tool]:
    if not others:
        return []
    names = ", ".join(f"« {s['name']} »" for s in others)

    def find(name: str) -> dict | None:
        return next((s for s in others if s["key"] == name or s["name"].lower() == name.lower()), None)

    def ls(a: dict) -> str:
        s = find(a["space"])
        if not s:
            return f"Space inconnu ou protégé. Lisibles : {names}."
        return "\n".join(visible_files(project, "", s["key"])) or "(aucun fichier)"

    def read(a: dict) -> str:
        s = find(a["space"])
        return read_published(project, s["key"], a["path"]) if s else f"Space inconnu ou protégé. Lisibles : {names}."

    out = [
        Tool("list_space", f"Liste les fichiers d'un autre Space du projet (lecture seule) : {names}.", {"space": "texte"}, ls),
        Tool("read_space_file", "Lit un fichier d'un autre Space du projet (lecture seule).", {"space": "texte", "path": "texte"}, read),
    ]
    return out


def artefact_tools(project: str, here: dict, others: list[dict], write: bool) -> list[Tool]:
    key = here["key"]
    folder = F.space_dir(project, key)

    def own(path: str) -> dict:
        a = A.adopt(project, key, path, F.inside(folder, path))
        if not a:
            raise ValueError(f"Aucun artefact « {path} » dans ce Space")
        return a

    def list_artefacts(_: dict) -> str:
        for e in F.listing(folder):
            if not e["folder"]:
                A.adopt(project, key, e["path"], F.inside(folder, e["path"]))
        arts = [{"id": a["id"], "path": a["path"], "type": a["type"], "version": a["version"], "statut": "stable" if a["stable_version"] == a["version"] else "en-cours",
                 "facts": {x["name"]: x["value"] for x in A.facts(a["id"])},
                 **({"à_revoir": [reactive.reason(r, key) for r in reactive.open_for(a["id"])]} if reactive.open_for(a["id"]) else {})} for a in A.in_space(project, key)]
        links = []
        for link in A.links_from(project, key):
            t = A.by_id(link["target"])
            if t and protection.hidden(project, key, t["space"], t["path"], link["fact"] or ""):
                t = {**t, "path": "(protégé)"}
            links.append({"id": link["id"], "vers": {"id": t["id"], "space": t["space"], "path": t["path"]} if t else "supprimé", "mode": link["mode"], "version": link["version"]})
        return json.dumps({"artefacts": arts, "liens": links}, ensure_ascii=False)[:38000]

    def read_link(a: dict) -> str:
        link = next((x for x in A.links_from(project, key) if x["id"] == a["id"]), None)
        t = A.by_id(link["target"]) if link else None
        if not t or (t["space"] != key and not any(s["key"] == t["space"] for s in others)):
            return "Lien inconnu, rompu ou vers un Space protégé."
        return read_published(project, t["space"], t["path"], link["version"] if link["mode"] == "figé" else None, reader=key)

    out = [
        Tool("list_artefacts", "Les artefacts de ce Space (ID, statut, version, facts) et ses liens vers d'autres Spaces.", {}, list_artefacts),
        Tool("read_link", "Lit l'artefact visé par un lien de ce Space, dans la version que le lien suit.", {"id": "texte"}, read_link),
    ]
    if not write:
        return out

    def set_fact(a: dict) -> str:
        A.set_fact(own(a["path"])["id"], a["name"], str(a["value"])[:4000])
        return "Fact enregistré."

    def link_artefact(a: dict) -> str:
        if a["mode"] not in ("vivant", "figé"):
            raise ValueError("mode : « vivant » ou « figé »")
        s = next((x for x in others if x["key"] == a["space"] or x["name"].lower() == a["space"].lower()), None)
        if not s:
            return "Space inconnu ou protégé."
        path = protection.canonical(project, s["key"], a["path"])
        if protection.hidden(project, key, s["key"], path):
            return "Ce fichier est protégé en lecture."
        t = A.adopt(project, s["key"], path, F.inside(F.space_dir(project, s["key"]), path))
        if not t:
            return "Ce fichier n'existe pas dans ce Space."
        return f"Lien posé : {A.link(project, key, t['id'], a['mode'])} → {t['id']}"

    return [*out,
            Tool("set_fact", "Enregistre une valeur précise d'un fichier de ce Space (siren, adresse, couleur_principale…) pour que les autres Spaces la retrouvent. N'invente jamais une valeur.", {"path": "texte", "name": "texte", "value": "texte"}, set_fact),
            Tool("link_artefact", "Relie ce Space à un artefact d'un autre Space (pointeur, jamais une copie). mode « vivant » suit la source, « figé » garde la version d'aujourd'hui.", {"space": "texte", "path": "texte", "mode": "vivant | figé"}, link_artefact)]


def write_tool(folder: Path, chat_key: str, agent: str, written: dict) -> Tool:
    def write(a: dict) -> str:
        path, content = a["path"], str(a["content"])
        if re.search(r"\.(pdf|png|jpe?g|gif|webp)$", path, re.I):
            return "Tu ne peux pas écrire ce format : propose .docx, .xlsx, .md, .csv ou .svg."
        if path == "SPACE.md":
            return "SPACE.md est tenu par Acrom."
        full = F.inside(folder, path)
        canvas = path.lower().endswith(".acrom")
        if canvas and full.exists() and full.stat().st_size > 30000:
            return "Cette maquette est grande : modifie-la avec read_canvas puis arrange_boards ou edit_canvas."
        line = None
        if path.lower().endswith(".docx"):
            F.write_docx(folder, path, content)
        elif path.lower().endswith(".xlsx"):
            F.write_table(folder, path, [{"name": "Feuille 1", "rows": F.parse_csv(content)}])
        else:
            before = full.read_text("utf-8", "replace") if full.exists() and not canvas else None
            F.save(folder, path, content)
            if before is not None:
                line = _first_change(before, content)
        mark(written, path, line=line)
        say(chat_key, agent, f"{agent} a écrit {path}", "event")
        return "Écrit."

    return Tool("write_file", "Crée ou remplace un fichier du Space, contenu COMPLET. Word : chemin .docx avec contenu en HTML simple. Excel : chemin .xlsx avec contenu en CSV. Sinon texte (md, csv, json, html, svg, code).", {"path": "texte", "content": "texte"}, write)


def _public_https(url: str) -> bool:
    u = urlparse(url)
    if u.scheme != "https" or not u.hostname:
        return False
    try:
        infos = socket.getaddrinfo(u.hostname, 443)
    except OSError:
        return False
    return all(ipaddress.ip_address(i[4][0]).is_global for i in infos)


def fetch_tool() -> Tool:
    def check(a: dict) -> str:
        if not _public_https(a["url"]):
            return "URL refusée."
        r = httpx.get(a["url"], timeout=10, follow_redirects=False)
        text = re.sub(r"\s+", " ", re.sub(r"<(script|style)[\s\S]*?</\1>|<[^>]+>", " ", r.text))
        return f"HTTP {r.status_code}\n{text[:3000]}"

    return Tool("check_url", "Vérifie qu'une page publique répond et donne son début.", {"url": "texte"}, check)


# ---- canevas : une grande maquette ne tient pas dans le contexte d'un modèle, il la lit par planches


def _holds(f: dict, n: dict) -> bool:
    return n["type"] != "frame" and f["x"] <= n["x"] + n["w"] / 2 <= f["x"] + f["w"] and f["y"] <= n["y"] + n["h"] / 2 <= f["y"] + f["h"]


def _boards(doc: dict) -> dict[str, tuple[dict, list[dict]]]:
    """Même règle que le canevas : un élément appartient à la dernière planche qui contient son centre."""
    frames = [n for n in doc["nodes"] if n["type"] == "frame"]
    out: dict[str, tuple[dict, list[dict]]] = {f["id"]: (f, []) for f in frames}
    for n in doc["nodes"]:
        f = next((x for x in reversed(frames) if _holds(x, n)), None)
        if f:
            out[f["id"]][1].append(n)
    return out


def _brief(n: dict) -> dict:
    b = {"id": n["id"], "type": n["type"], "name": n.get("name"), **{k: round(n[k]) for k in ("x", "y", "w", "h")}}
    if n.get("text"):
        b["text"] = n["text"][:80]
    for k in ("fill", "fontSize"):
        if n.get(k):
            b[k] = n[k]
    return b


_PATCH = {"type", "name", "x", "y", "w", "h", "text", "fill", "fontSize", "radius", "src", "stroke", "strokeWidth"}


def canvas_tools(folder: Path, written: dict | None = None) -> list[Tool]:
    def load(path: str) -> dict:
        if not path.lower().endswith(".acrom"):
            raise ValueError("Ce n'est pas un canevas .acrom")
        full = F.inside(folder, path)
        return json.loads(full.read_text("utf-8")) if full.exists() else {"w": 1080, "h": 1080, "bg": "#ffffff", "boards": True, "nodes": []}

    def store(path: str, doc: dict) -> None:
        full = F.inside(folder, path)
        backup = full.parent / ".originaux" / full.name
        before: dict = {}
        if full.exists():
            before = json.loads(full.read_text("utf-8"))
            if not backup.exists():  # l'état d'avant la première retouche d'un agent reste récupérable
                backup.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(full, backup)
        F.save(folder, path, json.dumps(doc, indent=1, ensure_ascii=False))
        old = {n["id"]: n for n in before.get("nodes") or []}
        node = next((n["id"] for n in doc["nodes"] if old.get(n["id"]) != n), None)
        assert written is not None
        mark(written, path, node=node)

    def read_canvas(a: dict) -> str:
        doc = load(a["path"])
        boards = _boards(doc)
        used = {n["id"] for _, content in boards.values() for n in content}
        return json.dumps({"planches": [{**_brief(f), "elements": len(c)} for f, c in boards.values()],
                           "horsPlanche": [_brief(n) for n in doc["nodes"] if n["type"] != "frame" and n["id"] not in used][:60]}, ensure_ascii=False)[:38000]

    def read_board(a: dict) -> str:
        found = _boards(load(a["path"])).get(a["board"])
        return json.dumps({"planche": _brief(found[0]), "elements": [_brief(n) for n in found[1]]}, ensure_ascii=False)[:38000] if found else "Planche inconnue."

    read = [
        Tool("read_canvas", "Résumé d'un canevas .acrom : ses planches (id, nom, position, taille, nombre d'éléments). À préférer à read_file.", {"path": "texte"}, read_canvas),
        Tool("read_board", "Les éléments d'une planche.", {"path": "texte", "board": "texte"}, read_board),
    ]
    if written is None:
        return read

    def arrange(a: dict) -> str:
        doc = load(a["path"])
        doc["nodes"] = [n for n in doc["nodes"] if not n["id"].startswith("section-")]
        boards = _boards(doc)
        per_row, gap, y, moved = max(1, min(40, int(a.get("perRow") or 10))), 120, 0, 0
        for i, g in enumerate(a["groups"]):
            chosen = [boards[b] for b in g["boards"] if b in boards]
            if not chosen:
                continue
            doc["nodes"].append({"id": f"section-{i}", "type": "text", "x": 0, "y": y, "w": 900, "h": 110, "text": g["title"], "fontSize": 84, "fill": "#7B6EF6"})
            y += 180
            x = row = count = 0
            for f, content in chosen:
                if count == per_row:
                    x, y, row, count = 0, y + row + gap, 0, 0
                dx, dy = x - f["x"], y - f["y"]
                for n in [f, *content]:
                    n["x"] += dx
                    n["y"] += dy
                x += f["w"] + gap
                row = max(row, f["h"])
                count += 1
                moved += 1
            y += row + 3 * gap
        if not moved:
            return "Aucune planche reconnue : vérifie les identifiants avec read_canvas."
        store(a["path"], doc)
        return f"{moved} planches rangées."

    def edit(a: dict) -> str:
        doc = load(a["path"])
        boards = _boards(doc)
        changed = 0
        for c in a.get("change") or []:
            n = next((x for x in doc["nodes"] if x["id"] == c.get("id")), None)
            if not n:
                continue
            patch = {k: v for k, v in c.items() if k in _PATCH and k != "type"}
            if n["type"] == "frame":
                for child in boards.get(n["id"], (None, []))[1]:
                    child["x"] += patch.get("x", n["x"]) - n["x"]
                    child["y"] += patch.get("y", n["y"]) - n["y"]
            n.update(patch)
            changed += 1
        gone = set(a.get("remove") or [])
        doc["nodes"] = [n for n in doc["nodes"] if n["id"] not in gone]
        added = a.get("add") or []
        for i, n in enumerate(added):
            doc["nodes"].append({"type": "rect", "x": 0, "y": 0, "w": 200, "h": 120, **{k: v for k, v in n.items() if k in _PATCH}, "id": f"a{time.time_ns():x}{i}"})
        store(a["path"], doc)
        return f"{changed} modifiés, {len(added)} ajoutés, {len(gone)} retirés."

    return [*read,
            Tool("arrange_boards", "Range des planches par groupes titrés (par exemple Ordinateur et Mobile), avec leur contenu. Les groupes sont placés l'un sous l'autre.", {"path": "texte", "groups": "liste de {title, boards: liste d'id}", "perRow?": "nombre"}, arrange),
            Tool("edit_canvas", "Modifie un canevas : changer des éléments (déplacer une planche déplace son contenu), en ajouter (type frame, rect, ellipse, text, line, image) ou en retirer. Crée le fichier s'il n'existe pas.", {"path": "texte", "change?": "liste de {id, ...propriétés}", "add?": "liste de {type, x, y, w, h, ...}", "remove?": "liste d'id"}, edit)]
