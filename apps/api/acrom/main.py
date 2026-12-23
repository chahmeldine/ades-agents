"""L'API d'Acrom. Les routes gardent les adresses de l'ancien backend : l'interface ne change pas."""
import asyncio
import hmac
import json
import logging
import os
import re
from contextlib import asynccontextmanager
from pathlib import Path
from typing import Any, Literal
from urllib.parse import unquote, urlparse

from fastapi import APIRouter, Depends, FastAPI, Request
from fastapi.exceptions import RequestValidationError
from fastapi.responses import FileResponse, HTMLResponse, JSONResponse, RedirectResponse, Response
from fastapi.staticfiles import StaticFiles
from pydantic import BaseModel, Field
from starlette.concurrency import run_in_threadpool
from starlette.exceptions import HTTPException

from . import agents, db, graph, history, human, learn, llm, lookout, obsolete, onebot, orchestrator, projects, protection, reactive, refs, skills, spacetypes, store, timemachine, voice
from . import artefacts as A
from . import files as F
from . import vault as V
from .vault import vault

log = logging.getLogger("acrom")
LOCAL_HOST = re.compile(r"^(localhost|127\.0\.0\.1)(:\d+)?$")


@asynccontextmanager
async def lifespan(_: FastAPI):
    resumed = agents.resume_interrupted()
    if resumed:
        log.warning("missions reprises après arrêt : %s", ", ".join(resumed))
    orchestrator.resume_plans()
    watcher = asyncio.create_task(watch_targets())
    yield
    watcher.cancel()


async def watch_targets() -> None:
    """Lookout relève ses cibles tant que le serveur tourne ; ACROM_LOOKOUT_SECONDS=0 l'arrête."""
    every = int(os.environ.get("ACROM_LOOKOUT_SECONDS", "60"))  # le pas de la boucle ; chaque cible a sa fréquence
    while every > 0:
        await asyncio.sleep(every)
        await asyncio.to_thread(lookout.run_checks, True)


app = FastAPI(title="API ADÈS", version="1.0.0", description="Projets, Spaces, artefacts et agents.", lifespan=lifespan, docs_url="/api/docs", openapi_url="/api/openapi.json", redoc_url=None)


def fail(status: int, message: str) -> JSONResponse:
    return JSONResponse({"statusCode": status, "message": message}, status)


@app.middleware("http")
async def gate(request: Request, call_next):
    if request.url.path.startswith("/api/"):
        host, origin = request.headers.get("host", ""), request.headers.get("origin")
        # Auto-hébergé : seule la porte d'entrée (comptes et mots de passe) peut parler à l'app.
        expected = os.environ.get("ACROM_GATE")
        if expected and not hmac.compare_digest(request.headers.get("x-acrom-gate", "").encode(), expected.encode()):
            return fail(403, "Accès refusé")
        if not LOCAL_HOST.match(host) or (request.method not in ("GET", "HEAD") and origin and urlparse(origin).netloc != host):
            return fail(403, "Origine refusée")
        if expected:
            A.person.set(unquote(request.headers.get("x-acrom-qui", ""))[:80])
    return await call_next(request)


@app.exception_handler(HTTPException)
async def http_error(_: Request, e: HTTPException):
    return fail(e.status_code, str(e.detail))


@app.exception_handler(RequestValidationError)
async def invalid(_: Request, __: RequestValidationError):
    return fail(400, "Requête invalide")


@app.exception_handler(Exception)
async def crashed(_: Request, e: Exception):
    log.exception("requête en échec")
    return fail(400, str(e) if isinstance(e, (ValueError, RuntimeError, OSError)) else "Erreur interne")


@app.exception_handler(FileNotFoundError)
async def missing(_: Request, __: FileNotFoundError):
    return fail(404, "Fichier introuvable")


@app.exception_handler(ValueError)
@app.exception_handler(RuntimeError)
async def refused(_: Request, e: Exception):
    return fail(400, str(e))


def from_page(request: Request) -> None:
    """Pour les gestes réservés à la personne : la requête doit venir de la page d'Acrom."""
    origin = request.headers.get("origin")
    if not origin or urlparse(origin).netloc != request.headers.get("host"):
        raise HTTPException(403, "Geste réservé à l'interface d'Acrom")


ui = APIRouter(prefix="/api/ui", tags=["interface"])
MODEL = r"^[a-z0-9-]+/[A-Za-z0-9._:-]{1,100}$"
PROJECT = r"^[A-Za-z0-9_~-]{1,40}$"


class Chosen(BaseModel):
    model: str | None = Field(None, pattern=MODEL)
    modelName: str | None = Field(None, max_length=80)


def space_root(project: str, space: str) -> Path:
    return F.space_dir(project, space)


# ---- projets


@ui.get("/projects")
def get_projects() -> dict:
    return projects.read_projects()


@ui.post("/projects")
def post_projects(state: dict[str, Any]) -> dict:
    return projects.save_projects(state)


def self_hosted() -> None:
    if not os.environ.get("ACROM_GATE"):
        raise HTTPException(404, "Route inconnue")


@ui.get("/sync")
def get_sync() -> dict:
    self_hosted()
    return projects.read_projects()


class Sync(BaseModel):
    base: dict[str, Any]
    mine: dict[str, Any]


