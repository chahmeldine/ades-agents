"""Un Space est un vrai dossier : <workspace>/<Projet>/<Space>/, avec un SPACE.md qui le décrit.

Rien n'est effacé : la suppression déplace vers la corbeille, et un Word ou Excel modifié garde son original.
"""
import csv
import io
import json
import os
import re
import shutil
import time
import zipfile
from datetime import date, datetime
from pathlib import Path

from . import artefacts as A
from .db import all_, data_dir

ID = re.compile(r"^[A-Za-z0-9_~-]{1,40}$")
IGNORED = re.compile(r"(^|/)(node_modules|\.git|\.nuxt|\.output|\.vercel|\.originaux|dist|__pycache__|\.venv)(/|$)|(^|/)(\.env[^/]*|env_variables\.json)$", re.I)
SENSITIVE = re.compile(r"(^|/)(\.env[^/]*|\.git|\.ssh|\.aws|\.vercel|env_variables\.json)(/|$)", re.I)
IMAGE = re.compile(r"\.(png|jpe?g|gif|webp)$", re.I)


def workspace_root() -> Path:
    if os.environ.get("ACROM_WORKSPACE"):
        return Path(os.environ["ACROM_WORKSPACE"]).resolve()
    if os.environ.get("ACROM_DATA"):
        return data_dir() / "workspace"
    return Path.home() / "Acrom"


def _registry() -> dict[str, str]:
    f = data_dir() / "spaces.json"
    return json.loads(f.read_text("utf-8")) if f.exists() else {}


def space_of(folder: Path) -> tuple[str, str] | None:
    """À quel Space appartient ce dossier."""
    here = folder.resolve()
    for key, rel in _registry().items():
        if (workspace_root() / rel).resolve() == here:
            project, space = key.split("|")
            return project, space
    try:
        parts = here.relative_to(data_dir() / "files").parts
    except ValueError:
        return None
    return (parts[0], parts[1]) if len(parts) == 2 and all(ID.match(p) for p in parts) else None


def space_dir(project: str, space: str) -> Path:
    if not ID.match(project) or not ID.match(space):
        raise ValueError("Space inconnu")
    known = _registry().get(f"{project}|{space}")
    # Tant que le Space n'a pas de nom, ses fichiers restent dans les données de l'application.
    d = workspace_root() / known if known else data_dir() / "files" / project / space
    d.mkdir(parents=True, exist_ok=True)
    return d


def inside(folder: Path, p: str) -> Path:
    """Chemin à l'intérieur du Space, jamais en dehors (liens symboliques compris)."""
    root = folder.resolve()
    if not p or "\x00" in p or re.match(r"[A-Za-z]:", p):  # « C:/… » : un chemin Windows, même sous Linux
        raise ValueError(f"Chemin refusé : {p}")
    full = (root / p).resolve()
    if full == root or not full.is_relative_to(root) or SENSITIVE.search(full.relative_to(root).as_posix()):
        raise ValueError(f"Chemin refusé : {p}")
    return full


def listing(folder: Path) -> list[dict]:
    out: list[dict] = []

    def walk(base: Path) -> None:
        for e in sorted(os.scandir(base), key=lambda x: x.name):
            path = Path(e.path).relative_to(folder).as_posix()
            if e.is_symlink() or IGNORED.search(path) or len(out) >= 3000:
                continue
            s = e.stat()
            out.append({"path": path, "folder": e.is_dir(), "size": s.st_size, "at": s.st_mtime * 1000})
            if e.is_dir():
                walk(Path(e.path))

    walk(folder)
    return out


def free_path(folder: Path, p: str) -> str:
    """Ne remplace jamais un fichier existant : « nom (2).ext »."""
    dot = p.rfind(".")
    cut = dot if dot > p.rfind("/") + 1 else len(p)
    candidate, n = p, 2
    while inside(folder, candidate).exists():
        candidate = f"{p[:cut]} ({n}){p[cut:]}"
        n += 1
    return candidate


def save(folder: Path, p: str, data: bytes | str) -> None:
    full = inside(folder, p)
    full.parent.mkdir(parents=True, exist_ok=True)
    raw = data.encode("utf-8") if isinstance(data, str) else data
    where = space_of(folder)
    if where:
        A.record_write(*where, full.relative_to(folder.resolve()).as_posix(), full, lambda: full.write_bytes(raw))
    else:
        full.write_bytes(raw)


