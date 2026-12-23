"""Les fichiers donnés à TWO entrent dans le projet déjà structurés."""
from test_orchestrator import CTX, final, prompts, sandbox, tool  # noqa: F401

from acrom import agents, artefacts as A, files as F, ingest

DOC = """# Kbis de la société
SIREN : 123 456 789 — SIRET 123 456 789 00012
Contact : direction@exemple.fr, 01 23 45 67 89, https://exemple.fr/contact
Couleurs de la marque : #7B6EF6 et #0B0A12
"""


def facts(space, path):
    return {f["name"]: f["value"] for f in A.facts(A.find("p1", space, path)["id"])}


def test_les_valeurs_precises_deviennent_des_facts_du_fichier():
    F.save(F.space_dir("p1", "write"), "kbis.md", DOC)
    with A.acting("TWO-Orbite"):
        lines = ingest.extract("p1", "write", ["kbis.md"])
    got = facts("write", "kbis.md")
    assert got["siren"] == "123456789" and got["siret"] == "12345678900012"  # le SIRET n'est pas pris pour un SIREN
    assert got["email"] == "direction@exemple.fr" and got["telephone"] == "01 23 45 67 89"
    assert got["url"] == "https://exemple.fr/contact"
    assert (got["couleur"], got["couleur_2"]) == ("#7B6EF6", "#0B0A12")
    assert got["resume"] == "Kbis de la société" and "siren 123456789" in lines[0]
    assert A.facts(A.find("p1", "write", "kbis.md")["id"])[0]["author"] == "TWO-Orbite"


def test_rien_d_invente_dans_un_texte_sans_valeur():
    F.save(F.space_dir("p1", "write"), "idee.md", "Une idée de site pour les artisans du quartier.")
    with A.acting("TWO-Orbite"):
        assert ingest.extract("p1", "write", ["idee.md"]) == []
    assert set(facts("write", "idee.md")) == {"resume"}


def test_deux_documents_qui_se_contredisent_sont_signales_sans_rien_ecraser():
    F.save(F.space_dir("p1", "write"), "kbis.md", "Kbis\nSIREN : 123 456 789")
    F.save(F.space_dir("p1", "code"), "statuts.md", "Statuts\nSIREN : 987 654 321\nContact : a@x.fr")
    F.save(F.space_dir("p1", "legal"), "autre.md", "Autre\nContact : b@y.fr")
    with A.acting("TWO-Orbite"):
        for sp, p in (("write", "kbis.md"), ("code", "statuts.md"), ("legal", "autre.md")):
            ingest.extract("p1", sp, [p])
    clash = ingest.conflicts("p1")
    assert [c["fact"] for c in clash] == ["siren"]  # deux e-mails différents ne sont pas une contradiction
    assert set(clash[0]["values"]) == {"123456789", "987654321"}
    assert facts("write", "kbis.md")["siren"] == "123456789" and facts("code", "statuts.md")["siren"] == "987654321"


def test_ce_qui_manque_d_apres_le_type_des_spaces():
    assert set(ingest.missing("p1", CTX["spaces"])) >= {"siren (attendu pour « Docs »)", "url (attendu pour « Site »)", "siren (attendu pour « Légal »)"}
    F.save(F.space_dir("p1", "write"), "kbis.md", DOC)
    with A.acting("TWO-Orbite"):
        ingest.extract("p1", "write", ["kbis.md"])
    left = ingest.missing("p1", CTX["spaces"])
    assert not any(x.startswith(("siren", "email", "telephone")) for x in left) and "url (attendu pour « Site »)" not in left  # le Kbis donne une URL


def test_two_range_un_fichier_et_rend_les_valeurs_et_les_contradictions(prompts):
    F.save(F.space_dir("p1", "projet"), "imports/kbis.md", DOC)
    F.save(F.space_dir("p1", "code"), "statuts.md", "Statuts\nSIREN : 987 654 321")
    with A.acting("TWO-Orbite"):
        ingest.extract("p1", "code", ["statuts.md"])
    prompts.queue.extend([tool("file_into_space", space="write", files=["imports/kbis.md"]), tool("project_gaps"), final("Rangé, deux SIREN différents : à trancher.")])
    i = {"project": "p1", "projectName": "Orbite", "spaces": CTX["spaces"], "text": "Range ce Kbis", "files": []}
    agents.run_two(i, "ui:p1:two", "Range ce Kbis", [])
    sent = "\n".join(prompts)
    assert "Valeurs repérées" in sent and "siren 123456789" in sent
    assert "À TRANCHER, deux documents se contredisent" in sent and "987654321" in sent
    assert "Contradictions :" in sent and "Rien d'attendu ne manque" in sent  # le Kbis donne tout ce que ces Spaces attendent
