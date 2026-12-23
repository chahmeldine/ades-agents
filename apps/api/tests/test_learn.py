"""La Mémoire qui s'améliore : expérimenter, évaluer, corriger, valider, capitaliser, réutiliser."""
import pytest
from fastapi.testclient import TestClient

from test_orchestrator import CHARTE, CTX, final, prompts, sandbox, tool, two  # noqa: F401

from acrom import agents, artefacts as A, db, files as F, learn, main, orchestrator as O

SPACES = CTX["spaces"]
HERE = {"origin": "http://localhost:3000"}


def refused(reason, space="Docs"):
    m = db.create_mission("p1", "three", f"THREE-{space}", "Toi", "x")
    db.mission_event(m, "verification_failed", f"THREE-{space}", reason)
    return m


def stable(rule, cue, space="write", created="Acrom (observation)"):
    e = learn.add("p1", space, rule, cue, created)
    learn.review(e, "THREE-Docs", True)
    learn.approve(e, "Toi")
    return e


# ---- expérimenter

def test_un_meme_refus_repete_devient_un_apprentissage_a_valider():
    refused("Le ton est trop familier")
    assert learn.observe("p1", SPACES) == 0  # une fois : rien à apprendre
    refused("Le ton est trop familier")
    assert learn.observe("p1", SPACES) == 1
    assert learn.observe("p1", SPACES) == 0  # idempotent
    e = learn.listing("p1")[0]
    assert (e["space"], e["status"], e["created_by"]) == ("write", "en-cours", "Acrom (observation)") and "trop familier" in e["rule"]


def test_une_correction_de_la_personne_devient_un_apprentissage_a_valider():
    m = db.create_mission("p1", "three", "THREE-Docs", "Toi", "offre")
    with A.acting("FOURTH-Producteur", m):
        F.save(F.space_dir("p1", "write"), "offre.md", "Notre offre standard")
    with A.acting(A.HUMAN):
        F.save(F.space_dir("p1", "write"), "offre.md", "Notre offre premium")
    assert learn.observe("p1", SPACES) == 1
    rule = learn.listing("p1")[0]["rule"]
    assert "offre.md" in rule and "Notre offre standard" in rule and "Notre offre premium" in rule
    assert learn.observe("p1", SPACES) == 0


# ---- valider, réutiliser

def test_rien_ne_s_applique_avant_relecture_puis_validation():
    e = learn.add("p1", "write", "Écris le ton de la charte en vouvoiement", "charte ton", "Acrom (observation)")
    assert learn.recall("p1", "write", "écris la charte") == []  # en-cours : appliqué à personne
    with pytest.raises(ValueError, match="relu par un autre agent|Pas encore relu"):
        learn.approve(e, "Toi")
    with pytest.raises(ValueError, match="ne peux pas relire"):
        learn.review(e, "Acrom (observation)", True)
    learn.review(e, "THREE-Docs", True)
    assert learn.recall("p1", "write", "écris la charte") == []  # relu, mais la personne n'a pas validé
    learn.approve(e, "Toi")
    assert [x["id"] for x in learn.recall("p1", "write", "écris la charte")] == [e]


def test_un_apprentissage_ne_vaut_que_pour_son_harnais_et_la_demande():
    mine = stable("Toujours vouvoyer dans la charte", "charte vouvoiement")
    other = stable("Toujours vouvoyer dans la charte", "charte vouvoiement", space="code")
    project = stable("Toujours citer la source dans la charte", "charte source", space="")
    got = {x["id"] for x in learn.recall("p1", "write", "écris la charte")}
    assert got == {mine, project} and other not in got
    assert learn.recall("p1", "write", "fais une facture") == []


def test_un_relecteur_qui_refuse_retire_l_apprentissage():
    e = learn.add("p1", "write", "Une règle douteuse sur la charte", "charte", "THREE-Docs")
    learn.review(e, "TWO-Orbite", False, "faux")
    assert learn.listing("p1") == [] and learn.history(e)[-1]["why"] == "refusé à la relecture : faux"


# ---- évaluer

def test_on_compte_si_un_apprentissage_aide():
    e = stable("Toujours vouvoyer dans la charte", "charte")
    ok, bad = db.create_mission("p1", "three", "THREE-Docs", "Toi", "a"), refused("refus")
    learn.recall("p1", "write", "la charte", ok)
    learn.recall("p1", "write", "la charte", bad)
    learn.settle(ok)
    learn.settle(bad)
    row = db.one("select uses,wins,losses from memory_entries where id=?", e)
    assert (row["uses"], row["wins"], row["losses"]) == (2, 1, 1)
    learn.settle(ok)  # une mission ne compte qu'une fois
    assert db.one("select wins from memory_entries where id=?", e)["wins"] == 1


