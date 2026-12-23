"""Les liens entre les fichiers du Space Knowledge : `[[titre]]` ou `[[titre|texte affiché]]`, comme dans Obsidian.

Un lien désigne un fichier Markdown du même Space par son nom (sans `.md`) ou par son titre, sans tenir compte des majuscules,
des accents, ni de la différence entre espace, tiret et souligné. Chaque fichier connaît ainsi ce qu'il cite (liens sortants) et
ce qui le cite (liens entrants) ; un lien vers un fichier qui n'existe pas est signalé, jamais inventé.
L'éditeur protège les crochets en les faisant précéder d'une barre : `\\[\\[titre\\]\\]` est donc lu comme `[[titre]]`.
"""
import re
from urllib.parse import quote
import unicodedata

from . import files as F
from . import knowledge as K
from . import protection

LINK = re.compile(r"\[\[([^\[\]|\n]{1,120})(?:\|([^\[\]\n]{1,120}))?\]\]")  # aucun crochet dans le titre : lecture linéaire


def key(s: str) -> str:
    s = unicodedata.normalize("NFD", s.strip().lower())
    s = "".join(c for c in s if not unicodedata.combining(c))
    return re.sub(r"[\s_-]+", " ", s)


def links_in(text: str) -> list[tuple[str, str]]:
    """(titre visé, texte affiché) pour chaque lien du texte."""
    plain = text.replace("\\[", "[").replace("\\]", "]")
    return [(m.group(1).strip(), (m.group(2) or m.group(1)).strip()) for m in LINK.finditer(plain)]


def _files(project: str, space: str) -> dict[str, str]:
    folder = F.space_dir(project, space)
    out = {}
    for e in F.listing(folder):
        if not e["folder"] and K.PAGE.search(e["path"]) and not K.SKIP.search(e["path"]):
            out[e["path"]] = (folder / e["path"]).read_text("utf-8", "replace")
    return out


def _index(texts: dict[str, str]) -> dict[str, str]:
    """nom ou titre normalisé → chemin ; en cas d'homonymes, le premier par ordre alphabétique."""
    idx: dict[str, str] = {}
    for p in sorted(texts):
        stem = p.rsplit("/", 1)[-1][:-3]
        for k in (key(p[:-3]), key(stem), key(K._title(p, texts[p]))):
            idx.setdefault(k, p)
    return idx


def scan(project: str, space: str) -> dict:
    texts = _files(project, space)
    idx = _index(texts)
    nodes = {p: {"path": p, "title": K._title(p, t), "out": [], "back": [], "broken": [], "private": protection.locked(project, space, "read", p)} for p, t in texts.items()}
    for p, t in texts.items():
        for title, _ in links_in(t):
            to = idx.get(key(title))
            if to is None:
                if title not in nodes[p]["broken"]:
                    nodes[p]["broken"].append(title)
            elif to != p and to not in nodes[p]["out"]:
                nodes[p]["out"].append(to)
                nodes[to]["back"].append(p)
    edges = [{"from": p, "to": to} for p, n in nodes.items() for to in n["out"]]
    return {"nodes": list(nodes.values()), "edges": edges}


def link_page(project: str, space: str, path: str) -> dict:
    """Ce que cite un fichier, ce qui le cite, et ce qui n'existe pas encore."""
    g = scan(project, space)
    by = {n["path"]: n for n in g["nodes"]}
    n = by.get(path)
    if not n:
        raise LookupError("Fichier inconnu dans ce Space")
    pick = lambda ps: [{"path": p, "title": by[p]["title"]} for p in ps]  # noqa: E731
    return {"out": pick(n["out"]), "back": pick(n["back"]), "broken": n["broken"]}


def publish(text: str, idx: dict[str, str], texts: dict[str, str]) -> str:
    """Pour le site : un lien devient un lien de page, un lien sans fichier devient son texte."""
    plain = text.replace("\\[", "[").replace("\\]", "]")

    def put(m: re.Match) -> str:
        to = idx.get(key(m.group(1)))
        shown = (m.group(2) or m.group(1)).strip()
        return f"[{shown}](/{quote(to[:-3])})" if to else shown

    return LINK.sub(put, plain)
