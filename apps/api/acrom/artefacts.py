"""Artefacts et facts (architecture, chapitre 3).

Tout fichier d'un Space est un artefact : un ID stable posé sur le fichier, des versions immuables,
un statut « en-cours » ou « stable ». Un fact est une valeur nommée à l'intérieur d'un artefact.
"""
import hashlib
import json
import re
from contextlib import contextmanager
from contextvars import ContextVar
from datetime import datetime, timezone
from pathlib import Path
from typing import Callable, Iterator

from . import protection
from .db import all_, data_dir, now, one, person, run, uid

HUMAN = "Toi"
_actor: ContextVar[tuple[str, str | None]] = ContextVar("actor", default=(HUMAN, None))
def signed(author: str) -> str:
    return person.get() or HUMAN if author == HUMAN else author


@contextmanager
def acting(author: str, mission: str | None = None) -> Iterator[None]:
    """Qui écrit en ce moment. Sans contexte d'agent, c'est la personne."""
    token = _actor.set((author, mission))
    try:
        yield
    finally:
        _actor.reset(token)


TYPES = [
    (r"\.(acrom|canvas\.json)$", "maquette"), (r"\.(md|docx|txt|pdf)$", "document"), (r"\.(csv|xlsx|json)$", "dataset"),
    (r"\.(png|jpe?g|gif|webp|svg)$", "visuel"), (r"\.(ts|tsx|js|jsx|mjs|vue|html|css|py|sh)$", "code"),
]


def type_of(path: str) -> str:
    return next((t for rx, t in TYPES if re.search(rx, path, re.I)), "fichier")


def tracked(path: str) -> bool:
    return path != "SPACE.md" and not re.search(r"(^|/)\.", path)


def _keep(data: bytes) -> str:
    h = hashlib.sha256(data).hexdigest()
    f = data_dir() / "versions" / h
    if not f.exists():
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_bytes(data)
    return h


def find(project: str, space: str, path: str) -> dict | None:
    return one("select * from artefacts where project=? and space=? and path=? and deleted=0", project, space, path)


def by_id(aid: str) -> dict | None:
    return one("select * from artefacts where id=? and deleted=0", aid)


def in_space(project: str, space: str) -> list[dict]:
    return all_("select * from artefacts where project=? and space=? and deleted=0 order by path", project, space)


# Une personne qui tape enregistre toutes les secondes : ses frappes rapprochées font une seule version.
MERGE_S = 120


def _add_version(a: dict, data: bytes, author: str, mission: str | None) -> None:
    h = _keep(data)
    author = signed(author)
    last = one("select * from artefact_versions where artefact_id=? order by version desc limit 1", a["id"])
    if last and last["hash"] == h:
        return
    pinned = last and (last["version"] == a["stable_version"] or last["version"] == 1
                       or one("select 1 from links where target=? and version=?", a["id"], last["version"]))
    if last and not pinned and author == signed(HUMAN) == last["author"]:
        age = datetime.now(timezone.utc) - datetime.fromisoformat(last["ts"].replace("Z", "+00:00"))
        if age.total_seconds() < MERGE_S:
            run("update artefact_versions set hash=?, ts=? where artefact_id=? and version=?", h, now(), a["id"], last["version"])
            return
    v = (last["version"] if last else 0) + 1
    run("insert into artefact_versions values(?,?,?,?,?,?)", a["id"], v, h, author, mission, now())
    run("update artefacts set version=?, mission_id=coalesce(?, mission_id) where id=?", v, mission, a["id"])


def _register(project: str, space: str, path: str) -> dict:
    aid = f"art_{uid()}"
    run("insert into artefacts(id,project,space,path,type,created_at) values(?,?,?,?,?,?)", aid, project, space, path, type_of(path), now())
    return by_id(aid)  # type: ignore[return-value]


def record_write(project: str, space: str, path: str, full: Path, write: Callable[[], None]) -> None:
    """Autour de toute écriture : l'état d'avant est gardé s'il ne l'était pas, puis celui d'après."""
    if not tracked(path):
        return write()
    a = find(project, space, path)
    if full.exists():
        a = a or _register(project, space, path)
        _add_version(a, full.read_bytes(), "Hors Acrom" if a["version"] else HUMAN, None)
    write()
    a = find(project, space, path) or _register(project, space, path)
    author, mission = _actor.get()
    _add_version(a, full.read_bytes(), author, mission)
    from . import reactive
    reactive.resolved(a["id"])  # réécrit après coup : la mise à jour a eu lieu, même si le contenu est identique
    from . import refs
    refs.index(project, space, path, full)  # les références {{chemin#fact}} que ce fichier contient


def record_move(project: str, space: str, src: str, dst: str) -> None:
    # Renommer ne change pas l'ID : les liens tiennent. Un dossier emporte ses fichiers.
    protection.moved(project, space, src, dst)
    for a in in_space(project, space):
        if a["path"] == src or a["path"].startswith(src + "/"):
            to = dst + a["path"][len(src):]
            run("update artefacts set path=?, type=? where id=?", to, type_of(to), a["id"])