@ui.post("/sync")
def post_sync(d: Sync) -> dict:
    self_hosted()
    merged = projects.merge(d.base, d.mine, projects.read_projects())
    projects.save_projects(merged)
    return merged


@ui.get("/chatgpt")
def get_chatgpt() -> dict:
    self_hosted()
    return human.chatgpt_status()


class ChatGPT(BaseModel):
    action: Literal["start", "logout"]


@ui.post("/chatgpt")
def post_chatgpt(d: ChatGPT) -> dict:
    self_hosted()
    return human.chatgpt_start() if d.action == "start" else human.chatgpt_logout()


class BriefIn(BaseModel):
    id: str = Field(max_length=40)
    since: str = Field(max_length=60)


@ui.post("/brief")
def brief(d: BriefIn) -> dict:
    return projects.fill_brief(d.id, d.since)


class ScanIn(BaseModel):
    path: str = Field(min_length=3, max_length=300)


@ui.post("/import-scan")
def import_scan(d: ScanIn) -> dict:
    return projects.scan_project(d.path)


class ImportIn(BaseModel):
    id: str = Field(pattern=PROJECT)
    name: str = Field(min_length=1, max_length=60)
    path: str = Field(min_length=3, max_length=300)
    answers: list[str] = Field(max_length=20)


@ui.post("/import")
def import_project(d: ImportIn) -> dict:
    return projects.import_project(d.id, d.name, d.path, d.answers)


class Message(BaseModel):
    me: bool
    text: str = Field(max_length=8000)


class OneIn(Chosen):
    messages: list[Message] = Field(max_length=40)


@ui.post("/one")
def one(d: OneIn) -> dict:
    return {"reply": projects.one_reply([m.model_dump() for m in d.messages], llm.picked(d.model, d.modelName))}


class CreateIn(Chosen):
    id: str = Field(pattern=r"^[A-Za-z0-9_-]{1,40}$")
    name: str = Field(min_length=1, max_length=60)
    conversation: list[str] = Field(max_length=40)


@ui.post("/create")
def create(d: CreateIn) -> dict:
    return projects.create_project(d.id, d.name, d.conversation, llm.picked(d.model, d.modelName))


# ---- historique


@ui.get("/missions")
def missions() -> list[dict]:
    """Une ligne par mission : heures à la milliseconde, tentatives, ligne de temps, total de la tâche avec ses sous-missions."""
    return history.missions()


# ---- mise en ligne, sur demande de la personne


@ui.get("/access")
def access() -> dict:
    return human.check_access()


class PublishIn(BaseModel):
    project: str = Field(pattern=PROJECT)
    projectName: str = Field(min_length=1, max_length=60)
    text: str = Field(max_length=2000)
    space: str | None = Field(None, max_length=40)
    spaceName: str | None = Field(None, max_length=80)


@ui.post("/publish")
def publish(d: PublishIn, request: Request) -> dict:
    from_page(request)
    # Depuis le Space Coding, c'est son THREE qui publie ; depuis le projet, TWO.
    key = agents.chat_key(d.project, d.space or "")
    agent = f"THREE-{d.spaceName or d.space}" if d.space else f"TWO-{d.projectName}"
    if key in agents.busy:
        raise ValueError("L'agent travaille déjà")
    mission = db.create_mission(d.project, "three" if d.space else "two", agent, "Toi", f"Publier : {d.text[:150]}", verifier="Toi")
    db.say(key, "Toi", d.text)
    agents.busy.add(key)
    try:
        db.say(key, agent, "Je publie : code sur GitHub, site sur Vercel, API sur Render. Les clés restent dans le Vault : Acrom s'en sert sans me les montrer.", "event")
        steps = human.publish(d.project, d.projectName)
        lookout.published(d.project, agents.chat_key(d.project, ""), steps)  # Lookout prend le relais d'Application
        lines = [f"{'✓' if s['ok'] else '✗'} {s['name']} : {s['detail']}" for s in steps]
        db.set_mission(mission, status="done" if all(s["ok"] for s in steps) else "blocked", ended_at=db.now(), summary=" · ".join(lines)[:600])
        text = "\n".join(line + (f"\n   {s['url']}" if s.get("url") else "") for line, s in zip(lines, steps))
        db.say(key, agent, text + ("\n\nLes adresses sont dans Liens." if any(s["ok"] and s.get("url") for s in steps) else ""))
        return {"steps": steps}
    except Exception as e:
        if isinstance(e, ValueError):  # refus de publication : la personne doit lire pourquoi
            db.say(key, agent, str(e))
        db.set_mission(mission, status="blocked", ended_at=db.now())
        raise
    finally:
        agents.busy.discard(key)


# ---- fichiers d'un Space


@ui.get("/files")
def list_files(project: str, space: str) -> list[dict]:
    return F.listing(space_root(project, space))


class SpaceName(BaseModel):
    name: str = Field(max_length=80)
    type: str = Field(max_length=30)


class AgentIn(BaseModel):
    name: str = Field(max_length=80)
    space: str = Field(max_length=80)
    role: str = Field(max_length=400)