# ---- corriger

def test_corriger_garde_chaque_version_et_demande_une_nouvelle_validation():
    e = stable("Vouvoyer dans la charte", "charte")
    learn.revise(e, "Vouvoyer dans la charte et les mails", "TWO-Orbite", "plus large")
    assert learn.recall("p1", "write", "charte") == []  # révisé : à valider de nouveau
    row = db.one("select * from memory_entries where id=?", e)
    assert (row["version"], row["status"], row["reviewed_by"]) == (2, "en-cours", None)
    assert [h["version"] for h in learn.history(e)] == [1, 1, 1, 2]
    assert "et les mails" not in learn.history(e)[0]["rule"]  # l'ancienne version reste lisible


# ---- capitaliser

def test_la_consolidation_fusionne_les_doublons_et_retire_ce_qui_n_aide_pas():
    a = stable("Vouvoyer dans la charte", "charte")
    b = learn.add("p1", "write", "Vouvoyer  dans la charte", "charte", "THREE-Docs")
    bad = stable("Écrire en rouge dans la charte", "charte rouge")
    db.run("update memory_entries set uses=6, wins=1, losses=5 where id=?", bad)
    done = learn.consolidate("p1")
    assert any(f"{b} fusionné dans {a}" in d for d in done) and any(f"{bad} retiré : n'aide pas" in d for d in done)
    assert [e["id"] for e in learn.listing("p1")] == [a]
    assert learn.history(bad)[-1]["status"] == "retired"  # la trace reste


# ---- dans la chaîne d'agents

def test_la_mission_recoit_les_apprentissages_valides_et_les_compte(prompts):
    e = stable("Dans une charte, donne les couleurs en hexadécimal", "charte graphique couleurs")
    prompts.queue.extend(CHARTE)
    agents.run_space_mission({"project": "p1", "projectName": "Orbite", "space": "write", "spaces": SPACES, "files": []}, SPACES[0], "ui:p1:write",
                             "Demande de l'utilisateur :\nÉcris la charte graphique", "Toi", [])
    assert "Apprentissages validés pour ce Space" in prompts[0] and "hexadécimal" in prompts[0]
    row = db.one("select uses,wins,losses from memory_entries where id=?", e)
    assert (row["uses"], row["wins"], row["losses"]) == (1, 1, 0)  # THREE puis FOURTH l'ont reçu : compté une fois ; réussi du premier coup


def test_three_propose_two_relit_la_personne_valide(prompts):
    propose = next(t for t in learn.tools("p1", SPACES, "THREE-Docs", "write") if t.name == "propose_learning")
    e = propose.run({"rule": "Toujours dater la charte", "when": "charte"}).split(": ")[1].split(".")[0]
    three = {t.name: t for t in learn.tools("p1", SPACES, "THREE-Docs", "write")}
    with pytest.raises(ValueError, match="ne peux pas relire"):
        three["review_memory"].run({"id": e, "ok": "oui"})  # il ne relit pas ce qu'il a proposé
    assert e in three["memory_inbox"].run({})
    two_tools = {t.name: t for t in learn.tools("p1", SPACES, "TWO-Orbite")}
    assert "propose_learning" not in two_tools  # TWO relit, il ne propose pas pour un Space
    assert "attend la validation" in two_tools["review_memory"].run({"id": e, "ok": "oui"})
    with TestClient(main.app, base_url="http://localhost:3000") as web:
        assert web.post("/api/ui/memory", params={"project": "p1"}, json={"id": e, "action": "approve"}).status_code == 403  # pas depuis la page : refusé
        assert web.post("/api/ui/memory", params={"project": "p1"}, json={"id": e, "action": "approve"}, headers=HERE).status_code == 200
        assert [x["status"] for x in web.get("/api/ui/memory", params={"project": "p1"}).json()] == ["stable"]
    assert [x["id"] for x in learn.recall("p1", "write", "dater la charte")] == [e]


def test_un_space_protege_garde_sa_memoire_pour_son_three():
    e = learn.add("p1", "legal", "Citer l'article de loi", "contrat", "Acrom (observation)")
    two_tools = {t.name: t for t in learn.tools("p1", SPACES, "TWO-Orbite")}
    assert e not in two_tools["memory_inbox"].run({})
    with pytest.raises(ValueError, match="hors de ton harnais"):
        two_tools["review_memory"].run({"id": e, "ok": "oui"})
    legal = {t.name: t for t in learn.tools("p1", SPACES, "THREE-Légal", "legal")}
    assert e in legal["memory_inbox"].run({})
