"""La Mémoire qui s'améliore : le cycle expérimenter, évaluer, corriger, valider, capitaliser, réutiliser.

Chaque harnais (un Space, ou le projet) a ses apprentissages : de courtes règles tirées de ce qui s'est passé chez lui.
  Expérimenter  `observe` relève, sans modèle, ce qui se répète : un même motif de refus, une correction de la personne.
  Évaluer       chaque fois qu'un apprentissage est remis à une mission, on note si elle a réussi du premier coup.
  Corriger      `revise` change la règle : nouvelle version, et il faut la valider de nouveau.
  Valider       un relecteur distinct de celui qui l'a produit, puis la personne. Avant, rien n'est appliqué.
  Capitaliser   `consolidate` fusionne les doublons et retire ce qui se révèle faux ou ne sert plus.
  Réutiliser    les apprentissages validés pertinents sont remis aux agents du harnais, trois au plus.
Chaque version est gardée. Un apprentissage ne sort jamais du projet.
"""
import difflib
import hashlib
import re
import threading
from datetime import datetime, timedelta, timezone

from . import artefacts as A
from .db import all_, now, one, run, uid

MIN_REPEAT = 2  # un refus isolé n'apprend rien ; le même refus deux fois, si
MAX_RECALL = 3
STALE_DAYS = 30
AGENTS = ("FOURTH", "THREE", "TWO", "ONE", "Hors Acrom")


def _words(text: str) -> set[str]:
    return {w for w in re.findall(r"\w{4,}", text.lower())}


def _hash(text: str) -> str:
    return hashlib.sha1(re.sub(r"\W+", " ", text.lower()).strip()[:80].encode()).hexdigest()[:10]


def _save(entry: str, why: str, by: str) -> None:
    e = one("select * from memory_entries where id=?", entry)
    run("insert into memory_history values(?,?,?,?,?,?,?,?)", entry, e["version"], e["rule"], e["cue"], e["status"], by, now(), why)


def add(project: str, space: str, rule: str, trigger: str, by: str, source: str = "", evidence: str = "") -> str:
    """Un apprentissage naît « en-cours » : il n'est appliqué à personne tant qu'il n'est pas validé."""
    rule = rule.strip()
    if not rule or len(rule) > 500:
        raise ValueError("Un apprentissage est une règle courte (500 caractères au plus)")
    old = one("select id from memory_entries where project=? and source=?", project, source) if source else None
    if old:
        run("update memory_entries set evidence=?, updated_at=? where id=?", evidence, now(), old["id"])
        return old["id"]
    eid = f"mem_{uid()}"
    run("insert into memory_entries(id,project,space,rule,cue,status,version,uses,wins,losses,created_by,source,evidence,created_at,updated_at) values(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
        eid, project, space, rule, trigger.strip()[:300], "en-cours", 1, 0, 0, 0, by, source, evidence, now(), now())
    _save(eid, "créé", by)
    return eid


# ---- expérimenter


_watching = threading.Lock()


def observe(project: str, spaces: list[dict]) -> int:
    """Relève ce qui se répète. Idempotent : le même signal ne crée pas deux apprentissages, même si des missions tournent en parallèle."""
    with _watching:
        return _observe(project, spaces)


def _observe(project: str, spaces: list[dict]) -> int:
    owner = {s.get("agent") or f"THREE-{s['name']}": s["key"] for s in spaces}
    made = 0
    seen: dict[tuple[str, str], dict] = {}
    for r in all_("select e.reason, m.agent_name, m.id from mission_events e join missions m on m.id=e.mission_id where e.event='verification_failed' and m.project_id=? and m.level='three'", project):
        space = owner.get(r["agent_name"])
        if space and r["reason"]:
            got = seen.setdefault((space, _hash(r["reason"])), {"reason": r["reason"], "missions": set()})
            got["missions"].add(r["id"])
    for (space, h), got in seen.items():
        if len(got["missions"]) >= MIN_REPEAT:
            before = one("select 1 from memory_entries where project=? and source=?", project, f"refus:{space}:{h}")
            add(project, space, f"Le contrôle a déjà refusé ce travail, {len(got['missions'])} fois, pour cette raison : « {got['reason'][:200]} ». Vérifie ce point avant de rendre.",
                got["reason"], "Acrom (observation)", f"refus:{space}:{h}", ",".join(sorted(got["missions"])))
            made += 0 if before else 1
    for a in all_("select id,space,path from artefacts where project=? and deleted=0", project):
        versions = all_("select version,author,mission_id from artefact_versions where artefact_id=? order by version", a["id"])
        for prev, cur in zip(versions, versions[1:]):
            human = not cur["author"].startswith(AGENTS) and "restauration" not in cur["author"]
            if not (human and prev["mission_id"] and prev["author"].startswith(AGENTS)):
                continue
            source = f"correction:{a['id']}:{cur['version']}"
            if one("select 1 from memory_entries where project=? and source=?", project, source):
                continue
            change = _changed(A.content_of(a["id"], prev["version"]), A.content_of(a["id"], cur["version"]))
            if change:
                add(project, a["space"], f"La personne a corrigé « {a['path']} » après le travail de {prev['author']} : {change}. Fais ce choix d'emblée.", f"{a['path']} {a['space']}", "Acrom (observation)", source, prev["mission_id"])
                made += 1
    return made