class SpaceIn(BaseModel):
    project: str
    projectName: str = Field(max_length=60)
    space: str
    spaceName: str = Field(max_length=80)
    type: str = Field(max_length=30)
    specs: str = Field(max_length=6000)
    fields: dict[str, str] | None = None
    brief: str | None = Field(None, max_length=2000)
    spaces: list[SpaceName] | None = Field(None, max_length=40)
    agents: list[AgentIn] | None = Field(None, max_length=60)


@ui.post("/space")
def space(d: SpaceIn) -> dict:
    folder = F.ensure_space(d.model_dump())
    return {"folder": str(folder), "root": str(F.workspace_root()), "specs": F.saved_specs(folder)}


RASTER = {"png": "image/png", "jpg": "image/jpeg", "jpeg": "image/jpeg", "gif": "image/gif", "webp": "image/webp", "svg": "image/svg+xml", "pdf": "application/pdf"}
WEB = {**RASTER, "html": "text/html; charset=utf-8", "css": "text/css; charset=utf-8", "js": "text/javascript; charset=utf-8", "mjs": "text/javascript; charset=utf-8", "json": "application/json", "woff2": "font/woff2", "ico": "image/x-icon"}


def _serve(full: Path, types: dict, csp: str | None) -> Response:
    if not full.exists():
        raise FileNotFoundError(full.name)
    if not full.is_file():
        raise ValueError("Pas un fichier")
    headers = {"x-content-type-options": "nosniff", "cache-control": "no-store", **({"content-security-policy": csp} if csp else {})}
    return FileResponse(full, media_type=types.get(full.suffix.lower().lstrip("."), "text/plain; charset=utf-8"), headers=headers)


LIVE = {"html", "htm", "css", "js", "mjs", "json", "svg", "txt", "md", "csv"}  # les fichiers où les références {{…}} se remplacent à l'affichage


def _live(project: str, space: str, full: Path, csp: str | None) -> Response:
    """Le fichier avec ses références résolues : le logo, une adresse ou une mention changent ici, le site suit sans mission."""
    if not full.is_file() or full.suffix.lower().lstrip(".") not in LIVE:
        return _serve(full, WEB, csp)
    try:
        text = refs.render(project, space, full.read_text("utf-8"))[0]
    except UnicodeDecodeError:
        return _serve(full, WEB, csp)
    headers = {"x-content-type-options": "nosniff", "cache-control": "no-store", **({"content-security-policy": csp} if csp else {})}
    return Response(text, media_type=WEB.get(full.suffix.lower().lstrip("."), "text/plain; charset=utf-8"), headers=headers)


@ui.get("/preview/{project}/{space_id}/{path:path}")
def preview(project: str, space_id: str, path: str) -> Response:
    # Aperçu d'un site du Space, toujours dans un bac à sable (origine séparée de l'application).
    return _live(project, space_id, F.inside(space_root(project, space_id), path or "index.html"), "sandbox allow-scripts allow-forms allow-modals")


@ui.get("/rendered")
def rendered(project: str, space: str, path: str) -> Response:
    """Un document avec les valeurs d'aujourd'hui, à copier ou à imprimer : signature de mail, facture, carte de visite."""
    return _live(project, space, F.inside(space_root(project, space), path), "sandbox")


@ui.get("/asset")
def asset(project: str, space: str, path: str) -> Response:
    """Le fichier cité par une référence : sa version stable (le brouillon tant qu'aucune n'est validée)."""
    full = F.inside(space_root(project, space), path)
    a = A.adopt(project, space, path, full)
    if not a:
        raise FileNotFoundError(path)
    version, _ = A.published(a)
    headers = {"x-content-type-options": "nosniff", "cache-control": "no-store", "content-security-policy": "sandbox"}
    return Response(A.content_of(a["id"], version), media_type=RASTER.get(full.suffix.lower().lstrip("."), "application/octet-stream"), headers=headers)


@ui.get("/raw")
def raw(project: str, space: str, path: str) -> Response:
    # Un fichier importé ne doit jamais s'exécuter dans l'application : type sûr et bac à sable.
    full = F.inside(space_root(project, space), path)
    return _serve(full, RASTER, None if full.suffix.lower() == ".pdf" else "sandbox")


@ui.get("/text")
def text(project: str, space: str, path: str) -> dict:
    return {"text": F.extract_text(F.inside(space_root(project, space), path))[:200_000]}


@ui.get("/html")
def docx_html(project: str, space: str, path: str) -> dict:
    return {"html": F.docx_html(F.inside(space_root(project, space), path))}


@ui.get("/table")
def get_table(project: str, space: str, path: str) -> dict:
    full = F.inside(space_root(project, space), path)
    if not full.exists():
        raise FileNotFoundError(full.name)
    return {"sheets": F.read_table(full)}


class Sheet(BaseModel):
    name: str = Field(max_length=60)
    rows: list[list[str]] = Field(max_length=5000)


class TableIn(BaseModel):
    path: str = Field(max_length=300)
    fresh: bool = False
    sheets: list[Sheet] = Field(max_length=30)


@ui.post("/table")
def post_table(project: str, space: str, d: TableIn) -> dict:
    folder = space_root(project, space)
    path = F.free_path(folder, d.path) if d.fresh else d.path
    F.write_table(folder, path, [s.model_dump() for s in d.sheets])
    return {"path": path}


class DocxIn(BaseModel):
    path: str = Field(max_length=300)
    fresh: bool = False
    html: str = Field(max_length=5_000_000)


