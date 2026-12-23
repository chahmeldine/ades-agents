"""Un fact n'est un fact qu'une fois confirmé ; ce qui est périmé se repère."""
import pytest
from fastapi.testclient import TestClient

from test_orchestrator import CTX, final, prompts, sandbox, tool  # noqa: F401

from acrom import agents, artefacts as A, db, files as F, ingest, main, obsolete, reactive as R, refs, tools as T

SPACES = CTX["spaces"]
FROM_PAGE = {"origin": "http://localhost:3000"}
OLD = "2020-01-01T00:00:00.000Z"


def doc(space="write", path="kbis.md", text="Kbis\nSIREN : 123 456 789"):
    F.save(F.space_dir("p1", space), path, text)
    return A.find("p1", space, path)


def status(a, name):
    return next(f for f in A.facts(a["id"], retired=True) if f["name"] == name)


def age(table, days_ago_ts=OLD, **where):
    db.run(f"update {table} set ts=? where " + " and ".join(f"{k}=?" for k in where), days_ago_ts, *where.values())


# ---- confirmer

def test_ce_qu_un_agent_repere_n_est_qu_un_candidat():
    a = doc()
    with A.acting("TWO-Orbite"):
        ingest.extract("p1", "write", ["kbis.md"])
    f = status(a, "siren")
    assert (f["status"], f["author"], f["confirmed_by"]) == ("en-cours", "TWO-Orbite", None)
    assert any(r["name"] == "siren" for r in obsolete.to_confirm("p1", SPACES))
    assert "(à confirmer)" in T.read_published("p1", "write", "kbis.md")


def test_la_personne_qui_fixe_un_fact_le_confirme_du_meme_geste():
    a = doc()
    with A.acting(A.HUMAN):
        A.set_fact(a["id"], "siren", "123456789")
    assert (status(a, "siren")["status"], status(a, "siren")["confirmed_by"]) == ("stable", "Toi")
    assert obsolete.to_confirm("p1", SPACES) == []


def test_un_agent_ne_confirme_jamais_ce_qu_il_a_produit():
    a = doc()
    with A.acting("FOURTH-Producteur"):
        A.set_fact(a["id"], "siren", "123456789")
    with pytest.raises(ValueError, match="ne peux pas confirmer ce que tu as produit"):
        A.confirm_fact(a["id"], "siren", "FOURTH-Producteur")
    A.confirm_fact(a["id"], "siren", "THREE-Docs")  # un autre agent
    assert status(a, "siren")["status"] == "stable" and status(a, "siren")["confirmed_by"] == "THREE-Docs"


def test_une_nouvelle_valeur_d_agent_ne_remplace_pas_un_fact_confirme():
    a = doc()
    with A.acting("FOURTH-Producteur"):
        A.set_fact(a["id"], "siren", "123456789")
    A.confirm_fact(a["id"], "siren", "THREE-Docs")
    with A.acting("FOURTH-Autre"):
        A.set_fact(a["id"], "siren", "987654321")
    f = status(a, "siren")
    assert (f["value"], f["proposal"], f["proposal_by"], f["status"]) == ("123456789", "987654321", "FOURTH-Autre", "stable")
    F.save(F.space_dir("p1", "code"), "p.md", "SIREN {{write:kbis.md#siren}}")
    assert "123456789" in T.read_published("p1", "code", "p.md")  # la source de vérité n'a pas bougé
    A.confirm_fact(a["id"], "siren", "Toi")
    assert status(a, "siren")["value"] == "987654321" and status(a, "siren")["proposal"] is None
    assert "987654321" in T.read_published("p1", "code", "p.md")


def test_refuser_un_candidat_le_fait_disparaitre_et_garde_le_fact_confirme():
    a = doc()
    with A.acting("FOURTH-Producteur"):
        A.set_fact(a["id"], "siren", "111111111")
        A.set_fact(a["id"], "siret", "11111111100012")
    A.confirm_fact(a["id"], "siren", "Toi")
    with A.acting("FOURTH-Autre"):
        A.set_fact(a["id"], "siren", "222222222")
    A.reject_fact(a["id"], "siren", "Toi")  # la proposition tombe
    A.reject_fact(a["id"], "siret", "Toi")  # le candidat disparaît
    assert status(a, "siren")["value"] == "111111111" and status(a, "siren")["proposal"] is None
    assert [f["name"] for f in A.facts(a["id"])] == ["siren"]
    with pytest.raises(ValueError, match="seule la personne"):
        A.reject_fact(a["id"], "siren", "THREE-Docs")


# ---- retirer

def test_un_fact_retire_n_est_plus_servi_et_ce_qui_l_avait_lu_est_a_revoir():
    a = doc()
    with A.acting(A.HUMAN):
        A.set_fact(a["id"], "adresse", "12 rue des Lilas")
    F.save(F.space_dir("p1", "code"), "mentions.md", "Siège : {{write:kbis.md#adresse}}")
    m = db.create_mission("p1", "three", "THREE-Site", "Toi", "Fais la carte", verifier="THREE-Site")
    with A.acting("FOURTH-Producteur", m):
        F.save(F.space_dir("p1", "code"), "carte.md", "Carte")
        T.read_published("p1", "code", "mentions.md")
    A.retire_fact(a["id"], "adresse", "l'entreprise a déménagé")
    assert A.facts(a["id"]) == [] and status(a, "adresse")["status"] == "retired"
    text, used, broken = refs.render("p1", "code", "{{write:kbis.md#adresse}}")
    assert used == [] and "retiré, il est obsolète : l'entreprise a déménagé" in broken[0]  # visible, jamais une valeur périmée
    assert "carte.md" in {r["path"] for r in R.listing("p1")}
    A.restore_fact(a["id"], "adresse", "Toi")
    assert "12 rue des Lilas" in refs.render("p1", "code", "{{write:kbis.md#adresse}}")[0]


