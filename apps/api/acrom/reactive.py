"""Réactivité : quand une source change, on sait ce qui en dépend.

Une mission qui lit un artefact d'un autre Space (ou un fact) le laisse dans `inputs` : quoi, quelle version, quelle valeur.
Les artefacts que cette mission a produits en dépendent. Quand ensuite un fact change, ou qu'une nouvelle version de la
source devient stable, ces artefacts passent « à revoir » : avec la cause, l'ancienne et la nouvelle valeur. Ce qui en
dépend à son tour est signalé aussi, pour qu'on les remette à jour dans l'ordre.

Rien n'est réécrit tout seul : l'artefact garde sa version, ses anciennes versions restent intactes, et c'est une mission
(vérifiée, puis validée) qui le met à jour. Un lien « figé » ne bouge pas : il a choisi sa version.
Un artefact cesse d'être « à revoir » dès qu'il est réécrit.
"""
from . import artefacts as A
from . import protection
from .db import all_, now, one, run


def record_input(mission: str, aid: str, version: int | None, fact: str = "", value: str = "") -> None:
    run("insert into inputs values(?,?,?,?,?,?) on conflict(mission,artefact,fact) do update set version=excluded.version, value=excluded.value, ts=excluded.ts",
        mission, aid, fact, version, value, now())


def record_read(a: dict, version: int | None, mission: str | None = None, only: str | None = None) -> None:
    """Cette mission a lu cet artefact, tel qu'il est : ses facts avec leurs valeurs d'aujourd'hui."""
    mission = mission or A.current_mission()
    if not mission:
        return
    facts = A.facts(a["id"])
    if only is None:
        record_input(mission, a["id"], version)
    for f in facts:
        if only is None or f["name"] == only:
            record_input(mission, a["id"], version, f["name"], f["value"])


def _mark(project: str, aid: str, cause: str, fact: str, old: str, new: str, via: str, direct: bool) -> None:
    open_ = one("select id from stale where artefact=? and cause=? and fact=? and resolved is null", aid, cause, fact)
    if open_:
        run("update stale set new=?, ts=? where id=?", new, now(), open_["id"])
    else:
        run("insert into stale(project,artefact,cause,fact,old,new,via,direct,ts) values(?,?,?,?,?,?,?,?,?)", project, aid, cause, fact, old, new, via, int(direct), now())


def _outputs(mission: str, skip: str) -> list[dict]:
    return all_("select * from artefacts where mission_id=? and deleted=0 and id<>?", mission, skip)


def _spread(project: str, source: str, readers: list[str], cause: str, fact: str, old: str, new: str) -> None:
    """Les artefacts produits par ces missions sont touchés ; puis, de proche en proche, ceux qui les ont lus."""
    seen = {source}
    front = [(m, source, True) for m in readers]
    while front:
        mission, via, direct = front.pop(0)
        for out in _outputs(mission, source):
            if out["id"] in seen:
                continue
            seen.add(out["id"])
            _mark(project, out["id"], cause, fact, old, new, "" if direct else via, direct)
            front += [(r["mission"], out["id"], False) for r in all_("select distinct mission from inputs where artefact=?", out["id"])]


def fact_changed(aid: str, name: str, old: str, new: str) -> None:
    a = A.by_id(aid)
    if not a:
        return
    # lu en entier (le fact y est peut-être cité) ou lu comme fact : seul celui qui a déjà la nouvelle valeur n'est pas touché
    readers = [r["mission"] for r in all_("select distinct mission from inputs where artefact=? and fact='' and mission not in (select mission from inputs where artefact=? and fact=? and value=?)", aid, aid, name, new)]
    readers += [r["mission"] for r in all_("select distinct mission from inputs where artefact=? and fact=? and value<>?", aid, name, new) if r["mission"] not in readers]
    _spread(a["project"], aid, readers, aid, name, old, new)


def stable_changed(aid: str, version: int) -> None:
    a = A.by_id(aid)
    if not a:
        return
    readers = [r["mission"] for r in all_("select distinct mission from inputs where artefact=? and fact='' and coalesce(version,0)<?", aid, version)]
    _spread(a["project"], aid, readers, aid, "", "", f"version {version}")


def resolved(aid: str) -> None:
    run("update stale set resolved=? where artefact=? and resolved is null", now(), aid)


def open_for(aid: str) -> list[dict]:
    return all_("select * from stale where artefact=? and resolved is null order by id", aid)


def reason(row: dict, reader: str | None = None) -> str:
    """`reader` : le Space qui lira la raison ; None = la personne. Une valeur protégée n'y figure pas."""
    src = A.by_id(row["cause"])
    if reader is not None and src and protection.hidden(src["project"], reader, src["space"], src["path"], row["fact"] or ""):
        return "une source protégée a changé"
    where = f"« {src['path']} »" if src else "une source supprimée"
    if row["fact"]:
        what = f"le fact {row['fact']} de {where} est passé de « {row['old']} » à « {row['new']} »"
    else:
        what = f"{where} a une nouvelle version stable ({row['new']})"
    if not row["direct"]:
        via = A.by_id(row["via"])
        what += f", et « {via['path'] if via else '?'} », dont cet artefact dépend, est lui-même à revoir"
    return what


def listing(project: str, reader: str | None = None) -> list[dict]:
    """Les artefacts à revoir du projet, du plus direct au plus indirect."""
    out, seen = [], set()
    for r in all_("select * from stale where project=? and resolved is null order by direct desc, id", project):
        a = A.by_id(r["artefact"])
        if a and a["id"] not in seen:  # un artefact touché de deux façons n'apparaît qu'une fois, la plus directe d'abord
            seen.add(a["id"])
            out.append({"artefact": a["id"], "space": a["space"], "path": a["path"], "cause": r["cause"], "via": r["via"], "direct": bool(r["direct"]), "why": reason(r, reader)})
    return out