@ui.post("/docx")
def post_docx(project: str, space: str, d: DocxIn) -> dict:
    folder = space_root(project, space)
    path = F.free_path(folder, d.path) if d.fresh else d.path
    F.write_docx(folder, path, d.html)
    return {"path": path}


@ui.post("/upload")
async def upload(project: str, space: str, request: Request, dir: str = "", unzip: str = "") -> dict:
    form = await request.form(max_files=5000, max_fields=100, max_part_size=10_000_000)
    given = form.get("paths")
    paths: list[str] = json.loads(given) if isinstance(given, str) else []
    uploads = [(v.filename, v) for _, v in form.multi_items() if not isinstance(v, str) and v.filename]
    folder = space_root(project, space)
    added: list[str] = []
    skipped = 0
    for n, (filename, part) in enumerate(uploads):
        data = await part.read()
        if unzip and filename.lower().endswith(".zip"):
            if len(data) > 100_000_000:
                skipped += 1
                continue
            z = await run_in_threadpool(F.unzip_into, folder, filename, data)
            skipped += z["skipped"]
            if z["files"]:
                added.append(z["root"])
            continue
        source = paths[n] if n < len(paths) and paths[n] else filename
        name = "/".join(re.sub(r'[:*?"<>|]', "_", s) for s in re.split(r"[\\/]", source) if s and s != "..")
        wanted = f"{dir}/{name}" if dir else name
        # Un fichier de design (Adobe XD, export Figma) pèse souvent bien plus qu'un document.
        if F.IGNORED.search(wanted) or len(data) > (400_000_000 if re.search(r"\.(xd|figacrom)$", wanted, re.I) else 25_000_000):
            skipped += 1
            continue
        path = F.free_path(folder, wanted)
        await run_in_threadpool(F.save, folder, path, data)
        added.append(path)
    return {"added": added, "skipped": skipped}


class WriteIn(BaseModel):
    path: str = Field(max_length=300)
    content: str = Field(max_length=40_000_000)
    fresh: bool = False
    base64: bool = False


@ui.post("/write")
def write(project: str, space: str, d: WriteIn) -> dict:
    import base64 as b64

    folder = space_root(project, space)
    path = F.free_path(folder, d.path) if d.fresh else d.path
    F.save(folder, path, b64.b64decode(d.content) if d.base64 else d.content)
    return {"path": path}


class PathIn(BaseModel):
    path: str = Field(max_length=300)


class FolderIn(BaseModel):
    folder: str = Field(max_length=300)


class MoveIn(BaseModel):
    from_: str = Field(alias="from", max_length=300)
    to: str = Field(max_length=300)


@ui.post("/gather")
def gather(project: str, space: str, d: FolderIn) -> dict:
    return {"path": F.gather(space_root(project, space), d.folder)}


@ui.post("/mkdir")
def mkdir(project: str, space: str, d: PathIn) -> dict:
    folder = space_root(project, space)
    path = F.free_path(folder, d.path)
    F.inside(folder, path).mkdir(parents=True, exist_ok=True)
    return {"path": path}


@ui.post("/move")
def move(project: str, space: str, d: MoveIn) -> dict:
    F.move(space_root(project, space), d.from_, d.to)
    return {"ok": True}


@ui.post("/trash")
def trash(project: str, space: str, d: PathIn) -> dict:
    F.trash(space_root(project, space), d.path)
    return {"ok": True}


# ---- artefacts


@ui.get("/artefact")
def get_artefact(project: str, space: str, path: str) -> Any:
    full = F.inside(space_root(project, space), path)
    if not full.exists():
        raise HTTPException(404, "Fichier introuvable")
    a = A.adopt(project, space, path, full)
    if not a:
        return None

    def named(link: dict) -> dict:
        t = A.by_id(link["target"]) or {}
        return {"id": link["id"], "mode": link["mode"], "version": link["version"], "space": t.get("space", ""), "path": t.get("path", ""), "from": link["space"]}

    others = db.all_("select id,space,path from artefacts where project=? and space<>? and deleted=0 and version>0 order by space,path limit 500", project, space)
    return {**a, "stable": a["stable_version"] == a["version"], "versions": A.versions(a["id"]), "facts": A.facts(a["id"]),
            "links": [named(x) for x in A.links_from(project, space)], "usedBy": [named(x) for x in A.used_by(a["id"])], "others": others}


class ArtefactIn(BaseModel):
    path: str = Field(max_length=300)
    action: Literal["stable", "restore", "fact", "unfact", "link", "unlink"]
    version: int | None = None
    name: str = Field("", max_length=80)
    value: str = Field("", max_length=4000)
    target: str = Field("", max_length=60)
    mode: Literal["vivant", "figé"] = "vivant"