def _changed(before: bytes, after: bytes) -> str:
    try:
        a, b = before.decode("utf-8").splitlines(), after.decode("utf-8").splitlines()
    except UnicodeDecodeError:
        return ""
    gone = [x[1:].strip() for x in difflib.ndiff(a, b) if x.startswith("- ") or x.startswith("-\t")]
    came = [x[1:].strip() for x in difflib.ndiff(a, b) if x.startswith("+ ") or x.startswith("+\t")]
    gone, came = [x for x in gone if x][:2], [x for x in came if x][:2]
    if not gone and not came:
        return ""
    return f"« {' / '.join(gone)[:140]} » est devenu « {' / '.join(came)[:140]} »"


# ---- évaluer


def recall(project: str, space: str, query: str, mission: str | None = None) -> list[dict]:
    """Les apprentissages validés qui valent pour ce harnais et cette demande, remis à l'agent."""
    words = _words(query)
    hits = []
    for e in all_("select * from memory_entries where project=? and status='stable' and space in (?, '')", project, space):
        shared = len(words & _words(e["cue"] + " " + e["rule"]))
        if shared:
            hits.append((shared, e["wins"] - e["losses"], e))
    hits.sort(key=lambda h: (-h[0], -h[1]))
    out = [h[2] for h in hits[:MAX_RECALL]]
    if mission:
        for e in out:
            if not one("select 1 from memory_uses where mission=? and entry=?", mission, e["id"]):  # THREE puis FOURTH : une seule fois par mission
                run("insert into memory_uses(mission,entry,outcome,ts) values(?,?,?,?)", mission, e["id"], None, now())
                run("update memory_entries set uses=uses+1 where id=?", e["id"])
    return out


def settle(mission: str) -> None:
    """La mission est finie : réussie du premier coup, ou refusée, pour chaque apprentissage qu'elle a reçu."""
    uses = all_("select entry from memory_uses where mission=? and outcome is null", mission)
    if not uses:
        return
    failed = bool(one("select 1 from mission_events where mission_id=? and event='verification_failed'", mission))
    for u in uses:
        run("update memory_uses set outcome=? where mission=? and entry=?", "loss" if failed else "win", mission, u["entry"])
        run(f"update memory_entries set {'losses' if failed else 'wins'}={'losses' if failed else 'wins'}+1 where id=?", u["entry"])


# ---- corriger


def revise(entry: str, rule: str, by: str, why: str = "") -> None:
    e = one("select * from memory_entries where id=?", entry)
    if not e or e["status"] == "retired":
        raise ValueError("Apprentissage inconnu ou retiré")
    if not rule.strip() or len(rule) > 500:
        raise ValueError("Une règle courte (500 caractères au plus)")
    run("update memory_entries set rule=?, version=version+1, status='en-cours', reviewed_by=null, approved_by=null, updated_at=? where id=?", rule.strip(), now(), entry)
    _save(entry, why or "révisé : à valider de nouveau", by)


# ---- valider


def review(entry: str, by: str, ok: bool, reason: str = "") -> None:
    """Le relecteur n'est jamais celui qui l'a produit. S'il refuse, l'apprentissage est retiré, avec sa raison."""
    e = one("select * from memory_entries where id=?", entry)
    if not e or e["status"] != "en-cours":
        raise ValueError("Cet apprentissage n'attend pas de relecture")
    if by == e["created_by"]:
        raise ValueError("Tu ne peux pas relire ce que tu as produit : un autre agent doit le faire")
    if ok:
        run("update memory_entries set reviewed_by=?, updated_at=? where id=?", by, now(), entry)
        _save(entry, "relu, en attente de la personne", by)
    else:
        run("update memory_entries set status='retired', updated_at=? where id=?", now(), entry)
        _save(entry, f"refusé à la relecture : {reason[:200]}", by)