def move(folder: Path, src: str, dst: str) -> None:
    target = inside(folder, dst)
    if target.exists():
        raise ValueError("Ce nom existe déjà")
    target.parent.mkdir(parents=True, exist_ok=True)
    inside(folder, src).rename(target)
    where = space_of(folder)
    if where:
        A.record_move(*where, src, dst)


def trash(folder: Path, p: str) -> None:
    bin_ = workspace_root() / ".corbeille" / str(time.time_ns())
    bin_.mkdir(parents=True)
    shutil.move(inside(folder, p), bin_ / p.split("/")[-1])
    where = space_of(folder)
    if where:
        A.record_trash(*where, p)


# ---- SPACE.md

_SPECS = re.compile(r"<!-- specs:(.*?) -->")


def _clean(name: str) -> str:
    n = re.sub(r"\s+", " ", re.sub(r'[\\/:*?"<>|\x00-\x1f]', " ", name))
    return re.sub(r"^[. ]+|[. ]+$", "", n)[:60] or "Sans nom"


def ensure_space(m: dict) -> Path:
    """Crée (ou renomme) le dossier du Space et met à jour son SPACE.md."""
    project, space = m["project"], m["space"]
    if not ID.match(project) or not ID.match(space):
        raise ValueError("Space inconnu")
    reg, key = _registry(), f"{project}|{space}"
    project_folder = _clean(m.get("projectName") or project)
    name = _clean(m.get("spaceName") or space)
    folder, n = f"{project_folder}/{name}", 2
    # Deux Spaces de même nom ne partagent pas un dossier.
    while any(k != key and v.replace("\\", "/").lower() == folder.lower() for k, v in reg.items()):
        folder = f"{project_folder}/{name} ({n})"
        n += 1
    root = workspace_root()
    d = root / folder
    previous = root / reg[key] if key in reg else None
    if previous and previous != d and previous.exists() and not d.exists():
        d.parent.mkdir(parents=True, exist_ok=True)
        previous.rename(d)
    if not d.exists():
        d.mkdir(parents=True)
        old = data_dir() / "files" / project / space  # ancien emplacement : copié, pas déplacé
        if not previous and old.exists():
            shutil.copytree(old, d, dirs_exist_ok=True)
    if reg.get(key, "").replace("\\", "/") != folder:
        reg[key] = folder
        data_dir().mkdir(parents=True, exist_ok=True)
        (data_dir() / "spaces.json").write_text(json.dumps(reg, indent=1, ensure_ascii=False), "utf-8")
    for e in listing(d):
        if not e["folder"] and e["path"].endswith(".canvas.json"):
            to = d / re.sub(r"\.canvas\.json$", ".acrom", e["path"])
            if not to.exists():
                (d / e["path"]).rename(to)
    _write_project_files(root / project_folder, m)
    _write_space_file(d, m)
    return d


def _write_project_files(root: Path, m: dict) -> None:
    def once(path: Path, text: str) -> None:
        if not path.exists():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, "utf-8")

    if m.get("brief") is not None:
        spaces = "\n".join(f"- {s['name']} ({s['type']})" for s in m.get("spaces") or [])
        once(root / "BRIEF.md", f"# {m['projectName']}\n\n{m['brief']}\n\n## Spaces\n{spaces}\n")
    for a in m.get("agents") or []:
        once(root / "agents" / f"{_clean(a['name'])}.md", f"# {a['name']}\nSpace : {a['space']}\n\n## Rôle\n{a['role']}\n")


def saved_specs(folder: Path) -> dict | None:
    f = folder / "SPACE.md"
    found = _SPECS.search(f.read_text("utf-8")) if f.exists() else None
    try:
        return json.loads(found.group(1)) if found else None
    except ValueError:
        return None