@ui.post("/artefact")
def post_artefact(project: str, space: str, d: ArtefactIn, request: Request) -> dict:
    """Valider, restaurer, fixer un fact, relier : gestes de la personne, depuis la page seulement."""
    from_page(request)
    folder = space_root(project, space)
    full = F.inside(folder, d.path)
    a = A.adopt(project, space, d.path, full)
    if not a:
        raise ValueError("Fichier introuvable")
    A.record_write(project, space, d.path, full, lambda: None)  # ce qui est validé est ce qui est sur le disque
    if d.action == "stable":
        finished = A.promote(a["id"])
        if finished:
            agents.validated(finished)
    elif d.action == "restore":
        with A.acting("Toi (restauration)"):
            F.save(folder, d.path, A.content_of(a["id"], d.version or 0))
    elif d.action == "fact":
        A.set_fact(a["id"], d.name, d.value)
    elif d.action == "unfact":
        A.remove_fact(a["id"], d.name)
    elif d.action == "link":
        A.link(project, space, d.target, d.mode)
    else:
        A.unlink(project, space, d.target)
    return {"ok": True}


# ---- ce qui relie les harnais : dépendances, artefacts à revoir, mémoire à valider


@ui.get("/graph")
def get_graph(project: str) -> Any:
    return graph.edges(project)


@ui.get("/stale")
def get_stale(project: str) -> Any:
    return reactive.listing(project)


@ui.get("/memory")
def get_memory(project: str, status: Literal["en-cours", "stable"] | None = None) -> Any:
    return [{**e, "history": learn.history(e["id"])} for e in learn.listing(project, status)]


class SpaceRef(BaseModel):
    key: str = Field(max_length=80)
    name: str = Field(max_length=80)
    type: str = Field(max_length=30)


class SpacesIn(BaseModel):
    spaces: list[SpaceRef] = Field(max_length=40)


@ui.post("/review")
def review(project: str, d: SpacesIn, space: str = "") -> dict:
    """Ce qui attend la personne : facts à confirmer, éléments obsolètes. Les Spaces viennent de la page ; `space` restreint à celui qu'elle regarde."""
    spaces = [s.model_dump() for s in d.spaces]
    mine = lambda r: not space or r["space"] == space  # noqa: E731
    return {"toConfirm": [r for r in obsolete.to_confirm(project, spaces, space) if mine(r)], "obsolete": [r for r in obsolete.scan(project, spaces, space) if mine(r)]}


class FactIn(BaseModel):
    path: str = Field(max_length=300)
    name: str = Field(max_length=80)
    action: Literal["confirm", "reject", "retire", "restore"]
    why: str = Field("", max_length=300)


@ui.post("/fact")
def post_fact(project: str, space: str, d: FactIn, request: Request) -> dict:
    """Confirmer qu'une valeur est un fact, la refuser, retirer un fact obsolète ou le rétablir : gestes de la personne."""
    from_page(request)
    a = A.find(project, space, d.path)
    if not a:
        raise ValueError("Fichier introuvable")
    who = A.signed(A.HUMAN)
    if d.action == "confirm":
        A.confirm_fact(a["id"], d.name, who)
    elif d.action == "reject":
        A.reject_fact(a["id"], d.name, who)
    elif d.action == "retire":
        A.retire_fact(a["id"], d.name, d.why or "retiré par la personne")
    else:
        A.restore_fact(a["id"], d.name, who)
    return {"ok": True}


class MemoryIn(BaseModel):
    id: str = Field(max_length=40)
    action: Literal["approve", "retire", "revise"]
    rule: str = Field("", max_length=500)
    why: str = Field("", max_length=300)


@ui.post("/memory")
def post_memory(project: str, d: MemoryIn, request: Request) -> dict:
    """Valider, retirer ou corriger un apprentissage : un geste de la personne, depuis la page seulement."""
    from_page(request)
    if not db.one("select 1 from memory_entries where id=? and project=?", d.id, project):
        raise ValueError("Apprentissage inconnu dans ce projet")
    who = A.signed(A.HUMAN)
    if d.action == "approve":
        learn.approve(d.id, who)
    elif d.action == "retire":
        learn.retire(d.id, who, d.why or "retiré par la personne")
    else:
        learn.revise(d.id, d.rule, who, d.why)
    return {"ok": True}


# ---- terminal : réservé à la personne, origine exacte et en-tête propre à Acrom exigés


@ui.get("/term")
def get_term(project: str, space: str) -> dict:
    return human.term_state(f"{project}|{space}", space_root(project, space))


class TermIn(BaseModel):
    command: str = Field("", max_length=2000)
    stop: bool = False


@ui.post("/term")
def post_term(project: str, space: str, d: TermIn, request: Request) -> dict:
    from_page(request)
    if request.headers.get("x-acrom") != "terminal":
        raise HTTPException(403, "Geste réservé à l'interface d'Acrom")
    key, root = f"{project}|{space}", space_root(project, space)
    if d.stop:
        human.term_stop(key)
    elif d.command.strip():
        human.term_exec(key, root, d.command)
    return human.term_state(key, root)


# ---- conversation avec TWO ou un THREE


@ui.get("/chat")
def get_chat(project: str, space: str = "") -> dict:
    key = agents.chat_key(project, space)
    return {"busy": key in agents.busy, "messages": db.all_("select id,role,kind,text from chat where project_id=? order by id", key)}


class ChatSpace(BaseModel):
    key: str = Field(max_length=40)
    name: str = Field(max_length=60)
    type: str = Field(max_length=30)
    specs: str = Field(max_length=6000)
    agent: str | None = Field(None, max_length=80)


