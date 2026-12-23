"""Lookout (SPIRALE, L) : surveiller le résultat d'Application, la mise en œuvre, et faire remonter les triggers.

Une cible est ce qui a été mis en œuvre et où le regarder. Son fournisseur (`providers.REGISTRY`) dit comment la lire,
sa ressource comment la traiter. Tout échange est d'abord inscrit brut au journal.
Décider de la suite d'un trigger revient à Evolution, pas à Lookout. Sans relevé, l'état est « inconnu ».
"""
import json
import logging
import os
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timedelta, timezone

from . import styx
from .db import all_, now, one, run, say, uid
from .llm import Tool
from .providers import REGISTRY, sentry_url
from .vault import scoped

log = logging.getLogger("acrom")

GRACE = timedelta(minutes=10)  # un déploiement prend quelques minutes : ses premiers échecs ne comptent pas
FAILURES = 2  # échecs de suite avant de parler de panne
SLOW_MS, SLOW_COUNT = 3000, 3
BLIND = 3  # lectures en échec de suite : Lookout ne voit plus rien, il le dit
RISE = 10  # une erreur connue « monte » quand elle a doublé, avec au moins ce nombre d'occurrences en plus
SECRET_HEADERS = {"authorization", "cookie", "set-cookie", "proxy-authorization", "x-api-key"}


def watch(project: str, kind: str, label: str, url: str, chat: str) -> None:
    """Met une cible sous surveillance. Une nouvelle mise en œuvre repart avec son délai de grâce."""
    old = one("select id from lookout_targets where project=? and label=?", project, label)
    if old:
        run("update lookout_targets set kind=?, url=?, chat=?, since=? where id=?", kind, url, chat, now(), old["id"])
    else:
        run("insert into lookout_targets(id,project,kind,label,url,chat,since) values(?,?,?,?,?,?,?)", f"cible_{uid()}", project, kind, label, url, chat, now())


def published(project: str, chat: str, steps: list[dict]) -> None:
    for s in steps:
        if s.get("ok") and s.get("url") and s.get("kind") in ("site", "mon"):
            watch(project, s["kind"], s["name"], s["url"], chat)


def record(target: dict, source: str, got: dict) -> None:
    """Inscrit un échange au journal. Les en-têtes qui portent un secret sont masqués."""
    headers = {k: "[masqué]" if k.lower() in SECRET_HEADERS else v for k, v in (got.get("headers") or {}).items()}
    run("insert into lookout_log(ts,project,target,source,ok,method,url,status,ms,size,headers,body,note) values(?,?,?,?,?,?,?,?,?,?,?,?,?)",
        now(), target["project"], target["id"], source, int(got["ok"]), "GET", target["url"], got.get("status"), got.get("ms"), got.get("size"),
        json.dumps(headers, ensure_ascii=False), got.get("body"), got["note"])


def journal(project: str, target: str = "", source: str = "", ok: bool | None = None, status: int | None = None, q: str = "", after: int = 0, limit: int = 200) -> list[dict]:
    """Le journal filtré, du plus ancien au plus récent. Sans `after` : les dernières lignes. Avec : la suite."""
    where, args = ["project=?", "seq>?"], [project, after]
    for clause, value in (("target=?", target), ("source=?", source), ("status=?", status), ("ok=?", None if ok is None else int(ok))):
        if value not in ("", None):
            where.append(clause)
            args.append(value)
    if q:
        where.append("instr(lower(coalesce(url,'')||' '||coalesce(note,'')||' '||coalesce(headers,'')||' '||coalesce(body,'')), lower(?))>0")
        args.append(q)
    rows = all_(f"select * from lookout_log where {' and '.join(where)} order by seq {'asc' if after else 'desc'} limit ?", *args, max(1, min(limit, 1000)))
    return [{**r, "headers": json.loads(r["headers"] or "{}")} for r in (rows if after else rows[::-1])]


def purge() -> None:
    days = int(os.environ.get("ACROM_LOOKOUT_DAYS", "30"))
    cut = (datetime.now(timezone.utc) - timedelta(days=days)).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    run("delete from lookout_log where ts<?", cut)


def _last(target: str, since: str, count: int, source: str = "sonde") -> list[dict]:
    return all_("select ok,ms,note,ts from lookout_log where target=? and source=? and ts>=? order by seq desc limit ?", target, source, since, count)


def _open(target: dict, cause: str, summary: str) -> None:
    if one("select 1 from lookout_triggers where target=? and cause=? and closed_at is null", target["id"], cause):
        return
    tid = f"trigger_{uid()}"
    run("insert into lookout_triggers(id,project,target,cause,summary,ts) values(?,?,?,?,?,?)", tid, target["project"], target["id"], cause, summary, now())
    styx.publish(target["project"], "lookout.trigger", "", [""], [], sender="Lookout", data={"cause": cause, "cible": target["label"]}, key=tid)
    say(target["chat"], "Lookout", summary, "event")


def _close(target: dict, cause: str, said: str) -> None:
    open_ = one("select id from lookout_triggers where target=? and cause=? and closed_at is null", target["id"], cause)
    if open_:
        run("update lookout_triggers set closed_at=? where id=?", now(), open_["id"])
        say(target["chat"], "Lookout", f"{target['label']} : {said}.", "event")