def record_trash(project: str, space: str, path: str) -> None:
    for a in in_space(project, space):
        if a["path"] == path or a["path"].startswith(path + "/"):
            run("update artefacts set deleted=1 where id=?", a["id"])


def current_mission() -> str | None:
    return _actor.get()[1]


def versions(aid: str) -> list[dict]:
    return all_("select version,author,mission_id,ts from artefact_versions where artefact_id=? order by version desc", aid)


def content_of(aid: str, version: int) -> bytes:
    v = one("select hash from artefact_versions where artefact_id=? and version=?", aid, version)
    if not v:
        raise ValueError("Version inconnue")
    return (data_dir() / "versions" / v["hash"]).read_bytes()


def promote(aid: str, by: str | None = None) -> str | None:
    """Passage en « stable » : par la personne, ou par THREE qui vient de vérifier (`by`). Renvoie la mission dont tout est validé, s'il y en a une."""
    a = by_id(aid)
    if not a or not a["version"]:
        raise ValueError("Artefact inconnu")
    if by and by != HUMAN and protection.locked(a["project"], a["space"], "write", a["path"]):
        raise ValueError("Protégé en écriture : seule la personne le passe en stable")
    run("update artefacts set stable_version=version where id=?", aid)
    from . import knowledge, reactive
    reactive.stable_changed(aid, a["version"])
    _announce(a, by or signed(HUMAN))
    knowledge.auto(a["project"], "")  # le changelog du Space Knowledge suit
    mission = a["mission_id"]
    if not mission:
        return None
    run("insert into mission_events(mission_id,ts,event,by_agent,reason) values(?,?,?,?,?)", mission, now(), "promoted_to_stable", by or signed(HUMAN), json.dumps({"artefact": aid, "version": a["version"]}))
    if one("select 1 from artefacts where mission_id=? and deleted=0 and (stable_version is null or stable_version<>version)", mission):
        return None
    return mission


def _announce(a: dict, by: str) -> None:
    """Styx : la version validée est annoncée à son Space et à ceux qui la lient et ont encore le droit de la lire."""
    from . import styx

    to = [a["space"], *sorted({x["space"] for x in used_by(a["id"]) if x["space"] != a["space"] and not protection.hidden(a["project"], x["space"], a["space"], a["path"])})]
    styx.publish(a["project"], "artefact.stable", a["space"], to, [styx.ref(a)], sender=by, mission=a["mission_id"] or "", key=f"stable:{a['id']}:{a['version']}")


# ---- facts

NAME = re.compile(r"^[\w.-]{1,80}$")


def facts(aid: str, retired: bool = False) -> list[dict]:
    """Les facts d'un artefact. `status` : en-cours (proposé, pas encore confirmé), stable (confirmé), retired (obsolète, masqué)."""
    return all_(f"select name,value,author,human,ts,status,confirmed_by,proposal,proposal_by,note from facts where artefact_id=? {'' if retired else 'and status<>' + chr(39) + 'retired' + chr(39)} order by name", aid)


def set_fact(aid: str, name: str, value: str) -> None:
    if not by_id(aid):
        raise ValueError("Artefact inconnu")
    if not NAME.match(name):
        raise ValueError("Nom de fact invalide : lettres, chiffres, « _ », « . », « - »")
    author = _actor.get()[0]
    human = author == HUMAN
    author = signed(author)
    old = one("select value,human,status,proposal from facts where artefact_id=? and name=?", aid, name)
    if old and old["value"] == value and not old["proposal"] and (old["status"] == "stable" or not human):
        return
    if old and old["human"] and not human:
        raise ValueError(f"« {name} » a été fixé à la main (« {old['value']} »). Ne le change pas : demande d'abord à l'utilisateur.")
    a = by_id(aid)
    held = bool(not human and old and a and protection.locked(a["project"], a["space"], "write", a["path"], name))
    if old and (old["status"] == "stable" or held) and not human and old["value"] != value:
        # Un fact confirmé reste la source de vérité : un agent propose une autre valeur, elle ne remplace rien avant confirmation.
        run("update facts set proposal=?, proposal_by=? where artefact_id=? and name=?", value, author, aid, name)
        return
    # La personne qui fixe un fact le confirme du même geste ; ce qu'un agent écrit reste « en-cours » : un fact proposé, à confirmer.
    run("insert into facts(artefact_id,name,value,author,human,ts,status,confirmed_by) values(?,?,?,?,?,?,?,?) on conflict(artefact_id,name) do update set value=excluded.value, author=excluded.author, human=excluded.human, ts=excluded.ts, status=excluded.status, confirmed_by=excluded.confirmed_by, proposal=null, proposal_by=null, note=null",
        aid, name, value, author, int(human), now(), "stable" if human else "en-cours", author if human else None)
    run("insert into fact_history(artefact_id,name,value,author,ts) values(?,?,?,?,?)", aid, name, value, author, now())
    if old and old["value"] != value:
        from . import reactive
        reactive.fact_changed(aid, name, old["value"], value)