def approve(entry: str, by: str) -> None:
    """Geste de la personne. Sans relecture d'abord, rien n'est validé."""
    e = one("select * from memory_entries where id=?", entry)
    if not e or e["status"] != "en-cours":
        raise ValueError("Cet apprentissage n'attend pas de validation")
    if not e["reviewed_by"]:
        raise ValueError("Pas encore relu par un autre agent : la validation vient après la relecture")
    run("update memory_entries set status='stable', approved_by=?, version=version, updated_at=? where id=?", by, now(), entry)
    _save(entry, "validé", by)


def retire(entry: str, by: str, why: str) -> None:
    run("update memory_entries set status='retired', updated_at=? where id=?", now(), entry)
    _save(entry, why, by)


# ---- capitaliser


def consolidate(project: str) -> list[str]:
    """Fusionne les doublons, retire ce qui se révèle faux ou ne sert plus : la mémoire ne s'encombre pas d'erreurs."""
    done = []
    live = all_("select * from memory_entries where project=? and status<>'retired' order by created_at", project)
    first: dict[tuple, dict] = {}
    for e in live:
        key = (e["space"], _hash(e["rule"]))
        if key in first:
            keep = first[key]
            run("update memory_entries set uses=uses+?, wins=wins+?, losses=losses+? where id=?", e["uses"], e["wins"], e["losses"], keep["id"])
            retire(e["id"], "Acrom (consolidation)", f"doublon de {keep['id']}")
            done.append(f"{e['id']} fusionné dans {keep['id']}")
        else:
            first[key] = e
    cutoff = (datetime.now(timezone.utc) - timedelta(days=STALE_DAYS)).isoformat()
    for e in first.values():
        if e["status"] == "stable" and e["uses"] >= 5 and e["losses"] > 2 * e["wins"]:
            retire(e["id"], "Acrom (consolidation)", f"appliqué {e['uses']} fois, refusé {e['losses']} fois : il n'aide pas")
            done.append(f"{e['id']} retiré : n'aide pas")
        elif e["status"] == "en-cours" and e["uses"] == 0 and e["updated_at"] < cutoff:
            retire(e["id"], "Acrom (consolidation)", f"sans suite depuis {STALE_DAYS} jours")
            done.append(f"{e['id']} retiré : sans suite")
    return done


def listing(project: str, status: str | None = None) -> list[dict]:
    rows = all_("select * from memory_entries where project=? and status<>'retired' order by space, created_at", project)
    return [r for r in rows if not status or r["status"] == status]


def history(entry: str) -> list[dict]:
    return all_("select version,rule,status,by_who,ts,why from memory_history where entry=? order by ts", entry)


# ---- les outils des agents


def tools(project: str, spaces: list[dict], who: str, space: str = ""):
    """THREE propose et relit dans son Space ; TWO relit dans le projet. FOURTH n'écrit pas dans la mémoire : il remonte à THREE."""
    from .llm import Tool
    from .tools import read_locked

    def mine(e: dict) -> bool:
        s = next((x for x in spaces if x["key"] == e["space"]), None)
        return e["space"] == space if space else (e["space"] == "" or bool(s and not read_locked(s)))

    def inbox(_: dict) -> str:
        rows = [e for e in listing(project, "en-cours") if mine(e)]
        return "\n".join(f"- {e['id']} ({e['space'] or 'projet'}, par {e['created_by']}, {'relu par ' + e['reviewed_by'] if e['reviewed_by'] else 'pas relu'}) : {e['rule']}" for e in rows) or "Aucun apprentissage en attente."

    def propose(a: dict) -> str:
        return f"Proposé : {add(project, space, str(a['rule']), str(a.get('when') or a['rule']), who)}. Un autre agent le relira, puis la personne le validera."

    def check(a: dict) -> str:
        e = one("select * from memory_entries where id=? and project=?", str(a["id"]), project)
        if not e or not mine(e):
            raise ValueError("Apprentissage inconnu, ou hors de ton harnais")
        ok = str(a["ok"]).lower() in ("oui", "true", "vrai", "yes")
        review(e["id"], who, ok, str(a.get("reason", "")))
        return "Relu : il attend la validation de la personne." if ok else "Refusé et retiré."

    out = [Tool("memory_inbox", "Les apprentissages de ton harnais en attente de relecture ou de validation.", {}, inbox),
           Tool("review_memory", "Relis un apprentissage proposé par un autre : est-il vrai, utile, bien borné ? Tu ne relis jamais le tien.", {"id": "texte", "ok": "oui ou non", "reason?": "texte"}, check)]
    if space:
        out.append(Tool("propose_learning", "Propose une règle courte tirée de ce qui s'est passé dans ton Space (une erreur qui se répète, une correction de la personne). Elle ne s'appliquera qu'après relecture et validation.", {"rule": "texte", "when?": "à quelles demandes elle s'applique"}, propose))
    return out