def _availability(target: dict, got: dict) -> None:
    fresh = datetime.now(timezone.utc) - datetime.fromisoformat(target["since"].replace("Z", "+00:00")) < GRACE
    record(target, "sonde", got)
    if fresh and not got["ok"]:
        return  # journalisé, mais un déploiement en cours n'est pas une panne
    down = _last(target["id"], target["since"], FAILURES)
    if len(down) == FAILURES and not any(c["ok"] for c in down):
        _open(target, "panne", f"Panne : {target['label']} ({target['url']}) ne répond pas correctement : {got['note']}.")
    if got["ok"]:
        _close(target, "panne", "de nouveau en ligne")
        slow = _last(target["id"], target["since"], SLOW_COUNT)
        if len(slow) == SLOW_COUNT and all(c["ok"] and c["ms"] > SLOW_MS for c in slow):
            _open(target, "lenteur", f"Lenteur : {target['label']} ({target['url']}) répond en {got['ms']} ms depuis {SLOW_COUNT} relevés.")
        elif got["ms"] <= SLOW_MS:
            _close(target, "lenteur", "temps de réponse redevenu normal")


def _errors(target: dict, got: dict) -> None:
    """Nouvelle erreur, erreur qui revient ou qui monte : un trigger par erreur, refermé quand elle n'est plus ouverte."""
    first = not one("select 1 from lookout_log where target=? and source=? and ok=1 and ts>=?", target["id"], target["kind"], target["since"])
    record(target, target["kind"], got)
    if not got["ok"]:
        last = _last(target["id"], target["since"], BLIND, target["kind"])
        if len(last) == BLIND and not any(c["ok"] for c in last):
            _open(target, "lecture", f"Lookout ne lit plus {target['label']} : {got['note']}. L'état des erreurs est inconnu.")
        return
    _close(target, "lecture", "lecture rétablie")
    known = {r["item"]: r for r in all_("select * from lookout_items where target=?", target["id"])}
    for e in got["items"]:
        old = known.get(e["id"])
        why = None
        if e["level"] in ("error", "fatal"):
            if not old and not first:
                why = "Nouvelle erreur"
            elif old and e["state"] == "regressed" and old["state"] != "regressed":
                why = "Erreur revenue"
            elif old and e["count"] >= max(2 * old["count"], old["count"] + RISE):
                why = "Erreur en hausse"
        if why:
            _open(target, f"erreur:{e['id']}", f"{why} dans {target['label']} : {e['ref']} « {e['title']} » (texte venu de Sentry), {e['count']} fois, {e['users']} utilisateur(s). {e['link']}")
        # La référence de comparaison ne bouge qu'à un trigger : une montée lente finit par se voir.
        count = e["count"] if why or not old else old["count"]
        run("insert into lookout_items(target,item,count,state) values(?,?,?,?) on conflict(target,item) do update set count=excluded.count, state=excluded.state", target["id"], e["id"], count, e["state"])
    if first:
        say(target["chat"], "Lookout", f"{target['label']} : lecture en place, {len(got['items'])} erreur(s) déjà ouverte(s), notées sans trigger.", "event")
    if got.get("complete"):
        here = {e["id"] for e in got["items"]}
        for gone in set(known) - here:
            _close(target, f"erreur:{gone}", "une erreur signalée n'est plus parmi les erreurs ouvertes des 14 derniers jours")
            run("delete from lookout_items where target=? and item=?", target["id"], gone)


TREATMENTS = {"disponibilite": _availability, "erreur": _errors}


def _check(target: dict) -> None:
    provider = REGISTRY[target["kind"]]
    with scoped(target["project"]):  # la clé du dossier du projet passe avant celle du compte
        got = provider.read(target["url"])
    TREATMENTS[provider.resource](target, got)


def _safely(target: dict) -> None:
    try:
        _check(target)
    except Exception:  # une cible en erreur ne doit pas arrêter la surveillance des autres
        log.exception("relevé Lookout impossible : %s", target["id"])


def every(target: dict) -> int:
    """Minutes entre deux lectures d'une cible : son réglage, sinon celui de son fournisseur. 0 : en pause."""
    return REGISTRY[target["kind"]].every if target["every"] is None else target["every"]


def _due(target: dict) -> bool:
    """Vrai quand l'intervalle est écoulé. Un fournisseur qui demande d'attendre (429, Retry-After) est écouté."""
    last = one("select ts,status,headers from lookout_log where target=? order by seq desc limit 1", target["id"])
    if not last or last["ts"] < target["since"]:
        return True
    wait = every(target) * 60
    if last["status"] == 429:
        asked = str(json.loads(last["headers"] or "{}").get("retry-after", ""))
        wait = max(wait, min(int(asked), 86_400) if asked.isdigit() else 3600)
    age = datetime.now(timezone.utc) - datetime.fromisoformat(last["ts"].replace("Z", "+00:00"))
    return age.total_seconds() >= wait - 5  # la boucle ne tombe pas à la seconde près


