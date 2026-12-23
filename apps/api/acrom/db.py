"""SQLite. Même fichier et même schéma que l'ancien backend : les données existantes restent lisibles."""
import json
import time
import os
import sqlite3
import threading
import uuid
from contextvars import ContextVar
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

# En équipe, le nom de la personne connectée, donné par la porte d'entrée. Vide quand on est seul.
person: ContextVar[str] = ContextVar("person", default="")

SCHEMA = """
create table if not exists missions(id text primary key, project_id text, parent_id text, level text, agent_name text, executor text, verifier text,
  rework_count integer default 0, requester text, task text, status text, created_at text, ended_at text, cost_usd real default 0, tokens integer default 0, summary text, hours real default 0);
create table if not exists mission_events(id integer primary key, mission_id text, ts text, event text, by_agent text, reason text);
create table if not exists chat(id integer primary key, project_id text, ts text, role text, kind text, text text);
create table if not exists models(id text primary key, method text, created_at text);
create table if not exists connections(tool text primary key, method text, url text, secret_key text, created_at text);
create table if not exists custom_models(id text primary key, data text);
create table if not exists levels(level text primary key, choice text);
create table if not exists mission_usage(id integer primary key, mission_id text, agent text, model text, tokens_in integer default 0, tokens_out integer default 0, tools text, cost_usd real default 0);
create table if not exists audit(id integer primary key, ts text, agent text, keys text, command text, code integer);
create table if not exists artefacts(id text primary key, project text, space text, path text, type text, version integer default 0, stable_version integer, mission_id text, deleted integer default 0, created_at text);
create unique index if not exists artefacts_path on artefacts(project, space, path) where deleted=0;
create table if not exists artefact_versions(artefact_id text, version integer, hash text, author text, mission_id text, ts text, primary key(artefact_id, version));
create table if not exists facts(artefact_id text, name text, value text, author text, human integer default 0, ts text, status text default 'en-cours', confirmed_by text, proposal text, proposal_by text, note text, primary key(artefact_id, name));
create table if not exists fact_history(id integer primary key, artefact_id text, name text, value text, author text, ts text);
create table if not exists links(id text primary key, project text, space text, target text, fact text, mode text, version integer, author text, ts text);
create virtual table if not exists mem using fts5(project unindexed, space unindexed, kind unindexed, path unindexed, body, tokenize='unicode61 remove_diacritics 2');
create table if not exists mem_files(project text, space text, path text, at real, primary key(project, space, path));
create table if not exists inputs(mission text, artefact text, fact text, version integer, value text, ts text, primary key(mission, artefact, fact));
create table if not exists stale(id integer primary key, project text, artefact text, cause text, fact text, old text, new text, via text, direct integer, ts text, resolved text);
create index if not exists stale_open on stale(artefact) where resolved is null;
create table if not exists refs(artefact text, project text, source_space text, source_path text, fact text, primary key(artefact, source_space, source_path, fact));
create table if not exists memory_entries(id text primary key, project text, space text, rule text, cue text, status text, version integer, uses integer, wins integer, losses integer, created_by text, reviewed_by text, approved_by text, source text, evidence text, created_at text, updated_at text);
create table if not exists memory_history(entry text, version integer, rule text, cue text, status text, by_who text, ts text, why text);
create table if not exists memory_uses(mission text, entry text, outcome text, ts text, primary key(mission, entry));
create table if not exists snapshots(id text primary key, project text, space text, kind text, cause text, by_who text, ts text, files integer, skipped integer);
create table if not exists docs_public(project text primary key, token text, ts text, pages text);
create table if not exists docs_sites(project text primary key, url text, ts text, pages integer);
create table if not exists protection(project text, space text, path text default '', fact text default '', r integer, w integer, primary key(project, space, path, fact));
create table if not exists onebot(person text primary key, mode text, since text);
create table if not exists onebot_pending(id text primary key, project text, person text, command text, why text, status text, ts text);
create table if not exists onebot_log(id integer primary key, project text, person text, turn integer, hash text, ts text);
-- Rapport de Review d'une tentative (Minos) : on ajoute, on ne corrige jamais.
create table if not exists reviews(id integer primary key, mission text, attempt integer, verdict text, reason text, files text, ts text, criteria text);
create trigger if not exists reviews_no_update before update on reviews begin select raise(abort, 'un rapport de review ne se modifie pas'); end;
create trigger if not exists reviews_no_delete before delete on reviews begin select raise(abort, 'un rapport de review ne s''efface pas'); end;
-- Styx : événements typés (ajout seul, ordonnés par seq) et ce que chaque consommateur a déjà traité.
create table if not exists styx_events(seq integer primary key autoincrement, id text unique, key text, project text, space text, mission text, type text, sender text, recipients text, refs text, data text, ts text, unique(project, key));
create trigger if not exists styx_no_update before update on styx_events begin select raise(abort, 'un événement ne se modifie pas'); end;
create trigger if not exists styx_no_delete before delete on styx_events begin select raise(abort, 'un événement ne s''efface pas'); end;
create table if not exists styx_deliveries(consumer text, event text, ts text, primary key(consumer, event));
-- Lookout : ce qui est mis en œuvre et surveillé, les relevés, et les triggers (un seul ouvert par cible et par cause).
create table if not exists lookout_targets(id text primary key, project text, kind text, label text, url text, chat text, since text, every integer, unique(project, label));
-- Le journal de Lookout : chaque échange tel qu'il a eu lieu. On ajoute ; on ne réécrit pas ; seule la rétention efface.
create table if not exists lookout_log(seq integer primary key autoincrement, ts text, project text, target text, source text, ok integer, method text, url text, status integer, ms integer, size integer, headers text, body text, note text);
create index if not exists lookout_log_target on lookout_log(target, seq);
create index if not exists lookout_log_project on lookout_log(project, seq);
create trigger if not exists lookout_log_no_update before update on lookout_log begin select raise(abort, 'le journal ne se réécrit pas'); end;
create table if not exists lookout_items(target text, item text, count integer, state text, primary key(target, item));
create table if not exists lookout_triggers(id text primary key, project text, target text, cause text, summary text, ts text, closed_at text);
create unique index if not exists lookout_open on lookout_triggers(target, cause) where closed_at is null;
create table if not exists plans(id text primary key, project text, mission text, status text, ctx text, created_at text);
create table if not exists plan_steps(plan text, id text, space text, task text, needs text, after text, mission text, status text, note text, primary key(plan, id));
"""


