"""Le contrat de mission (ADÈS, Prescription) : des critères nommés, et qui les vérifie.

  SIX   un contrôle du catalogue, sans modèle : existe, contient, ne contient pas, JSON lisible, taille.
  FIVE  un jugement, pour ce qui ne se mesure pas. Sans preuve citée, ce n'est pas un PASS.
  lookout  observable seulement après mise en service : en attente, jamais un PASS.

Le contrat est fixé quand THREE confie le travail : FOURTH ne peut ni le lire comme fichier ni le modifier.
"""
import hashlib
import json
from pathlib import Path

from . import artefacts as A
from . import files as F

CHECKS = {"exists": False, "json": False, "contains": True, "absent": True, "max_bytes": True}  # nom → a besoin d'une valeur
PHASES = ("release", "lookout")
# Les invariants ont deux contrôles de plus : ils comparent l'après à ce qui a été relevé avant.
KEPT = {"unchanged": False, "fact": False}
MAX_CRITERIA = 20


def _check(cid: str, check: object, kinds: dict) -> dict:
    kind = check.get("type") if isinstance(check, dict) else None
    if kind not in kinds or not check.get("path"):
        raise ValueError(f"« {cid} » : check est {{type, path, value?}}, type parmi {', '.join(kinds)}")
    if kinds[kind] and check.get("value") in (None, ""):
        raise ValueError(f"« {cid} » : « {kind} » demande une valeur")
    if kind == "max_bytes" and not str(check["value"]).isdigit():
        raise ValueError(f"« {cid} » : « max_bytes » demande un nombre d'octets")
    if kind == "fact" and not check.get("name"):
        raise ValueError(f"« {cid} » : « fact » demande le nom du fact")
    return check


def parse(raw: object, kind: str = "criterion") -> list[dict]:
    """Les critères vérifiés et normalisés ; refuse tout d'un bloc."""
    if raw in (None, "", []):
        return []
    if not isinstance(raw, list) or len(raw) > MAX_CRITERIA:
        raise ValueError(f"Une liste de {MAX_CRITERIA} critères au plus est attendue")
    out: list[dict] = []
    for c in raw:
        if not isinstance(c, dict) or not str(c.get("id", "")).strip() or not str(c.get("requirement", "")).strip():
            raise ValueError("Chaque critère est {id, requirement, check?, phase?}")
        cid, phase, check = str(c["id"]).strip(), c.get("phase") or "release", c.get("check")
        if any(x["id"] == cid for x in out):
            raise ValueError(f"Deux critères portent l'id « {cid} »")
        if phase not in PHASES or (phase == "lookout" and kind != "criterion"):
            raise ValueError(f"« {cid} » : phase « release » ou « lookout » (critères seulement)")
        if check is not None:
            check = _check(cid, check, {**CHECKS, **KEPT} if kind == "invariant" else CHECKS)
        elif kind in ("state_a", "state_b"):
            raise ValueError(f"« {cid} » : un état se constate, il lui faut un check")
        out.append({"id": cid, "kind": kind, "requirement": str(c["requirement"])[:400], "phase": phase, "check": check})
    return out


def prescribe(args: dict) -> dict:
    """La Prescription d'une mission : état A (constaté), état B (visé), invariants, critères."""
    states = {}
    for name in ("state_a", "state_b"):
        raw = args.get(name) or {}
        if not isinstance(raw, dict):
            raise ValueError(f"« {name} » est {{description?, checks?}}")
        states[name] = {"description": str(raw.get("description") or "")[:600], "checks": parse(raw.get("checks"), name)}
    out = {**states, "invariants": parse(args.get("invariants"), "invariant"), "criteria": parse(args.get("criteria"))}
    ids = [c["id"] for c in everything(out)]
    if len(ids) != len(set(ids)):
        raise ValueError("Chaque identifiant du contrat est unique")
    return out


def everything(p: dict) -> list[dict]:
    return [*p["state_a"]["checks"], *p["state_b"]["checks"], *p["invariants"], *p["criteria"]]


def baseline(project: str, space: str, folder: Path, p: dict) -> dict:
    """Avant toute production : l'état A est-il vrai, les invariants tiennent-ils ? Sinon le contrat est à refaire."""
    before, wrong = {}, []
    for c in [*p["state_a"]["checks"], *[i for i in p["invariants"] if i["check"]]]:
        check = c["check"]
        if check["type"] in KEPT:
            value = _now(project, space, folder, check)
            if value is None:
                wrong.append(f"{c['id']} : rien à conserver dans {check['path']}")
            before[c["id"]] = value
        else:
            verdict, evidence = measure(folder, check)
            if verdict != "PASS":
                wrong.append(f"{c['id']} : {evidence}")
    if wrong:
        raise ValueError(f"Le point de départ (état A, invariants) n'est pas celui du contrat : {'; '.join(wrong)[:400]}. Relis les fichiers et corrige, ou demande à la personne.")
    return before


