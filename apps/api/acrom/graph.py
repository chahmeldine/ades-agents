"""Le graphe des harnais : qui dépend de qui, déduit de ce qui se passe vraiment.

Rien à saisir. Une dépendance existe quand un Space a lu, cité ou lié ce qu'un autre Space produit :
  lecture      une mission du Space a lu un artefact ou un fact de l'autre ;
  référence    un de ses fichiers cite {{chemin#fact}} ;
  lien         il pointe vers un artefact de l'autre.
Le sens va de la source vers celui qui en dépend : Brand → Social veut dire « Social dépend de Brand ».
Les noms d'artefacts ne sortent pas du graphe : seuls les Spaces, les nombres et les « à revoir » y figurent.
"""
from . import artefacts as A
from .db import all_


def edges(project: str) -> list[dict]:
    found: dict[tuple[str, str], dict] = {}

    def add(src: str, to: str, how: str, artefact: str) -> None:
        if src == to:
            return
        e = found.setdefault((src, to), {"from": src, "to": to, "via": set(), "artefacts": set(), "stale": set()})
        e["via"].add(how)
        e["artefacts"].add(artefact)

    for r in all_("select i.mission, i.artefact from inputs i join artefacts s on s.id=i.artefact where s.project=? group by i.mission, i.artefact", project):
        src = A.by_id(r["artefact"])
        for out in all_("select id,space from artefacts where mission_id=? and deleted=0", r["mission"]):
            if src:
                add(src["space"], out["space"], "lecture", out["id"])
    for r in all_("select * from refs where project=?", project):
        a = A.by_id(r["artefact"])
        if a:
            add(r["source_space"], a["space"], "référence", a["id"])
    for r in all_("select * from links where project=?", project):
        t = A.by_id(r["target"])
        if t:
            add(t["space"], r["space"], "lien", r["id"])
    open_ = all_("select artefact, cause from stale where project=? and resolved is null", project)
    for s in open_:
        a, c = A.by_id(s["artefact"]), A.by_id(s["cause"])
        if a and c and (c["space"], a["space"]) in found:
            found[(c["space"], a["space"])]["stale"].add(a["id"])
    return [{"from": e["from"], "to": e["to"], "via": sorted(e["via"]), "artefacts": len(e["artefacts"]), "stale": len(e["stale"])} for e in sorted(found.values(), key=lambda e: (e["from"], e["to"]))]


def impact(project: str, space: str) -> list[dict]:
    """Si ce Space change : quels Spaces en dépendent, directement puis de proche en proche."""
    graph = edges(project)
    seen, out, level = {space}, [], [space]
    depth = 0
    while level:
        depth += 1
        nxt = []
        for s in level:
            for e in graph:
                if e["from"] == s and e["to"] not in seen:
                    seen.add(e["to"])
                    nxt.append(e["to"])
                    out.append({"space": e["to"], "depth": depth, "via": e["via"], "after": s, "stale": e["stale"]})
        level = nxt
    return out


def mermaid(project: str, names: dict[str, str]) -> str:
    lines = ["graph TD"]
    for e in edges(project):
        label = "·".join(e["via"]) + (f" ({e['stale']} à revoir)" if e["stale"] else "")
        lines.append(f"    {e['from']}[{names.get(e['from'], e['from'])}] -->|{label}| {e['to']}[{names.get(e['to'], e['to'])}]")
    return "\n".join(lines)