def data_dir() -> Path:
    return Path(os.environ.get("ACROM_DATA") or Path.cwd() / "data").resolve()


_lock = threading.RLock()
_conn: sqlite3.Connection | None = None
_path: Path | None = None


def conn() -> sqlite3.Connection:
    global _conn, _path
    path = data_dir() / "acrom.db"
    with _lock:
        if _conn is None or _path != path:
            path.parent.mkdir(parents=True, exist_ok=True)
            _conn = sqlite3.connect(path, check_same_thread=False, isolation_level=None)
            _conn.row_factory = sqlite3.Row
            _conn.executescript(SCHEMA)
            # Bases créées avant l'historique détaillé : on ajoute l'heure, la tentative, l'étape et la durée de chaque appel.
            have = {r["name"] for r in _conn.execute("pragma table_info(mission_usage)")}
            for col, kind in (("ts", "text"), ("attempt", "integer default 0"), ("step", "text"), ("ms", "integer default 0")):
                if col not in have:
                    _conn.execute(f"alter table mission_usage add column {col} {kind}")
            # Bases créées avant qu'un fact ait un statut : ceux fixés à la main sont déjà confirmés, les autres restent à confirmer.
            facts = {r["name"] for r in _conn.execute("pragma table_info(facts)")}
            if "status" not in facts:
                for col in ("status text default 'en-cours'", "confirmed_by text", "proposal text", "proposal_by text", "note text"):
                    _conn.execute(f"alter table facts add column {col}")
                _conn.execute("update facts set status='stable', confirmed_by=author where human=1")
            _path = path
        return _conn


def all_(sql: str, *p: Any) -> list[dict]:
    with _lock:
        return [dict(r) for r in conn().execute(sql, p).fetchall()]


def one(sql: str, *p: Any) -> dict | None:
    rows = all_(sql, *p)
    return rows[0] if rows else None


def run(sql: str, *p: Any) -> None:
    with _lock:
        conn().execute(sql, p)


def uid() -> str:
    return str(uuid.uuid4())[:8]


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


def mission_event(mission: str, event: str, by: str, reason: str | None = None) -> None:
    run("insert into mission_events(mission_id,ts,event,by_agent,reason) values(?,?,?,?,?)", mission, now(), event, by, reason)


def create_mission(project: str, level: str, agent: str, requester: str, task: str, verifier: str | None = None, parent: str | None = None) -> str:
    mid = uid()
    if requester == "Toi":
        requester = person.get() or requester
    run("insert into missions(id,project_id,parent_id,level,agent_name,executor,verifier,requester,task,status,created_at) values(?,?,?,?,?,?,?,?,?,?,?)",
        mid, project, parent, level, agent, agent, verifier, requester, task, "doing", now())
    mission_event(mid, "created", requester)
    return mid


def set_mission(mission: str, **patch: Any) -> None:
    # Les noms de colonnes sont fixés par le code, jamais par l'utilisateur.
    run(f"update missions set {','.join(k + '=?' for k in patch)} where id=?", *patch.values(), mission)
    if patch.get("status") in ("done", "waiting"):
        row = one("select project_id, agent_name from missions where id=?", mission)
        if row:
            from . import knowledge  # le Space Knowledge se met à jour quand un Space a fini un travail

            knowledge.auto(row["project_id"], row["agent_name"] or "")


def add_cost(mission: str, r: dict, agent: str | None = None, attempt: int = 0, step: str = "", since: float | None = None) -> None:
    """Ajoute le coût d'un appel de modèle à sa mission. `attempt` : numéro de la tentative (0 = hors tentative), `since` : début de l'appel (time.time())."""
    run("update missions set cost_usd=cost_usd+?, tokens=tokens+? where id=?", r.get("cost", 0), r.get("tokens", 0), mission)
    if agent:
        ms = int((time.time() - since) * 1000) if since else 0
        run("insert into mission_usage(mission_id,agent,model,tokens_in,tokens_out,tools,cost_usd,ts,attempt,step,ms) values(?,?,?,?,?,?,?,?,?,?,?)",
            mission, agent, r.get("model"), r.get("input", 0), r.get("output", 0), json.dumps(r.get("tools", {})), r.get("cost", 0), now(), attempt, step, ms)


def say(key: str, role: str, text: str, kind: str = "message") -> None:
    run("insert into chat(project_id,ts,role,kind,text) values(?,?,?,?,?)", key, now(), role, kind, text)


def level_choice(level: str) -> dict | None:
    r = one("select choice from levels where level=?", level)
    return json.loads(r["choice"]) if r else None


def level_choices() -> dict:
    return {r["level"]: json.loads(r["choice"]) for r in all_("select * from levels")}