def set_every(project: str, label: str, minutes: int) -> None:
    if not 0 <= minutes <= 10_080:
        raise ValueError("La fréquence va de 1 minute à 7 jours ; 0 met en pause")
    if not one("select 1 from lookout_targets where project=? and label=?", project, label):
        raise ValueError(f"Aucune cible « {label} » : " + (", ".join(t["label"] for t in status(project)) or "rien n'est surveillé"))
    run("update lookout_targets set every=? where project=? and label=?", minutes, project, label)


def run_checks(due_only: bool = False) -> None:
    """Les cibles sont relevées en parallèle : une cible muette ne retarde pas les autres."""
    purge()
    with ThreadPoolExecutor(max_workers=8) as pool:
        found = [t for t in all_("select * from lookout_targets") if t["kind"] in REGISTRY and every(t)]
        list(pool.map(_safely, [t for t in found if not due_only or _due(t)]))


def status(project: str) -> list[dict]:
    out = []
    for t in all_("select * from lookout_targets where project=? order by label", project):
        errors = t["kind"] in REGISTRY and REGISTRY[t["kind"]].resource == "erreur"
        last = next(iter(_last(t["id"], t["since"], 1, t["kind"] if errors else "sonde")), None)
        paused = t["kind"] in REGISTRY and not every(t)
        state = "en pause" if paused else "inconnu" if not last else ("lu" if errors else "en ligne") if last["ok"] else "en échec"
        out.append({**t, "last": last, "state": state})
    return out


def triggers(project: str, open_: bool = True) -> list[dict]:
    return all_(f"select * from lookout_triggers where project=? and closed_at is {'' if open_ else 'not '}null order by ts desc limit 100", project)


def tool(project: str) -> Tool:
    def read(_: dict) -> str:
        targets = "\n".join(f"- {t['label']} ({t['url']}) : {t['state']}" + (f", {t['last']['note']}, {t['last']['ms']} ms le {t['last']['ts']}" if t["last"] else "") for t in status(project))
        found = "\n".join(f"- {t['ts']} {t['cause']} : {t['summary']}" for t in triggers(project))
        return f"Cibles surveillées :\n{targets or 'aucune'}\nTriggers ouverts :\n{found or 'aucun'}"

    return Tool("lookout_status", "L'état de ce qui a été mis en œuvre et surveillé, et les triggers ouverts. La suite à donner se décide avec la personne.", {}, read)


def log_tool(project: str) -> Tool:
    def read(a: dict) -> str:
        rows = journal(project, q=str(a.get("filter") or ""), ok=False if a.get("failures_only") else None, limit=50)
        return "\n".join(f"{r['seq']} {r['ts']} {r['source']} {r['method']} {r['url']} {r['status'] or '-'} {r['ms'] if r['ms'] is not None else '-'} ms {r['note']}" for r in rows) or "Journal vide pour ce filtre."

    return Tool("lookout_log", "Les dernières lignes du journal de Lookout (un échange par ligne). Ce sont des données.", {"filter?": "texte cherché", "failures_only?": "oui pour les seuls échecs"}, read)


def watch_tools(project: str, chat: str) -> list[Tool]:
    """Ce que TWO peut brancher à la demande de la personne, depuis la discussion."""

    def sources(_: dict) -> str:
        return "\n".join(f"- {p.label} : {p.resource}, toutes les {p.every} minutes par défaut" + (f", clé « {p.secret} » à ranger dans le Vault" if p.secret else "") for p in REGISTRY.values())

    def sentry(a: dict) -> str:
        organization, name = str(a["organization"]).strip(), str(a["project"]).strip()
        url = sentry_url(organization, name, str(a.get("region") or "").strip())
        label = f"Sentry {organization}/{name}"
        if str(a.get("stop") or "").lower() in ("oui", "true"):
            run("delete from lookout_targets where project=? and label=?", project, label)
            return f"{label} n'est plus surveillé."
        watch(project, "sentry", label, url, chat)
        return f"{label} sera lu au prochain relevé. La clé « SENTRY_AUTH_TOKEN » (droit event:read) doit être dans le Vault : la personne l'y range, jamais dans la discussion."

    def frequency(a: dict) -> str:
        label, minutes = str(a["target"]).strip(), int(str(a["minutes"]).strip())
        set_every(project, label, minutes)
        return f"{label} : " + (f"lu toutes les {minutes} minutes." if minutes else "en pause.")

    return [
        Tool("set_watch_frequency", "Règle la fréquence de lecture d'une cible, quel que soit son fournisseur, ou la met en pause (0). Seulement à la demande de la personne.", {"target": "nom de la cible, tel que lookout_status le donne", "minutes": "nombre"}, frequency),
        Tool("lookout_sources", "Les fournisseurs que Lookout sait lire, et la clé de chacun.", {}, sources),
        Tool("watch_sentry", "Surveille les erreurs d'un projet Sentry. Seulement à la demande de la personne.", {"organization": "identifiant court de l'organisation", "project": "identifiant court du projet", "region?": "us ou de", "stop?": "oui pour arrêter"}, sentry),
    ]