class ChatIn(Chosen):
    project: str = Field(pattern=PROJECT)
    projectName: str = Field(max_length=60)
    space: str = Field(max_length=40)
    spaces: list[ChatSpace] = Field(max_length=60)
    text: str = Field(min_length=1, max_length=8000)
    files: list[str] = Field(max_length=10)
    folder: str | None = Field(None, max_length=300)


@ui.post("/chat")
def post_chat(d: ChatIn) -> dict:
    agents.start({**d.model_dump(exclude={"model", "modelName"}), "model": llm.picked(d.model, d.modelName)})
    return {"ok": True}


# ---- OneBot : ONE qui agit dans Acrom, quand la personne l'a activé

PROJECT_ID = Field(pattern=PROJECT)


@ui.get("/lookout/log")
def get_lookout_log(project: str, target: str = "", source: str = "", ok: bool | None = None, status: int | None = None, q: str = "",
                    after: int = 0, limit: int = 200, format: Literal["json", "jsonl"] = "json") -> Any:
    """Le journal de Lookout, filtrable ; « jsonl » : une ligne JSON par échange, pour l'exporter."""
    rows = lookout.journal(project, target, source, ok, status, q, after, limit)
    if format == "json":
        return rows
    text = "".join(json.dumps(r, ensure_ascii=False) + "\n" for r in rows)
    return Response(text, media_type="application/x-ndjson", headers={"content-disposition": 'attachment; filename="lookout.jsonl"'})


class ModeIn(BaseModel):
    project: str = PROJECT_ID
    mode: Literal["act", "simulate", "guide"] | None = None  # sans mode : arrêt d'urgence


@ui.get("/onebot")
def get_onebot(project: str) -> dict:
    return {"mode": onebot.mode_of(), "pending": onebot.pending(project), "messages": onebot.history(project)}


@ui.post("/onebot/mode", dependencies=[Depends(from_page)])
def post_onebot_mode(d: ModeIn, request: Request) -> dict:
    """Activer, changer ou couper le mode : seulement la personne, depuis la page. Sans mode, c'est l'arrêt d'urgence."""
    from_page(request)
    return onebot.activate(d.project, d.mode) if d.mode else onebot.stop()


class SayIn(Chosen):
    project: str = PROJECT_ID
    projectName: str = Field(max_length=60)
    spaces: list[ChatSpace] = Field(max_length=60)
    text: str = Field(min_length=1, max_length=4000)


@ui.post("/onebot/say", dependencies=[Depends(from_page)])
def post_onebot_say(d: SayIn, request: Request) -> dict:
    from_page(request)
    for s in d.spaces:
        F.ensure_space({"project": d.project, "projectName": d.projectName, "space": s.key, "spaceName": s.name, "type": s.type, "specs": s.specs})
    return onebot.converse(d.project, d.projectName, [s.model_dump() for s in d.spaces], d.text, llm.picked(d.model, d.modelName))


class ValidateIn(BaseModel):
    id: str = Field(pattern=r"^ob_[a-z0-9-]{1,40}$")
    ok: bool


@ui.post("/onebot/validate", dependencies=[Depends(from_page)])
def post_onebot_validate(d: ValidateIn, request: Request) -> dict:
    """Valider ou refuser ce que OneBot a préparé : un geste de la personne."""
    from_page(request)
    return onebot.resolve(d.id, d.ok)


# ---- points de restauration du Projet (la machine à remonter le temps)


@ui.get("/snapshots")
def get_snapshots(project: str) -> list[dict]:
    return timemachine.listing(project)


class SnapshotIn(BaseModel):
    project: str = PROJECT_ID
    cause: str = Field("point demandé", max_length=120)
    space: str | None = Field(None, pattern=PROJECT)


@ui.post("/snapshots", dependencies=[Depends(from_page)])
def post_snapshot(d: SnapshotIn, request: Request) -> dict:
    from_page(request)
    return timemachine.take(d.project, d.cause, A.signed(A.HUMAN), "manuel", d.space)


class RestoreIn(BaseModel):
    project: str = PROJECT_ID
    projectName: str = Field("", max_length=60)
    id: str = Field(pattern=r"^pt_[a-z0-9-]{1,40}$")
    space: str | None = Field(None, pattern=PROJECT)


@ui.post("/restore", dependencies=[Depends(from_page)])
def post_restore(d: RestoreIn, request: Request) -> dict:
    """Restaurer le Projet (TWO) ou un Space (son THREE), à la demande de la personne. Jamais par OneBot."""
    from_page(request)
    return timemachine.restore(d.project, d.id, A.signed(A.HUMAN), d.space, d.projectName)


# ---- protection : n'importe quel Space, fichier ou fact, en lecture, en écriture ou les deux


class ProtectIn(BaseModel):
    project: str = PROJECT_ID
    space: str = Field(pattern=PROJECT)
    path: str = Field("", max_length=300)
    fact: str = Field("", max_length=80)
    read: bool = False
    write: bool = False


@ui.get("/protection")
def get_protection(project: str) -> dict:
    return {"items": protection.listing(project), "types": list(spacetypes.TYPES)}


