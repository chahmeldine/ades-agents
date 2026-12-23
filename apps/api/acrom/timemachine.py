"""La machine à remonter le temps du Projet : des points de restauration, du Projet entier ou d'un seul Space.

Un point garde les fichiers des Spaces et l'état de leurs artefacts (versions, facts, liens, à-revoir). Les contenus des versions
sont déjà immuables dans `data/versions` : le point ne garde que ce qui les désigne. Aucune valeur de secret n'y entre : les fichiers
`.env`, clés et configurations sensibles sont laissés de côté, et le Vault est ailleurs.
Une restauration prend d'abord un point « avant restauration » : elle se défait elle-même. Elle ne défait pas ce qui est sorti d'Acrom.
"""
import io
import json
import os
import re
import shutil
import zipfile
from datetime import datetime, timedelta, timezone
from pathlib import Path

from . import files as F
from .db import all_, create_mission, data_dir, mission_event, now, one, run, set_mission, uid

MAX_FILE = 50_000_000  # au-delà, le fichier reste en place mais n'entre pas dans le point
SECRET = re.compile(r"(^|/)(\.env[^/]*|\.mcp\.json|id_rsa|id_ed25519|secrets?\.(json|ya?ml)|[^/]*\.(pem|key|p12|pfx|age))$", re.I)

def days() -> float:
    """Un point par semaine par défaut ; l'administrateur change la durée par ACROM_SNAPSHOT_DAYS."""
    try:
        return max(0.0, float(os.environ.get("ACROM_SNAPSHOT_DAYS") or 7))
    except ValueError:
        return 7.0


def _folder(project: str) -> Path:
    d = data_dir() / "snapshots" / project
    d.mkdir(parents=True, exist_ok=True)
    return d


def spaces_of(project: str) -> list[str]:
    """Tous les Spaces connus du projet : ceux qui ont des artefacts, un dossier nommé ou un dossier de données."""
    found = {r["space"] for r in all_("select distinct space from artefacts where project=?", project)}
    found |= {k.split("|")[1] for k in F._registry() if k.split("|")[0] == project}
    base = data_dir() / "files" / project
    if base.is_dir():
        found |= {p.name for p in base.iterdir() if p.is_dir() and F.ID.match(p.name)}
    return sorted(s for s in found if F.ID.match(s))


def _kept(rel: str) -> bool:
    return not F.IGNORED.search(rel) and not F.SENSITIVE.search(rel) and not SECRET.search(rel)


def _tables(project: str, spaces: list[str]) -> dict:
    marks = ",".join("?" * len(spaces)) or "''"
    arts = all_(f"select * from artefacts where project=? and space in ({marks})", project, *spaces)
    ids = [a["id"] for a in arts]
    inn = ",".join("?" * len(ids)) or "''"
    return {
        "artefacts": arts,
        "artefact_versions": all_(f"select * from artefact_versions where artefact_id in ({inn})", *ids),
        "facts": all_(f"select * from facts where artefact_id in ({inn})", *ids),
        "fact_history": all_(f"select * from fact_history where artefact_id in ({inn})", *ids),
        "links": all_(f"select * from links where project=? and space in ({marks})", project, *spaces),
        "stale": all_(f"select * from stale where project=? and artefact in ({inn})", project, *ids),
        "refs": all_(f"select * from refs where project=? and artefact in ({inn})", project, *ids),
    }


def take(project: str, cause: str, by: str = "Toi", kind: str = "manuel", space: str | None = None) -> dict:
    """Un point de restauration du Projet (ou d'un Space). `kind` : manuel, régulier, automatique, avant-restauration."""
    spaces = [space] if space else spaces_of(project)
    buf, count, skipped = io.BytesIO(), 0, 0
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
        for s in spaces:
            folder = F.space_dir(project, s)
            for f in sorted(folder.rglob("*")):
                rel = f.relative_to(folder).as_posix()
                if not f.is_file() or f.is_symlink() or not _kept(rel):
                    continue
                if f.stat().st_size > MAX_FILE:
                    skipped += 1
                    continue
                z.write(f, f"files/{s}/{rel}")
                count += 1
        z.writestr("state.json", json.dumps({"project": project, "spaces": spaces, "tables": _tables(project, spaces)}, ensure_ascii=False))
    sid = f"pt_{uid()}"
    (_folder(project) / f"{sid}.zip").write_bytes(buf.getvalue())
    run("insert into snapshots(id,project,space,kind,cause,by_who,ts,files,skipped) values(?,?,?,?,?,?,?,?,?)", sid, project, space, kind, cause[:200], by, now(), count, skipped)
    return one("select * from snapshots where id=?", sid)  # type: ignore[return-value]