# ---- repérer l'obsolète

def kinds(items):
    return {(i["kind"], i["path"], i["name"]) for i in items}


def test_une_valeur_remplacee_par_une_plus_recente_est_signalee():
    old, new = doc("write", "statuts.md", "Statuts"), doc("code", "contrat.md", "Contrat")
    with A.acting(A.HUMAN):
        A.set_fact(old["id"], "siren", "111111111")
    age("facts", artefact_id=old["id"], name="siren")
    with A.acting(A.HUMAN):
        A.set_fact(new["id"], "siren", "222222222")
    item = next(i for i in obsolete.scan("p1", SPACES) if i["name"] == "siren")
    assert (item["path"], "plus récent dans « contrat.md »" in item["why"]) == ("statuts.md", True)


def test_aucune_duree_n_entre_en_jeu():
    a = doc()
    with A.acting(A.HUMAN):
        A.set_fact(a["id"], "siren", "123456789")  # confirmé, personne ne le cite : rien à signaler
    age("facts", artefact_id=a["id"], name="siren")
    F.save(F.space_dir("p1", "write"), "brouillon.md", "v1")
    F.save(F.space_dir("p1", "write"), "brouillon.md", "v2")  # un brouillon est un état normal
    db.run("update artefact_versions set ts=?", OLD)
    assert obsolete.scan("p1", SPACES) == []


def test_lien_casse_et_reference_cassee():
    target = doc("write", "cible.md", "x")
    A.link("p1", "code", target["id"], "vivant")
    db.run("update artefacts set deleted=1 where id=?", target["id"])
    F.save(F.space_dir("p1", "code"), "page.md", "{{write:absent.md#siren}}")
    found = kinds(obsolete.scan("p1", SPACES))
    assert ("lien", "cible.md", "") in found and ("référence", "page.md", "siren") in found


def test_les_spaces_proteges_restent_hors_de_la_vue_de_two():
    a = doc("legal", "contrat.md", "Contrat")
    with A.acting("FOURTH-Producteur"):
        A.set_fact(a["id"], "siren", "123456789")
    assert obsolete.to_confirm("p1", SPACES) == [] and not [i for i in obsolete.scan("p1", SPACES) if i["space"] == "legal"]
    assert obsolete.to_confirm("p1", SPACES, here="legal")[0]["name"] == "siren"  # son THREE le voit


# ---- outils des agents et gestes de la personne

def test_three_confirme_les_facts_de_son_space_sauf_protege():
    a, legal = doc(), doc("legal", "contrat.md", "Contrat")
    with A.acting("FOURTH-Producteur"):
        A.set_fact(a["id"], "siren", "123456789")
        A.set_fact(legal["id"], "siren", "123456789")
    three = {t.name: t for t in obsolete.tools("p1", SPACES, "THREE-Docs", "write")}
    assert "siren = 123456789" in three["unconfirmed_facts"].run({})
    assert "Confirmé" in three["confirm_fact"].run({"path": "kbis.md", "name": "siren"})
    with pytest.raises(ValueError, match="hors de ton harnais"):
        three["confirm_fact"].run({"path": "contrat.md", "name": "siren", "space": "legal"})
    guard = {t.name: t for t in obsolete.tools("p1", SPACES, "THREE-Légal", "legal")}
    with pytest.raises(ValueError, match="seule la personne confirme"):
        guard["confirm_fact"].run({"path": "contrat.md", "name": "siren"})


def test_la_personne_confirme_refuse_et_retire_depuis_la_page():
    a = doc()
    with A.acting("FOURTH-Producteur"):
        A.set_fact(a["id"], "siren", "123456789")
        A.set_fact(a["id"], "siret", "12345678900012")
    body = {"spaces": SPACES}
    with TestClient(main.app, base_url="http://localhost:3000") as web:
        q = {"project": "p1", "space": "write"}
        assert web.post("/api/ui/fact", params=q, json={"path": "kbis.md", "name": "siren", "action": "confirm"}).status_code == 403
        assert web.post("/api/ui/fact", params=q, json={"path": "kbis.md", "name": "siren", "action": "confirm"}, headers=FROM_PAGE).status_code == 200
        assert web.post("/api/ui/fact", params=q, json={"path": "kbis.md", "name": "siret", "action": "reject"}, headers=FROM_PAGE).status_code == 200
        assert web.post("/api/ui/fact", params=q, json={"path": "kbis.md", "name": "siren", "action": "retire", "why": "périmé"}, headers=FROM_PAGE).status_code == 200
        got = web.post("/api/ui/review", params={"project": "p1"}, json=body).json()
        assert got["toConfirm"] == [] and status(a, "siren")["status"] == "retired"
    assert status(a, "siren")["note"] == "périmé" and [f["name"] for f in A.facts(a["id"], retired=True)] == ["siren"]


def test_la_page_ne_recoit_que_ce_qui_concerne_le_space_qu_elle_regarde():
    a, b = doc("write", "kbis.md"), doc("code", "site.md", "Site")
    with A.acting("FOURTH-Producteur"):
        A.set_fact(a["id"], "siren", "123456789")
        A.set_fact(b["id"], "url", "https://exemple.fr")
    with TestClient(main.app, base_url="http://localhost:3000") as web:
        got = web.post("/api/ui/review", params={"project": "p1", "space": "write"}, json={"spaces": SPACES}).json()
        assert [r["name"] for r in got["toConfirm"]] == ["siren"]
        both = web.post("/api/ui/review", params={"project": "p1"}, json={"spaces": SPACES}).json()
        assert {r["name"] for r in both["toConfirm"]} == {"siren", "url"}