def _write_space_file(folder: Path, m: dict) -> None:
    f = folder / "SPACE.md"
    before = f.read_text("utf-8") if f.exists() else ""
    # Tout ce qui est sous « ## Notes » appartient à l'utilisateur et aux agents : jamais réécrit.
    notes = before[before.index("\n## Notes"):] if "\n## Notes" in before else "\n## Notes\n"
    files = [e for e in listing(folder) if not e["folder"] and e["path"] != "SPACE.md"]
    missions = all_("select agent_name, task, status, created_at from missions where project_id=? and task is not null and (agent_name=? or agent_name=?) order by created_at desc limit 10",
                    m["project"], f"THREE-{m.get('spaceName')}", f"THREE-{m.get('type')}")
    last = max((e["at"] for e in files), default=0)
    fields = m.get("fields") or saved_specs(folder)
    kept = ""
    if not m.get("fields"):
        found = re.search(r"## Objectif et règles\n([\s\S]*?)\n\n## Chiffres", before)
        kept = _SPECS.sub("", found.group(1)).strip() if found else ""
    tag = "\n<!-- specs:" + json.dumps(fields, ensure_ascii=False).replace("-->", "→") + " -->" if fields else ""
    when = datetime.fromtimestamp(last / 1000).strftime("%d/%m/%Y %H:%M:%S") if last else "aucune"
    journal = "\n".join(f"- {x['created_at'][:16].replace('T', ' ')} · {x['agent_name']} · {x['status']} · {' '.join(x['task'].split())[:100]}" for x in missions) or "(rien encore)"
    text = f"""# {m.get('spaceName')}
Projet : {m.get('projectName')} · Type : {m.get('type')}

## Objectif et règles
{m.get('specs') or kept or "(à remplir dans l'onglet Specs)"}{tag}

## Chiffres
- Fichiers : {len(files)}
- Dernière modification : {when}
- Missions récentes : {len(missions)}

## Journal
{journal}
{notes}"""
    if text != before:
        f.write_text(text, "utf-8")


# ---- Tableurs et documents


def parse_csv(text: str) -> list[list[str]]:
    head = text.split("\n", 1)[0]
    sep = ";" if head.count(";") > head.count(",") else ","
    return [r for r in csv.reader(io.StringIO(text), delimiter=sep) if r]


def _to_csv(rows: list[list[str]]) -> str:
    out = io.StringIO()
    csv.writer(out, lineterminator="\n").writerows(rows)
    return out.getvalue()


def _cell(v: object) -> str:
    if v is None:
        return ""
    if isinstance(v, (datetime, date)):
        return v.isoformat()[:10]
    if isinstance(v, float) and v.is_integer():
        return str(int(v))
    return str(v)


def read_table(full: Path) -> list[dict]:
    if full.suffix.lower() == ".csv":
        return [{"name": "Feuille 1", "rows": parse_csv(full.read_text("utf-8-sig"))}]
    from openpyxl import load_workbook

    book = load_workbook(full, read_only=True, data_only=True)
    try:
        return [{"name": s.title, "rows": [[_cell(c) for c in row] for row in s.iter_rows(values_only=True)]} for s in book.worksheets]
    finally:
        book.close()


_NUMBER = re.compile(r"^-?(0|[1-9]\d*)(\.\d+)?$")


def _keep_original(folder: Path, p: str) -> None:
    full, copy = inside(folder, p), folder / ".originaux" / p
    if full.exists() and not copy.exists():
        copy.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(full, copy)


def write_table(folder: Path, p: str, sheets: list[dict]) -> None:
    if p.lower().endswith(".csv"):
        return save(folder, p, _to_csv(sheets[0]["rows"] if sheets else []))
    from openpyxl import Workbook

    book = Workbook()
    book.remove(book.active)
    for s in sheets or [{"name": "Feuille", "rows": []}]:
        sheet = book.create_sheet(re.sub(r"[\\/?*\[\]:]", " ", s["name"])[:31] or "Feuille")
        for r, row in enumerate(s["rows"], 1):
            for c, v in enumerate(row, 1):
                if v == "":
                    continue
                if _NUMBER.match(v) and len(v) < 15:
                    sheet.cell(r, c, float(v) if "." in v else int(v))
                else:
                    cell = sheet.cell(r, c)
                    cell.value = v
                    cell.data_type = "s"  # « =… » reste du texte, jamais une formule
    out = io.BytesIO()
    book.save(out)
    _keep_original(folder, p)
    save(folder, p, out.getvalue())


def write_docx(folder: Path, p: str, html: str) -> None:
    from docx import Document
    from html4docx import HtmlToDocx

    safe = re.sub(r"""<img\b(?![^>]*\ssrc=["']data:)[^>]*>""", "", html, flags=re.I)  # aucune image distante n'est téléchargée
    doc = Document()
    HtmlToDocx().add_html_to_document(safe, doc)
    out = io.BytesIO()
    doc.save(out)
    _keep_original(folder, p)
    save(folder, p, out.getvalue())


def docx_html(full: Path) -> str:
    import mammoth

    with full.open("rb") as f:
        return mammoth.convert_to_html(f).value


