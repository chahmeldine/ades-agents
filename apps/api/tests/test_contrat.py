"""Le contrat de mission : SIX mesure sans modèle, FIVE juge le reste, et l'absence de preuve n'est jamais un PASS."""
import json

import pytest

from test_orchestrator import CTX, OK, final, prompts, sandbox, tool  # noqa: F401

from acrom import agents, contract, db, protection as P

WRITE = CTX["spaces"][0]


def delegate(*criteria):
    return tool("delegate_fourth", task="Écris a.md", expected=["a.md"], criteria=list(criteria))


PRODUCE = [tool("write_file", path="a.md", content="bonjour"), final("fait")]
HELLO = {"id": "C1", "requirement": "Dit bonjour", "check": {"type": "contains", "path": "a.md", "value": "bonjour"}}
TONE = {"id": "C2", "requirement": "Le ton est chaleureux"}


def judged(verdict, evidence="ligne 1 : « bonjour »"):
    return final(json.dumps({"criteria": [{"id": "C2", "verdict": verdict, "evidence": evidence}]}))


def mission(prompts, *answers):
    prompts.queue.extend(answers)
    agents.run_space_mission(CTX, P.annotate("p1", [dict(WRITE)])[0], CTX["key"], "Écris a.md", "Toi", [])
    assert not prompts.queue
    m = db.all_("select * from missions where level='three' order by rowid desc")[0]
    return m, db.all_("select * from reviews where mission=? order by id", m["id"])


def by_id(review):
    return {c["id"]: c for c in json.loads(review["criteria"])}


def test_six_et_five_jugent_chacun_leurs_criteres(prompts):
    m, reviews = mission(prompts, delegate(HELLO, TONE), *PRODUCE, OK, judged("PASS"))
    got = by_id(reviews[0])
    assert m["status"] == "done" and reviews[0]["verdict"] == "PASS"
    assert got["C1"]["verifier"] == "SIX" and got["C2"]["verifier"] == "FIVE" and got["C2"]["evidence"]


def test_un_controle_six_en_echec_suffit_a_refuser_sans_appeler_de_juge(prompts):
    bad = {**HELLO, "check": {"type": "contains", "path": "a.md", "value": "au revoir"}}
    _, reviews = mission(prompts, delegate(bad, TONE), *PRODUCE, *PRODUCE, *PRODUCE)
    assert [r["verdict"] for r in reviews] == ["FAIL"] * 3


@pytest.mark.parametrize("answer", [judged("PASS", ""), final("aucune idée"), judged("peut-être")])
def test_un_jugement_sans_preuve_est_inconclusif(prompts, answer):
    m, reviews = mission(prompts, delegate(TONE), *PRODUCE, OK, answer)
    assert m["status"] == "asking" and reviews[0]["verdict"] == "INCONCLUSIVE"


def test_un_critere_observable_apres_mise_en_service_reste_en_attente(prompts):
    later = {"id": "C3", "requirement": "95 % de réussite sur 7 jours", "phase": "lookout"}
    m, reviews = mission(prompts, delegate(HELLO, later), *PRODUCE, OK)
    assert m["status"] == "done" and by_id(reviews[0])["C3"]["verdict"] == "PENDING"


@pytest.mark.parametrize("bad", [
    [{"requirement": "sans identifiant"}],
    [HELLO, HELLO],
    [{"id": "C1", "requirement": "x", "check": {"type": "shell", "path": "a.md"}}],
    [{"id": "C1", "requirement": "x", "check": {"type": "contains", "path": "a.md"}}],
    [{"id": "C1", "requirement": "x", "phase": "plus tard"}],
])
def test_un_contrat_mal_forme_est_refuse(bad):
    with pytest.raises(ValueError):
        contract.parse(bad)


@pytest.mark.parametrize("check,verdict", [
    ({"type": "exists", "path": "a.json"}, "PASS"),
    ({"type": "json", "path": "a.json"}, "PASS"),
    ({"type": "absent", "path": "a.json", "value": "secret"}, "PASS"),
    ({"type": "max_bytes", "path": "a.json", "value": 3}, "FAIL"),
    ({"type": "exists", "path": "rien.md"}, "FAIL"),
    ({"type": "contains", "path": "../dehors", "value": "x"}, "INCONCLUSIVE"),
])
def test_le_catalogue_six(tmp_path, check, verdict):
    (tmp_path / "a.json").write_text('{"a": 1}', "utf-8")
    assert contract.measure(tmp_path, check)[0] == verdict