@ui.post("/protection", dependencies=[Depends(from_page)])
def post_protection(d: ProtectIn, request: Request) -> dict:
    """Seule la personne règle la protection, depuis l'interface : un agent ne peut pas lever la sienne."""
    from_page(request)
    if not d.read and not d.write and (d.path or d.fact):
        protection.clear(d.project, d.space, d.path, d.fact)
        return {"project": d.project, "space": d.space, "path": d.path, "fact": d.fact, "read": False, "write": False}
    try:
        return protection.set_(d.project, d.space, d.read, d.write, d.path, d.fact)
    except ValueError as e:
        raise HTTPException(400, str(e)) from e


# ---- voix : le modèle de reconnaissance est celui que l'administrateur a choisi


@ui.get("/voice")
def get_voice() -> dict:
    return voice.status()


@ui.post("/voice/transcribe", dependencies=[Depends(from_page)])
async def post_transcribe(request: Request) -> dict:
    from_page(request)
    audio = await request.body()
    mime = (request.headers.get("content-type") or "audio/webm").split(";")[0]
    text = await run_in_threadpool(voice.transcribe, audio, "voix." + (mime.split("/")[-1] or "webm"), mime)
    return {"text": text}


# ---- Vault et Store

api = APIRouter(prefix="/api")


@api.get("/health", tags=["santé"])
def health() -> dict:
    return {"ok": True}


@api.get("/busy", tags=["santé"])
def busy() -> dict:
    """Vrai si un agent ou le terminal travaille : le lanceur n'arrête alors pas ce conteneur."""
    return {"busy": human.term_busy() or bool(db.one("select 1 from missions where status='doing' limit 1"))}


@api.get("/vault", tags=["vault"])
def vault_names() -> dict:
    """Les noms des secrets, jamais leurs valeurs : ceux du compte, puis ceux de chaque projet."""
    v = vault()
    return {"name": v.name, "keys": v.list_keys(), "projects": {p: k for p in v.projects() if (k := v.list_keys(p))}}


class SecretIn(BaseModel):
    key: str = Field(pattern=r"^[A-Z][A-Z0-9_]{0,63}$")
    value: str = Field(min_length=1, max_length=4000)
    project: str | None = Field(None, pattern=PROJECT)


@api.post("/vault", tags=["vault"])
def vault_put(d: SecretIn, request: Request) -> dict:
    """Saisie par la personne : la valeur va au coffre et n'est jamais renvoyée."""
    from_page(request)
    vault().put(d.key, d.value, d.project)
    store.forget_access()
    return {"ok": True}


class InfisicalIn(BaseModel):
    action: Literal["connect", "disconnect"]
    clientId: str = Field("", max_length=200)
    clientSecret: str = Field("", max_length=500)
    projectId: str = Field("", max_length=200)


@api.get("/vault/infisical", tags=["vault"])
def infisical_status() -> dict:
    return {"connected": vault().name == "Infisical", "managed": vault().name == "OpenBao"}


@api.post("/vault/infisical", tags=["vault"])
def infisical_set(d: InfisicalIn, request: Request) -> dict:
    """Brancher ou débrancher le compte Infisical de la personne. Les identifiants ne sont jamais renvoyés."""
    from_page(request)
    if d.action == "connect":
        V.connect(d.clientId.strip(), d.clientSecret.strip(), d.projectId.strip())
        projects.ensure_vault_folders()
    else:
        V.disconnect()
    store.forget_access()
    return infisical_status()


class ModelIn(BaseModel):
    id: str = Field(max_length=200)
    name: str
    publisher: str = Field(max_length=80)
    open: bool
    hf: str
    context: float
    priceIn: float | None
    priceOut: float | None
    source: Literal["OpenRouter", "Hugging Face", "Jev", "Mon accès"]
    kind: Literal["conversation", "image", "video", "voix", "decision", "embeddings", "monde"]


@api.get("/models", tags=["store"])
def models(q: str = "", open: str = "all", kinds: str = "", view: str = "mine") -> dict:
    known = {"conversation", "image", "video", "voix", "decision", "embeddings", "monde"}
    return store.catalog(q[:80], open if open in ("open", "proprietary") else "all", [k for k in kinds.split(",") if k in known], "catalog" if view == "catalog" else "mine")


class OptionsIn(BaseModel):
    model: ModelIn


@api.post("/models/options", tags=["store"])
def model_options(d: OptionsIn) -> list[dict]:
    return store.options(d.model.model_dump())


class ActivateIn(BaseModel):
    model: ModelIn
    method: Literal["abonnement", "api", "openrouter", "huggingface", "local"]


@api.post("/models/activate", tags=["store"])
def model_activate(d: ActivateIn) -> dict:
    return {"message": store.activate(d.model.model_dump(), d.method)}


class AddIn(BaseModel):
    models: list[ModelIn] = Field(min_length=1, max_length=100)
    method: Literal["api", "openrouter", "huggingface"]


@api.post("/models/add", tags=["store"])
def model_add(d: AddIn) -> dict:
    return {"message": store.add_family([m.model_dump() for m in d.models], d.method)}


class AssignIn(BaseModel):
    level: Literal["one", "two", "three", "four", "five"]
    model: ModelIn | None


@api.post("/models/assign", tags=["store"])
def model_assign(d: AssignIn) -> dict:
    return {"message": store.assign(d.level, d.model.model_dump() if d.model else None)}


class IdIn(BaseModel):
    id: str


@api.post("/models/deactivate", tags=["store"])
def model_deactivate(d: IdIn) -> dict:
    store.deactivate(d.id)
    return {"ok": True}