def extract_text(full: Path) -> str:
    """Texte lisible par un agent, y compris PDF, Word et Excel."""
    ext = full.suffix.lower()
    if ext == ".pdf":
        from pypdf import PdfReader

        return "\n".join(page.extract_text() or "" for page in PdfReader(full).pages)
    if ext == ".docx":
        import mammoth

        with full.open("rb") as f:
            return mammoth.extract_raw_text(f).value
    if ext == ".xlsx":
        return "\n\n".join(f"## {s['name']}\n" + "\n".join(" | ".join(r) for r in s["rows"]) for s in read_table(full))
    if IMAGE.search(full.name):
        return "(image : joins-la au message pour que je la voie)"
    data = full.read_bytes()
    if b"\x00" in data[:4000]:
        return "(fichier binaire, illisible en texte)"
    return data.decode("utf-8", "replace")


# ---- Zip et canevas

_ZIP_SECRET = re.compile(r"(^|/)(\.mcp\.json|id_rsa|id_ed25519|secrets?\.(json|ya?ml)|[^/]*\.(pem|key|p12|pfx|age))$", re.I)


def unzip_into(folder: Path, zip_name: str, data: bytes) -> dict:
    base = re.sub(r'[:*?"<>|\\/]', "_", re.sub(r"\.zip$", "", zip_name, flags=re.I)) or "import"
    root = free_path(folder, f"imports/{base}")
    skipped = files = total = 0
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        for info in z.infolist():
            if info.is_dir():
                continue
            name = "/".join(re.sub(r'[:*?"<>|]', "_", s) for s in re.split(r"[\\/]", info.filename) if s and s not in (".", ".."))
            # Les tailles annoncées bornent la décompression (archive piégée).
            if (not name or IGNORED.search(name) or _ZIP_SECRET.search(name) or re.search(r"(^|/)(__MACOSX|\.DS_Store)", name)
                    or info.file_size > 25_000_000 or files >= 600 or total + info.file_size > 200_000_000):
                skipped += 1
                continue
            save(folder, f"{root}/{name}", z.read(info))
            files += 1
            total += info.file_size
    return {"root": root, "files": files, "skipped": skipped}


_CANVAS = re.compile(r"(\.acrom|\.canvas\.json)$", re.I)


def gather(folder: Path, sub: str) -> str:
    """Un dossier = un seul plan : les autres canevas du dossier y deviennent des planches, côte à côte."""
    base = inside(folder, sub) if sub else folder
    rel = lambda n: f"{sub}/{n}" if sub else n  # noqa: E731
    names = sorted(n for n in os.listdir(base) if _CANVAS.search(n) and (base / n).is_file())
    if len(names) < 2:
        return rel(names[0]) if names else ""

    def read(name: str) -> dict:
        d = json.loads((base / name).read_text("utf-8"))
        nodes = d.get("nodes") or []
        if not d.get("boards"):  # ancien format : le plan de travail unique devient une planche
            nodes.insert(0, {"id": "board", "type": "frame", "name": _CANVAS.sub("", name), "x": 0, "y": 0, "w": d.get("w") or 1080, "h": d.get("h") or 1080, "fill": d.get("bg") or "#ffffff"})
        return {**d, "boards": True, "nodes": nodes, "seen": d.get("seen") or []}

    main = "maquette.acrom" if "maquette.acrom" in names else ""
    plan = read(main) if main else {"w": 1080, "h": 1080, "bg": "#ffffff", "boards": True, "nodes": [], "seen": []}
    merged: list[str] = []
    for k, name in enumerate(n for n in names if n != main):
        try:
            d = read(name)
        except ValueError:
            continue  # illisible : laissé en place
        right = max([0, *[n["x"] + n["w"] + 120 for n in plan["nodes"]]])
        left = min([0, *[n["x"] for n in d["nodes"]]])
        ids = {n["id"]: f"{int(time.time() * 1000):x}-{k}-{i}" for i, n in enumerate(d["nodes"])}
        for n in d["nodes"]:
            moved = {**n, "id": ids[n["id"]], "x": n["x"] - left + right}
            if n.get("link"):
                moved["link"] = ids.get(n["link"])
            plan["nodes"].append(moved)
        plan["seen"].extend(d["seen"])
        merged.append(name)
    (base / "maquette.acrom").write_text(json.dumps(plan, indent=1, ensure_ascii=False), "utf-8")
    (base / ".originaux").mkdir(exist_ok=True)
    for name in merged:
        (base / name).rename(base / ".originaux" / f"{int(time.time() * 1000)}-{name}")
    return rel("maquette.acrom")