def listing(project: str) -> list[dict]:
    return all_("select id,space,kind,cause,by_who,ts,files,skipped from snapshots where project=? order by ts desc, rowid desc", project)


def due(project: str) -> bool:
    """Le point régulier est dû quand le dernier (de n'importe quelle cause) date de plus que la durée choisie."""
    d = days()
    if d <= 0:
        return False
    last = one("select ts from snapshots where project=? and space is null order by ts desc limit 1", project)
    return not last or datetime.fromisoformat(last["ts"].replace("Z", "+00:00")) < datetime.now(timezone.utc) - timedelta(days=d)


def ensure_regular(project: str) -> dict | None:
    """Appelé quand on travaille sur le projet : prend le point de la semaine s'il manque."""
    if not any(True for _ in spaces_of(project)) or not due(project):
        return None
    return take(project, "point régulier", "Acrom", "régulier")


def _clear(folder: Path) -> None:
    for f in sorted(folder.rglob("*"), reverse=True):
        rel = f.relative_to(folder).as_posix()
        if _kept(rel) and not f.is_symlink():
            if f.is_file():
                f.unlink()
            elif f.is_dir() and not any(f.iterdir()):
                f.rmdir()


def restore(project: str, sid: str, by: str, space: str | None = None, project_name: str = "") -> dict:
    """Remet le Projet (ou un Space) dans l'état d'un point. Le point « avant restauration » est pris d'abord."""
    snap = one("select * from snapshots where id=? and project=?", sid, project)
    if not snap:
        raise ValueError("Point de restauration inconnu")
    if snap["space"] and space and snap["space"] != space:
        raise ValueError("Ce point ne contient pas ce Space")
    path = _folder(project) / f"{sid}.zip"
    if not path.exists():
        raise ValueError("Le fichier de ce point a disparu")
    whole = space is None
    if whole and snap["space"]:
        raise ValueError("Ce point ne contient qu'un Space : restaurez ce Space")
    level, agent = ("two", f"TWO-{project_name or project}") if whole else ("three", f"THREE-{space}")
    mission = create_mission(project, level, agent, by, f"Restaurer {'le Projet' if whole else 'le Space ' + str(space)} au point « {snap['cause']} » ({snap['ts']})")
    before = take(project, f"avant la restauration du point « {snap['cause']} »", by, "avant-restauration", space)
    mission_event(mission, "snapshot", agent, before["id"])
    with zipfile.ZipFile(path) as z:
        state = json.loads(z.read("state.json"))
        have = state["spaces"] if whole else [space]
        names = z.namelist()
        for s in have:
            if s not in state["spaces"]:
                raise ValueError("Ce Space n'est pas dans ce point")
        for s in have:
            folder = F.space_dir(project, s)
            _clear(folder)
            for n in names:
                if n.startswith(f"files/{s}/"):
                    rel = n[len(f"files/{s}/"):]
                    if rel and _kept(rel):
                        target = F.inside(folder, rel)
                        target.parent.mkdir(parents=True, exist_ok=True)
                        target.write_bytes(z.read(n))
    _restore_rows(project, have, state["tables"])
    mission_event(mission, "restored", agent, sid)
    set_mission(mission, status="done", ended_at=now(), summary=f"Restauré au point {sid}. Un point « avant restauration » ({before['id']}) permet de revenir en arrière.")
    return {"mission": mission, "before": before["id"], "restored": sid, "spaces": have}


def _insert(table: str, rows: list[dict]) -> None:
    for r in rows:
        cols = list(r)
        run(f"insert or replace into {table}({','.join(cols)}) values({','.join('?' * len(cols))})", *r.values())


def _restore_rows(project: str, spaces: list[str], tables: dict) -> None:
    marks = ",".join("?" * len(spaces)) or "''"
    current = all_(f"select id from artefacts where project=? and space in ({marks})", project, *spaces)
    ids = [a["id"] for a in current] + [a["id"] for a in tables["artefacts"]]
    inn = ",".join("?" * len(ids)) or "''"
    for t in ("facts", "fact_history", "artefact_versions"):
        run(f"delete from {t} where artefact_id in ({inn})", *ids)
    run(f"delete from stale where project=? and artefact in ({inn})", project, *ids)
    run(f"delete from refs where project=? and artefact in ({inn})", project, *ids)
    run(f"delete from links where project=? and space in ({marks})", project, *spaces)
    run(f"delete from artefacts where project=? and space in ({marks})", project, *spaces)
    for t in ("artefacts", "artefact_versions", "facts", "fact_history", "links", "stale", "refs"):
        _insert(t, tables[t])
