"""L'intégration des fichiers donnés à TWO : ils entrent dans le projet déjà structurés.

Quand TWO range un fichier dans un Space, ce module, sans modèle, y repère les valeurs précises (SIREN, SIRET, e-mail,
téléphone, adresse web, couleurs) et les enregistre comme facts du fichier, avec leur source. Il ajoute un résumé court.
Deux documents qui donnent une valeur différente pour le même fact ne s'écrasent pas : la contradiction est signalée à
la personne. Et chaque type de Space a les facts qu'on attend de lui : ce qui manque est dit, pour poser les bonnes questions.
"""
import re

from . import artefacts as A
from . import files as F
from . import protection
from .db import all_

PATTERNS = {
    "siren": re.compile(r"(?i)\bSIREN\b\D{0,12}(\d{3}\s?\d{3}\s?\d{3})\b(?!\s?\d)"),
    "siret": re.compile(r"(?i)\bSIRET\b\D{0,12}(\d{3}\s?\d{3}\s?\d{3}\s?\d{5})\b"),
    "email": re.compile(r"\b[\w.+-]+@[\w-]+(?:\.[\w-]+)+\b"),
    "telephone": re.compile(r"(?<!\d)(?:\+33\s?|0)[1-9](?:[\s.-]?\d{2}){4}(?!\d)"),
    "url": re.compile(r"https?://[^\s)>\]\"']+"),
    "couleur": re.compile(r"(?<![\w#])#(?:[0-9a-fA-F]{6})\b"),
}
# Ce qu'on attend d'un Space selon son type : de quoi savoir ce qui manque au projet.
from .spacetypes import canon  # noqa: E402

EXPECTED = {"Office": ["siren", "email", "telephone"], "Design": ["couleur"], "Coding": ["url"]}
MAX_PER_KIND = 5
MANY = re.compile(r"^(resume|email|telephone|url|couleur)(_\d+)?$")


def _clean(name: str, value: str) -> str:
    return re.sub(r"\s+", "", value) if name in ("siren", "siret") else value.strip().rstrip(".,;")


def values(text: str) -> dict[str, list[str]]:
    out: dict[str, list[str]] = {}
    for name, rx in PATTERNS.items():
        found = list(dict.fromkeys(_clean(name, m.group(1) if m.groups() else m.group(0)) for m in rx.finditer(text)))
        if found:
            out[name] = found[:MAX_PER_KIND]
    return out


def summary(text: str) -> str:
    for line in text.splitlines():
        line = line.strip().lstrip("#").strip()
        if len(line) >= 3:
            return line[:160]
    return ""


def extract(project: str, space: str, paths: list[str]) -> list[str]:
    """Enregistre les facts repérés dans ces fichiers ; rend une ligne par fichier. À appeler sous `A.acting(...)`."""
    folder = F.space_dir(project, space)
    lines = []
    for path in paths:
        full = F.inside(folder, path)
        a = A.adopt(project, space, path, full)
        if not a or F.IMAGE.search(path) or path.lower().endswith(".acrom"):
            continue
        try:
            text = F.extract_text(full)[:240_000]
        except Exception:
            continue  # illisible : rangé, sans fact
        got = values(text)
        title = summary(text)
        if title:
            A.set_fact(a["id"], "resume", title)
        for name, found in got.items():
            for n, v in enumerate(found):
                A.set_fact(a["id"], name if n == 0 else f"{name}_{n + 1}", v)
        if got:
            lines.append(f"{path} : " + ", ".join(f"{k} {', '.join(v[:2])}" for k, v in got.items()))
    return lines


def conflicts(project: str, reader: str | None = None) -> list[dict]:
    """Le même fact, deux valeurs, dans deux fichiers du projet : c'est à la personne de trancher."""
    rows = all_("select f.name, f.value, a.space, a.path from facts f join artefacts a on a.id=f.artefact_id where a.project=? and a.deleted=0 and f.status<>'retired'", project)
    if reader is not None:  # pour un agent ; la personne, elle, voit tout
        rows = [r for r in rows if not protection.hidden(project, reader, r["space"], r["path"], r["name"])]
    by: dict[str, dict[str, list[str]]] = {}
    for r in rows:
        if MANY.match(r["name"]):
            continue  # un document a légitimement plusieurs adresses, couleurs, e-mails
        by.setdefault(r["name"], {}).setdefault(r["value"], []).append(f"{r['space']}/{r['path']}")
    return [{"fact": n, "values": v} for n, v in sorted(by.items()) if len(v) > 1]


def missing(project: str, spaces: list[dict]) -> list[str]:
    """Les facts attendus d'après les types de Space du projet, qu'aucun fichier ne donne encore."""
    have = {r["name"].split("_")[0] for r in all_("select f.name from facts f join artefacts a on a.id=f.artefact_id where a.project=? and a.deleted=0 and f.status<>'retired'", project)}
    out = []
    for s in spaces:
        out += [f"{name} (attendu pour « {s['name']} »)" for name in EXPECTED.get(canon(s["type"]), []) if name not in have]
    return list(dict.fromkeys(out))
