"""La mémoire du projet : qui retrouve quoi, selon son niveau."""
import pytest

from acrom import artefacts as A, db, files as F, memory

WRITE = {"key": "write", "name": "Docs", "type": "Administratif", "specs": ""}
CODE = {"key": "code", "name": "Site", "type": "Coding", "specs": ""}
LEGAL = {"key": "legal", "name": "Légal", "type": "Legal", "specs": ""}
SPACES = [WRITE, CODE, LEGAL]


@pytest.fixture(autouse=True)
def sandbox(tmp_path, monkeypatch):
    monkeypatch.setenv("ACROM_DATA", str(tmp_path / "data"))
    monkeypatch.setenv("ACROM_WORKSPACE", str(tmp_path / "projets"))
    for k in ("ACROM_AGENTS_URL", "ACROM_MEILI_URL", "ACROM_QDRANT_URL"):
        monkeypatch.delenv(k, raising=False)  # la mémoire doit marcher sans service externe
    for s in SPACES:
        F.ensure_space({"project": "p1", "projectName": "Orbite", "space": s["key"], "spaceName": s["name"], "type": s["type"]})


def put(space, path, text):
    F.save(F.space_dir("p1", space), path, text)


def paths(hits):
    return {(h["space"], h["path"]) for h in hits}


def test_two_retrouve_ce_que_les_spaces_lisibles_contiennent():
    put("write", "offre.md", "Notre offre premium couvre la livraison express.")
    put("code", "README.md", "Le site utilise Nuxt et une base SQLite.")
    hits = memory.search("p1", SPACES, "two", "livraison express")
    assert ("write", "offre.md") in paths(hits)
    assert ("code", "README.md") not in paths(hits)


def test_three_retrouve_son_space_et_les_autres_mais_pas_les_spaces_proteges():
    put("write", "offre.md", "Tarif annuel : 1200 euros")
    put("code", "notes.md", "Tarif affiché sur la page d'accueil")
    put("legal", "contrat.md", "Tarif confidentiel négocié avec le client")
    mine = paths(memory.search("p1", SPACES, "three", "tarif", here="code"))
    assert ("code", "notes.md") in mine and ("write", "offre.md") in mine
    assert not any(space == "legal" for space, _ in mine)
    assert not any(space == "legal" for space, _ in paths(memory.search("p1", SPACES, "two", "tarif")))
    # son propre Space protégé, son THREE le retrouve
    assert ("legal", "contrat.md") in paths(memory.search("p1", SPACES, "three", "tarif", here="legal"))


def test_les_documents_deposes_au_projet_sont_retrouves():
    put("projet", "imports/cahier.md", "Le cahier des charges demande une application mobile.")
    assert ("projet", "imports/cahier.md") in paths(memory.search("p1", SPACES, "two", "application mobile"))


def test_un_fichier_modifie_puis_supprime_suit_l_index():
    put("write", "offre.md", "version avec le mot zircon")
    assert memory.search("p1", SPACES, "two", "zircon")
    put("write", "offre.md", "version sans le mot")
    assert not memory.search("p1", SPACES, "two", "zircon")
    F.trash(F.space_dir("p1", "write"), "offre.md")
    assert not memory.search("p1", SPACES, "two", "version")


def test_les_facts_et_les_missions_terminees_sont_retrouves():
    put("write", "societe.md", "Fiche société")
    a = A.find("p1", "write", "societe.md")
    with A.acting("FOURTH-Producteur"):
        A.set_fact(a["id"], "siren", "123456789")
    m = db.create_mission("p1", "three", "THREE-Docs", "Toi", "Rédiger les mentions légales")
    db.set_mission(m, status="done", summary="Mentions légales rédigées et vérifiées")
    hits = memory.search("p1", SPACES, "two", "siren 123456789")
    assert any("siren : 123456789" in h["text"] for h in hits)
    assert any(h["path"] == f"mission {m}" for h in memory.search("p1", SPACES, "two", "mentions légales"))


def test_une_mission_d_un_space_protege_reste_cachee():
    m = db.create_mission("p1", "three", "THREE-Légal", "Toi", "Dossier de marque secret")
    db.set_mission(m, status="done", summary="Dépôt de la marque préparé")
    assert not memory.search("p1", SPACES, "two", "marque")
    assert memory.search("p1", SPACES, "three", "marque", here="legal")


def test_le_paquet_de_contexte_est_court_et_etiquete_stable_ou_en_cours():
    put("write", "charte.md", "La couleur principale est le violet.")
    A.promote(A.find("p1", "write", "charte.md")["id"], "THREE-Docs")
    put("code", "brouillon.md", "La couleur du bouton est le violet aussi.")
    pack = memory.context_pack("p1", SPACES, "two", "couleur violet")
    assert "[Docs · charte.md · stable]" in pack and "[Site · brouillon.md · en-cours]" in pack
    assert len(pack) <= memory.PACK


def test_rien_a_chercher_ne_plante_pas():
    assert memory.search("p1", SPACES, "two", "") == []
    assert memory.context_pack("p1", SPACES, "two", "zzzzintrouvable") == ""