def _now(project: str, space: str, folder: Path, check: dict) -> str | None:
    """Ce qu'un invariant « unchanged » ou « fact » compare : l'empreinte du fichier, ou la valeur du fact."""
    try:
        full = F.inside(folder, str(check["path"]))
        if check["type"] == "unchanged":
            return hashlib.sha256(full.read_bytes()).hexdigest() if full.is_file() else None
        a = A.find(project, space, full.relative_to(folder.resolve()).as_posix())
        fact = next((f for f in (A.facts(a["id"]) if a else []) if f["name"] == check["name"]), None)
        if not fact:
            return None
        return json.dumps([fact["value"], fact["proposal"]], ensure_ascii=False)  # une valeur proposée compte aussi
    except (ValueError, OSError):
        return None


def verify(project: str, space: str, folder: Path, p: dict, before: dict) -> list[dict]:
    """Ce que SIX mesure après production : état B, invariants, critères à contrôle."""
    out = []
    for c in [*p["state_b"]["checks"], *p["invariants"], *[c for c in p["criteria"] if c["phase"] == "release"]]:
        check = c["check"]
        if not check:
            continue
        if check["type"] in KEPT:
            same = _now(project, space, folder, check) == before.get(c["id"])
            what = f"{check['path']}" + (f"#{check['name']}" if check["type"] == "fact" else "")
            out.append(result(c, "SIX", "PASS" if same else "FAIL", f"{what} : {'inchangé' if same else 'a changé'}"))
        else:
            out.append(result(c, "SIX", *measure(folder, check)))
    return out


def measure(folder: Path, check: dict) -> tuple[str, str]:
    """(verdict, preuve) d'un contrôle SIX. Impossible à mesurer : INCONCLUSIVE, pas FAIL."""
    kind, path = check["type"], str(check["path"])
    try:
        full = F.inside(folder, path)
        if not full.is_file():
            return "FAIL", f"{path} : fichier absent"
        if kind == "exists":
            return "PASS", f"{path} : présent"
        if kind == "max_bytes":
            size = full.stat().st_size
            return ("PASS" if size <= int(check["value"]) else "FAIL"), f"{path} : {size} octets (au plus {check['value']})"
        text = F.extract_text(full)
        if kind == "json":
            try:
                json.loads(text)
            except ValueError as e:
                return "FAIL", f"{path} : JSON illisible ({e})"[:300]
            return "PASS", f"{path} : JSON lisible"
        found = str(check["value"]) in text
        return ("PASS" if found == (kind == "contains") else "FAIL"), f"{path} : « {str(check['value'])[:80]} » {'trouvé' if found else 'non trouvé'}"
    except (ValueError, OSError, UnicodeDecodeError) as e:
        return "INCONCLUSIVE", f"{path} : mesure impossible ({e})"[:300]


def result(criterion: dict, verifier: str, verdict: str, evidence: str) -> dict:
    return {"id": criterion["id"], "kind": criterion["kind"], "requirement": criterion["requirement"], "verifier": verifier, "verdict": verdict, "evidence": evidence[:400]}


def judged(said: object, criteria: list[dict]) -> list[dict]:
    """La réponse de FIVE, critère par critère. Tout ce qui manque, est inconnu ou sans preuve est INCONCLUSIVE."""
    rows = said.get("criteria") if isinstance(said, dict) else None
    by = {str(r.get("id")): r for r in rows if isinstance(r, dict)} if isinstance(rows, list) else {}
    out = []
    for c in criteria:
        r = by.get(c["id"], {})
        verdict, evidence = r.get("verdict"), str(r.get("evidence") or "").strip()
        if verdict not in ("PASS", "FAIL") or not evidence:
            verdict, evidence = "INCONCLUSIVE", evidence or "aucune preuve citée"
        out.append(result(c, "FIVE", verdict, evidence))
    return out


def worst(*verdicts: str) -> str:
    """FAIL l'emporte, puis INCONCLUSIVE. PENDING (lookout) ne bloque pas la mise en service."""
    return "FAIL" if "FAIL" in verdicts else "INCONCLUSIVE" if "INCONCLUSIVE" in verdicts else "PASS"
