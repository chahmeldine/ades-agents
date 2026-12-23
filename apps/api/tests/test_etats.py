"""Prescription : un état A constaté, un état B visé, des invariants qui tiennent avant et après."""
import json

import pytest

from test_contrat import PRODUCE, delegate, judged, mission
from test_orchestrator import CTX, OK, final, prompts, sandbox, tool  # noqa: F401

from acrom import agents, artefacts as A, contract, db, files as F, protection as P

set_siren = json.dumps({"tool": "set_fact", "args": {"path": "page.md", "name": "siren", "value": "999"}})
A_OK = {"description": "La page existe", "checks": [{"id": "A1", "requirement": "page présente", "check": {"type": "exists", "path": "page.md"}}]}
B_OK = {"description": "La page dit bonjour", "checks": [{"id": "B1", "requirement": "dit bonjour", "check": {"type": "contains", "path": "a.md", "value": "bonjour"}}]}
MENTIONS = {"id": "I1", "requirement": "les mentions ne changent pas", "check": {"type": "unchanged", "path": "page.md"}}


@pytest.fixture
def page(sandbox):
    F.save(F.space_dir("p1", "write"), "page.md", "mentions légales")
    a = A.find("p1", "write", "page.md")
    A.set_fact(a["id"], "siren", "123")
    return a


def prescribe(**contract_):
    return tool("delegate_fourth", task="Écris a.md", expected=["a.md"], **contract_)


def test_etats_et_invariants_sont_juges_et_conserves(prompts, page):
    m, reviews = mission(prompts, prescribe(state_a=A_OK, state_b=B_OK, invariants=[MENTIONS]), *PRODUCE, OK)
    got = {c["id"]: (c["kind"], c["verdict"]) for c in json.loads(reviews[0]["criteria"])}
    assert got == {"B1": ("state_b", "PASS"), "I1": ("invariant", "PASS")} and m["status"] == "done"


@pytest.mark.parametrize("invariant,change", [
    (MENTIONS, tool("write_file", path="page.md", content="autre chose")),
    ({"id": "I2", "requirement": "le SIREN reste", "check": {"type": "fact", "path": "page.md", "name": "siren"}}, set_siren),
])
def test_un_invariant_casse_refuse_meme_si_le_resultat_est_la(prompts, page, invariant, change):
    # un fact fixé à la main ne se change pas par un agent : on le repart d'une valeur d'agent
    if invariant["id"] == "I2":
        db.run("update facts set human=0, status='en-cours' where name='siren'")
    step = [change, *PRODUCE]
    _, reviews = mission(prompts, prescribe(state_b=B_OK, invariants=[invariant]), *step, *step, *step)
    assert reviews[0]["verdict"] == "FAIL" and invariant["id"] in reviews[0]["reason"]


def test_un_etat_a_faux_renvoie_le_contrat_a_three(prompts, page):
    wrong = {"checks": [{"id": "A1", "requirement": "x", "check": {"type": "contains", "path": "page.md", "value": "absent"}}]}
    mission(prompts, prescribe(state_a=wrong), final("Le point de départ n'est pas celui que je croyais."))
    assert "état A" in prompts[1] and not (F.space_dir("p1", "write") / "a.md").exists()


def test_un_invariant_sans_controle_est_juge_par_five(prompts, page):
    soft = {"id": "C2", "requirement": "Le ton reste sobre"}
    _, reviews = mission(prompts, prescribe(invariants=[soft]), *PRODUCE, OK, judged("FAIL"), *PRODUCE, OK, judged("PASS"))
    assert [r["verdict"] for r in reviews] == ["FAIL", "PASS"]


@pytest.mark.parametrize("bad", [
    {"state_a": "texte libre"},
    {"state_a": {"checks": [{"id": "A1", "requirement": "sans contrôle"}]}},
    {"state_b": {"checks": [{"id": "B1", "requirement": "x", "check": {"type": "unchanged", "path": "a"}}]}},
    {"invariants": [{"id": "I", "requirement": "x", "check": {"type": "fact", "path": "a"}}]},
    {"invariants": [MENTIONS], "criteria": [{"id": "I1", "requirement": "même id"}]},
])
def test_une_prescription_mal_formee_est_refusee(bad):
    with pytest.raises(ValueError):
        contract.prescribe(bad)
