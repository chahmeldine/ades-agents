"""L'Historique : pour chaque tâche, ce qu'elle a coûté et combien de temps elle a pris, de sa création à sa validation.

Une tâche peut être reprise : chaque tentative a son heure de début, sa fin, ses tokens et son verdict. Le total d'une tâche
additionne toutes ses tentatives et toutes ses sous-missions (ONE → TWO → THREE → FOURTH). Les heures sont en UTC, à la milliseconde.
"""
import json
from datetime import datetime
from typing import Any

from . import agents
from .db import all_, now


def _t(ts: str | None) -> float | None:
    return datetime.fromisoformat(ts.replace("Z", "+00:00")).timestamp() if ts else None


def _gap(a: str | None, b: str | None) -> float | None:
    x, y = _t(a), _t(b)
    return round(y - x, 3) if x is not None and y is not None else None


def _attempts(usage: list[dict], events: list[dict]) -> list[dict]:
    """Une ligne par tentative : FOURTH produit, THREE vérifie. Le verdict de la n-ième vérification est celui de la n-ième tentative."""
    verdicts = [e for e in events if e["event"] in ("verification_failed", "verification_passed", "verification_inconclusive")]
    out = []
    for n in sorted({u["attempt"] for u in usage if u["attempt"] > 0}):
        rows = [u for u in usage if u["attempt"] == n]
        start = min((_t(u["ts"]) or 0) - u["ms"] / 1000 for u in rows) if all(u["ts"] for u in rows) else None
        end = max(u["ts"] for u in rows if u["ts"]) if any(u["ts"] for u in rows) else None
        v = verdicts[n - 1] if n <= len(verdicts) else None
        out.append({
            "n": n,
            "started_at": None if start is None else _iso(start),
            "ended_at": end,
            "seconds": round(max(0.0, (_t(end) or 0) - start), 3) if start is not None and end else None,
            "tokens_in": sum(u["tokens_in"] for u in rows), "tokens_out": sum(u["tokens_out"] for u in rows),
            "tokens": sum(u["tokens_in"] + u["tokens_out"] for u in rows), "cost_usd": round(sum(u["cost_usd"] for u in rows), 6),
            "result": "pending" if v is None else {"verification_passed": "passed", "verification_failed": "refused"}.get(v["event"], "inconclusive"),
            "reason": v.get("reason") if v and v["event"] != "verification_passed" else None,
        })
    return out


def _iso(epoch: float) -> str:
    from datetime import timezone
    return datetime.fromtimestamp(epoch, timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


def missions(limit: int = 300) -> list[dict[str, Any]]:
    rows = all_("select id,project_id,parent_id,level,agent_name,executor,verifier,requester,task,status,created_at,ended_at,cost_usd,hours,rework_count from missions order by created_at desc")
    usage: dict[str, list[dict]] = {}
    for u in all_("select mission_id,agent,model,tokens_in,tokens_out,tools,cost_usd,ts,attempt,step,ms from mission_usage order by id"):
        usage.setdefault(u["mission_id"], []).append({**u, "tools": json.loads(u["tools"] or "{}"), "attempt": u["attempt"] or 0, "ms": u["ms"] or 0})
    events: dict[str, list[dict]] = {}
    for e in all_("select mission_id,ts,event,by_agent,reason from mission_events order by id"):
        events.setdefault(e["mission_id"], []).append(e)
    kids: dict[str, list[str]] = {}
    for m in rows:
        if m["parent_id"]:
            kids.setdefault(m["parent_id"], []).append(m["id"])
    by_id = {m["id"]: m for m in rows}
    at = now()

    def total(mid: str, seen: set[str]) -> dict:
        seen.add(mid)
        u = usage.get(mid, [])
        t = {"tokens_in": sum(x["tokens_in"] for x in u), "tokens_out": sum(x["tokens_out"] for x in u), "cost_usd": sum(x["cost_usd"] for x in u),
             "missions": 1, "attempts": len({x["attempt"] for x in u if x["attempt"] > 0})}
        for k in kids.get(mid, []):
            if k not in seen and k in by_id:
                c = total(k, seen)
                for key in t:
                    t[key] += c[key]
        return t

    out = []
    for m in rows[:limit]:
        ev, u = events.get(m["id"], []), usage.get(m["id"], [])
        files = []
        for e in ev:
            if e["event"] in ("wrote", "read"):
                try:
                    files.append(json.loads(e["reason"]))
                except (ValueError, TypeError):
                    files.append({"path": e["reason"]})
        tr = total(m["id"], set())
        done = next((e["ts"] for e in reversed(ev) if e["event"] == "done"), None)
        passed = next((e["ts"] for e in reversed(ev) if e["event"] == "verification_passed"), None)
        end = m["ended_at"]
        out.append({
            **{k: m[k] for k in ("id", "project_id", "parent_id", "level", "agent_name", "executor", "verifier", "requester", "status", "created_at", "ended_at", "cost_usd", "hours")},
            "task": agents.demand(m["task"] or ""), "usage": u, "files": files,
            "attempts": _attempts(u, ev),
            "timeline": [{"ts": e["ts"], "event": e["event"], "by": e["by_agent"], "reason": (e["reason"] or "")[:300] if e["event"] not in ("wrote", "read") else None,
                          "since_start_s": _gap(m["created_at"], e["ts"])} for e in ev],
            "seconds": _gap(m["created_at"], end or at),  # tant qu'elle n'est pas finie : le temps écoulé jusqu'à maintenant
            "verified_at": passed, "validated_at": done,
            "answers": sum(1 for e in ev if e["event"] == "answered"),  # la personne a répondu à une question : elle relance la tâche
            "total": {**tr, "cost_usd": round(tr["cost_usd"], 6), "tokens": tr["tokens_in"] + tr["tokens_out"]},
        })
    return out
