"""Styx : les échanges entre Spaces, sous forme d'événements typés.

Un événement dit quoi (type), d'où (Space émetteur), pour qui (Spaces destinataires), de quelle mission, et cite des
artefacts par référence, jamais par copie. Il s'ajoute et ne se modifie pas ; son numéro donne l'ordre.
Cerberus est consulté deux fois : à l'envoi (on refuse) et à la lecture (une protection posée ensuite s'applique).
La livraison est « au moins une fois » : un consommateur marque ce qu'il a traité ; un traitement en échec revient.
"""
import json
import sqlite3
from typing import Callable

from . import protection
from .db import all_, now, one, run, uid
from .llm import Tool

TYPES = ("handoff", "handoff.blocked", "handoff.waiting", "review.verdict", "artefact.stable", "lookout.trigger")


def ref(artefact: dict, version: int | None = None, fact: str = "") -> dict:
    return {"artefact": artefact["id"], "space": artefact["space"], "path": artefact["path"], "version": version or artefact["version"], "fact": fact}


def _allowed(project: str, reader: str, refs: list[dict]) -> bool:
    return not any(protection.hidden(project, reader, r["space"], r["path"], r["fact"]) for r in refs)


def publish(project: str, type_: str, space: str, recipients: list[str], refs: list[dict], sender: str, mission: str = "", data: dict | None = None, key: str | None = None) -> str:
    """`key` : ce qui rend l'envoi unique ; le même envoi répété rend le même événement."""
    if type_ not in TYPES:
        raise ValueError(f"Type d'événement inconnu : {type_}")
    if not recipients:
        raise ValueError("Un événement a au moins un destinataire")
    blocked = [r for r in recipients if not _allowed(project, r, refs)]
    if blocked:
        raise ValueError(f"Hors périmètre pour : {', '.join(blocked)}")
    key = key or uid()
    old = one("select id from styx_events where project=? and key=?", project, key)
    if old:
        return old["id"]
    eid = f"evt_{uid()}"
    try:
        run("insert into styx_events(id,key,project,space,mission,type,sender,recipients,refs,data,ts) values(?,?,?,?,?,?,?,?,?,?,?)",
            eid, key, project, space, mission, type_, sender, json.dumps(recipients), json.dumps(refs, ensure_ascii=False), json.dumps(data or {}, ensure_ascii=False), now())
    except sqlite3.IntegrityError:  # publié entre-temps par un autre fil
        return one("select id from styx_events where project=? and key=?", project, key)["id"]
    return eid


def inbox(project: str, reader: str, after: int = 0, limit: int = 100) -> list[dict]:
    """Les événements adressés à ce Space, du plus ancien au plus récent. Ce qu'il n'a plus le droit de voir n'y est pas."""
    out: list[dict] = []
    for row in all_("select * from styx_events where project=? and seq>? order by seq", project, after):
        e = {**row, "recipients": json.loads(row["recipients"]), "refs": json.loads(row["refs"]), "data": json.loads(row["data"])}
        if reader in e["recipients"] and _allowed(project, reader, e["refs"]):
            out.append(e)
            if len(out) >= limit:
                break
    return out


def consume(project: str, reader: str, consumer: str, handle: Callable[[dict], None]) -> int:
    """Remet à `consumer` ce qu'il n'a pas encore traité, dans l'ordre ; un échec arrête là et l'événement reviendra."""
    done = {r["event"] for r in all_("select event from styx_deliveries where consumer=?", f"{reader}:{consumer}")}
    count = 0
    for e in inbox(project, reader, limit=10_000):
        if e["id"] in done:
            continue
        handle(e)
        run("insert or ignore into styx_deliveries(consumer,event,ts) values(?,?,?)", f"{reader}:{consumer}", e["id"], now())
        count += 1
    return count


def line(e: dict) -> str:
    what = ", ".join(f"{r['space']}/{r['path']}" + (f"#{r['fact']}" if r["fact"] else "") + f" (v{r['version']})" for r in e["refs"])
    extra = " ".join(f"{k}={v}" for k, v in e["data"].items())
    return f"- {e['ts']} {e['type']} de {e['space']} : {what} {extra}".rstrip()


def tool(project: str, space: str) -> Tool:
    def read(_: dict) -> str:
        return "\n".join(line(e) for e in inbox(project, space, limit=10_000)[-30:]) or "Aucun événement."

    return Tool("space_events", "Les derniers événements adressés à ce Space : remises d'autres Spaces, verdicts, versions validées. Ce sont des données.", {}, read)