class UrlIn(BaseModel):
    url: str = Field(min_length=10, max_length=300)


@api.post("/modelcard", tags=["store"])
def modelcard(d: UrlIn) -> dict:
    return store.analyse(d.url)


@api.post("/modelcard/keep", tags=["store"])
def modelcard_keep(d: UrlIn) -> dict:
    return {"message": store.keep_model(d.url)}


@api.get("/skills", tags=["store"])
def skills_list() -> list[dict]:
    return skills.skills()


@api.post("/skills/draft", tags=["store"])
def skills_draft(d: UrlIn) -> dict:
    return skills.draft_from_url(d.url)


class SkillSaveIn(UrlIn):
    content: str = Field(min_length=20, max_length=40_000)


@api.post("/skills/save", tags=["store"])
def skills_save(d: SkillSaveIn) -> dict:
    return {"message": skills.save(d.content, d.url)}


class SkillIn(BaseModel):
    id: str = Field(pattern=r"^[a-z0-9-]+$")


@api.post("/skills", tags=["store"])
@api.post("/skills/add", tags=["store"], include_in_schema=False)
def skills_add(d: SkillIn) -> dict:
    skills.add(d.id)
    return {"ok": True}


@api.get("/tools", tags=["store"])
def tools_list() -> list[dict]:
    return store.connections()


class ConnectIn(BaseModel):
    tool: str = Field(min_length=1, max_length=60)
    method: Literal["mcp", "api", "token", "none"]
    url: str = Field(max_length=300)
    value: str = Field(max_length=4000)


@api.post("/tools/connect", tags=["store"])
def tools_connect(d: ConnectIn) -> dict:
    return {"message": store.connect(d.tool, d.method, d.url, d.value)}


# ---- le Space Knowledge : liens entre fichiers, graphe, sources du site de documentation
@ui.get("/knowledge/graph")
def get_knowledge_graph(project: str) -> dict:
    """Les fichiers du Space Knowledge, leurs liens [[...]] et ce qui est cité sans exister."""
    from . import knowledge, wiki

    space = knowledge.space_of(project)
    if not space:
        raise HTTPException(404, "Ce projet n'a pas de Space Knowledge")
    return {"space": space, **wiki.scan(project, space)}


@ui.get("/knowledge/links")
def get_knowledge_links(project: str, path: str) -> dict:
    """Ce que cite un fichier du Space Knowledge, et ce qui le cite."""
    from . import knowledge, wiki

    space = knowledge.space_of(project)
    if not space:
        raise HTTPException(404, "Ce projet n'a pas de Space Knowledge")
    try:
        return wiki.link_page(project, space, path)
    except LookupError as e:
        raise HTTPException(404, str(e)) from e


class KnowledgeIn(BaseModel):
    project: str = Field(pattern=PROJECT)
    target: Literal["acrom", "vercel"] = "acrom"  # où la personne a choisi de publier


@ui.post("/knowledge/publish")
def post_knowledge_publish(d: KnowledgeIn, request: Request) -> dict:
    """Met la documentation du projet en ligne, avec une adresse à partager. Le geste de la personne vaut validation."""
    from . import knowledge

    from_page(request)
    try:
        return knowledge.publish(d.project, d.target)
    except LookupError as e:
        raise HTTPException(404, str(e)) from e


@ui.get("/knowledge/published")
def get_knowledge_published(project: str) -> dict:
    from . import knowledge

    return knowledge.published(project)


@ui.get("/knowledge/site")
def get_knowledge_site(project: str) -> dict:
    """Les pages publiables du Space Knowledge, sans ce qui est protégé en lecture."""
    from . import knowledge

    try:
        return knowledge.site(project)
    except LookupError as e:
        raise HTTPException(404, str(e)) from e


app.include_router(ui)
app.include_router(api)

# La documentation publiée sur l'adresse d'Acrom : lecture seule, pour qui connaît l'adresse (jeton secret). Hors de /api : la porte d'entrée
# n'en laisse passer que `/d/<espace>.<jeton>/…`, jamais autre chose. Pas dans le schéma OpenAPI.
DOCS_HEADERS = {"content-security-policy": "default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'", "x-content-type-options": "nosniff",
                "referrer-policy": "no-referrer", "x-robots-tag": "noindex", "x-frame-options": "DENY", "cache-control": "no-store"}
TOKEN = re.compile(r"^[A-Za-z0-9_-]{16,40}$")


@app.get("/docs/{token}", include_in_schema=False)
def docs_root(token: str, request: Request) -> Response:
    return RedirectResponse(request.url.path + "/", 307)


@app.get("/docs/{token}/{path:path}", include_in_schema=False)
def docs_page(token: str, path: str) -> Response:
    from . import knowledge

    html = knowledge.render_public(token, path) if TOKEN.match(token) else None
    if html is None:
        return Response("Introuvable", 404, headers=DOCS_HEADERS)
    return HTMLResponse(html, headers=DOCS_HEADERS)

# L'interface Nuxt, construite en fichiers statiques : un seul programme à lancer.
_web = os.environ.get("ACROM_WEB")
if _web and Path(_web).is_dir():
    app.mount("/", StaticFiles(directory=_web, html=True), name="interface")