def _fact(aid: str, name: str) -> dict:
    f = one("select * from facts where artefact_id=? and name=?", aid, name)
    if not f:
        raise ValueError(f"Fact « {name} » inconnu")
    return f


def confirm_fact(aid: str, name: str, by: str) -> None:
    """« Ce fact est bien un fact » : confirmé par la personne, ou par un agent qui n'est pas celui qui l'a produit."""
    f = _fact(aid, name)
    producer = f["proposal_by"] if f["proposal"] else f["author"]
    if f["status"] == "retired":
        raise ValueError("Ce fact est retiré : rétablis-le d'abord")
    if f["status"] == "stable" and not f["proposal"]:
        return
    if by == producer:
        raise ValueError("Tu ne peux pas confirmer ce que tu as produit : un autre agent, ou la personne, doit le faire")
    value = f["proposal"] or f["value"]
    run("update facts set value=?, status='stable', confirmed_by=?, proposal=null, proposal_by=null, ts=? where artefact_id=? and name=?", value, by, now(), aid, name)
    if f["proposal"]:
        run("insert into fact_history(artefact_id,name,value,author,ts) values(?,?,?,?,?)", aid, name, value, producer, now())
        if f["proposal"] != f["value"]:
            from . import reactive
            reactive.fact_changed(aid, name, f["value"], value)


def reject_fact(aid: str, name: str, by: str) -> None:
    """Ce n'était pas un fact (ou pas cette valeur) : la proposition disparaît, le fact confirmé reste tel qu'il était."""
    f = _fact(aid, name)
    if f["proposal"]:
        run("update facts set proposal=null, proposal_by=null where artefact_id=? and name=?", aid, name)
    elif f["status"] == "en-cours":
        run("delete from facts where artefact_id=? and name=?", aid, name)
    else:
        raise ValueError("Ce fact est confirmé : seule la personne peut le retirer")


def retire_fact(aid: str, name: str, why: str) -> None:
    """Un fact obsolète : il n'est plus servi, ses références deviennent visibles comme cassées, et ce qui l'avait lu est à revoir."""
    f = _fact(aid, name)
    run("update facts set status='retired', proposal=null, proposal_by=null, note=? where artefact_id=? and name=?", why[:300], aid, name)
    from . import reactive
    reactive.fact_changed(aid, name, f["value"], "(retiré : obsolète)")


def restore_fact(aid: str, name: str, by: str) -> None:
    f = _fact(aid, name)
    if f["status"] != "retired":
        raise ValueError("Ce fact n'est pas retiré")
    run("update facts set status='stable', confirmed_by=?, note=null where artefact_id=? and name=?", by, aid, name)
    from . import reactive
    reactive.fact_changed(aid, name, "(retiré : obsolète)", f["value"])


def remove_fact(aid: str, name: str) -> None:
    run("delete from facts where artefact_id=? and name=?", aid, name)


# ---- liens : un pointeur vers un ID, jamais une copie


def link(project: str, space: str, target: str, mode: str, fact: str | None = None) -> str:
    a = by_id(target)
    if not a or a["project"] != project:
        raise ValueError("Artefact inconnu dans ce projet")
    if fact and not one("select 1 from facts where artefact_id=? and name=?", target, fact):
        raise ValueError("Fact inconnu")
    pinned = (a["stable_version"] or a["version"]) if mode == "figé" else None
    old = one("select id from links where project=? and space=? and target=? and coalesce(fact,'')=?", project, space, target, fact or "")
    if old:
        run("update links set mode=?, version=? where id=?", mode, pinned, old["id"])
        return old["id"]
    lid = f"lien_{uid()}"
    run("insert into links values(?,?,?,?,?,?,?,?,?)", lid, project, space, target, fact, mode, pinned, _actor.get()[0], now())
    return lid


def unlink(project: str, space: str, lid: str) -> None:
    run("delete from links where id=? and project=? and space=?", lid, project, space)


def links_from(project: str, space: str) -> list[dict]:
    return all_("select * from links where project=? and space=?", project, space)


def used_by(aid: str) -> list[dict]:
    return all_("select * from links where target=?", aid)


def published(a: dict) -> tuple[int, bool]:
    """Version servie aux autres Spaces : la stable si elle existe, sinon le brouillon, signalé."""
    return (a["stable_version"], True) if a["stable_version"] else (a["version"], False)


def adopt(project: str, space: str, path: str, full: Path) -> dict | None:
    """Un fichier arrivé sans passer par là (projet généré, ancien dossier) devient un artefact dès qu'on en a besoin."""
    if not tracked(path) or not full.exists():
        return find(project, space, path)
    a = find(project, space, path) or _register(project, space, path)
    if not a["version"] and full.is_file():
        _add_version(a, full.read_bytes(), HUMAN, None)
    return find(project, space, path)
