"""Références dynamiques : un document écrit `{{chemin#fact}}` au lieu de recopier la valeur.

    {{societe.md#adresse}}          le fact « adresse » du fichier societe.md, dans le même Space
    {{write:societe.md#adresse}}    le même, dans le Space « write »

    {{design:logo.svg}}             le fichier lui-même : l'adresse de son image, ou son texte s'il s'agit d'un document

Le fichier garde la référence ; ceux qui le lisent depuis un autre Space voient la valeur d'aujourd'hui. Changer le fact
met donc à jour tous les documents qui le citent, sans mission et sans modèle. Le fact reste la source unique.
Une référence inconnue, ou vers un Space protégé, n'est jamais remplacée par une valeur inventée : elle reste visible,
et la vérification d'une mission la refuse.
"""
import re
from urllib.parse import quote

from . import artefacts as A
from . import files as F
from .db import all_, one, run

from . import protection  # noqa: E402

# Chaque morceau a une seule façon de correspondre (mots séparés par une seule espace, un seul blanc avant « }} ») :
# pas de retour en arrière, donc un texte piégé ne ralentit pas la lecture (SonarCloud S8786).
REF = re.compile(r"\{\{[ \t]*(?:([\w-]+):)?([\w./-]+(?: [\w./-]+)*)[ \t]*(?:#[ \t]*([\w.-]+)[ \t]*)?\}\}")
FILE = re.compile(r"^[\w][\w ./-]*\.\w{1,5}$")  # sans #fact, la référence doit être un fichier : {{ item.name }} d'un modèle Vue n'en est pas une
INLINE = re.compile(r"\.(md|txt|csv|json|html?)$", re.I)  # un document se cite par son texte, une image ou un PDF par son adresse
TEXT = re.compile(r"\.(md|txt|html|csv|json|svg|ts|js|vue|py|css)$", re.I)


def find(text: str) -> list[tuple[str | None, str, str]]:
    """(Space, chemin, fact) ; le fact est vide quand la référence vise le fichier entier."""
    return [(m.group(1), m.group(2).strip(), m.group(3) or "") for m in REF.finditer(text) if m.group(3) or FILE.match(m.group(2).strip())]


def protected(project: str, space: str) -> bool:
    """Un Space protégé en lecture : la personne l'a réglé ainsi (ou c'est un ancien Space Legal ou Finance, resté tel quel)."""
    return protection.locked(project, space, "read")


def lookup(project: str, here: str, space: str | None, path: str, name: str, at: str | None = None, reader: str | None = None) -> tuple[dict | None, str]:
    """(artefact, fact) trouvés, ou (None, raison). `at` : la date d'une ancienne version, pour y retrouver la valeur de son époque."""
    space = space or here
    reader = here if reader is None else reader
    if space != reader and protected(project, space):
        return None, "Space protégé"
    a = A.find(project, space, path)
    if not a:
        known = [x for x in A.in_space(project, space) if x["path"].rsplit("/", 1)[-1] == path]
        a = known[0] if len(known) == 1 else None
    if not a:
        return None, f"fichier « {path} » inconnu dans « {space} »"
    if protection.hidden(project, reader, space, a["path"], name):  # sur le chemin réel, après la recherche par nom
        return None, "fichier ou fact protégé"
    fact = next((f for f in A.facts(a["id"], retired=True) if f["name"] == name), None) if name else None
    if fact and fact["status"] == "retired":
        return None, f"fact « {name} » retiré, il est obsolète : {fact['note'] or 'plus à jour'}"
    if fact and at:  # une ancienne version garde les valeurs de son époque
        then = one("select value from fact_history where artefact_id=? and name=? and ts<=? order by id desc limit 1", a["id"], name, at)
        if then:
            fact = {**fact, "value": then["value"]}
    if not name:  # le fichier lui-même
        return {"artefact": a, "fact": None}, ""
    return ({"artefact": a, "fact": fact}, "") if fact else (None, f"fact « {name} » inconnu dans « {path} »")


def render(project: str, here: str, text: str, at: str | None = None, reader: str | None = None) -> tuple[str, list[dict], list[str]]:
    """Le texte avec les valeurs d'aujourd'hui, les références résolues, et celles qui ne le sont pas."""
    used: list[dict] = []
    broken: list[str] = []

    def put(m: re.Match) -> str:
        path, name = m.group(2).strip(), m.group(3) or ""
        if not name and not FILE.match(path):
            return m.group(0)  # pas une référence d'Acrom
        found, why = lookup(project, here, m.group(1), path, name, at, reader)
        if not found:
            if name or m.group(1):  # un fichier cité sans Space n'est peut-être qu'une expression de modèle : on le laisse
                broken.append(f"{m.group(0)} ({why})")
            return m.group(0)
        used.append(found)
        return found["fact"]["value"] if found["fact"] else _file(found["artefact"])

    return REF.sub(put, text), used, broken


def _file(a: dict) -> str:
    """Le fichier cité, tel qu'il est publié : son texte pour un document, l'adresse de la version stable pour une image."""
    version, _ = A.published(a)
    if INLINE.search(a["path"]):
        try:
            return A.content_of(a["id"], version).decode("utf-8")[:20000]
        except (ValueError, UnicodeDecodeError, OSError):
            return ""
    return f"/api/ui/asset?project={quote(a['project'])}&space={quote(a['space'])}&path={quote(a['path'])}"


def sync(a: dict, text: str) -> None:
    """Quelles références ce fichier contient : de quoi savoir qui dépend de quel fact."""
    run("delete from refs where artefact=?", a["id"])
    for space, path, name in find(text):
        src = space or a["space"]
        run("insert or ignore into refs values(?,?,?,?,?)", a["id"], a["project"], src, path, name)


def index(project: str, space: str, path: str, full) -> None:
    a = A.find(project, space, path)
    if not a or not TEXT.search(path):
        return
    try:
        sync(a, full.read_text("utf-8")[:2_000_000])
    except (OSError, UnicodeDecodeError):
        run("delete from refs where artefact=?", a["id"])


def users_of(aid: str, name: str) -> list[dict]:
    """Les artefacts qui citent ce fact : ils sont à jour d'eux-mêmes."""
    src = A.by_id(aid)
    if not src:
        return []
    rows = all_("select * from refs where project=? and source_space=? and fact=?", src["project"], src["space"], name)
    out = []
    for r in rows:
        if r["source_path"] == src["path"] or r["source_path"] == src["path"].rsplit("/", 1)[-1]:
            a = A.by_id(r["artefact"])
            if a:
                out.append(a)
    return out


def broken_in(project: str, space: str, path: str) -> list[str]:
    """Les références d'un fichier qui ne mènent à rien."""
    full = F.inside(F.space_dir(project, space), path)
    if not TEXT.search(path) or not full.exists():
        return []
    try:
        return render(project, space, full.read_text("utf-8"))[2]
    except UnicodeDecodeError:
        return []
