"""Références dynamiques : {{chemin#fact}} reste à jour sans mission."""
import json

from test_orchestrator import CHARTE, CTX, OK, PAGE, PLAN, prompts, sandbox, tool, two  # noqa: F401

from acrom import agents, artefacts as A, db, files as F, reactive as R, refs, tools as T


def society():
    F.save(F.space_dir("p1", "write"), "societe.md", "Fiche de la société")
    a = A.find("p1", "write", "societe.md")
    with A.acting("FOURTH-Producteur"):
        A.set_fact(a["id"], "adresse", "12 rue des Lilas, Paris")
    return a


def test_un_lecteur_voit_la_valeur_d_aujourd_hui_et_le_fichier_garde_la_reference():
    a = society()
    F.save(F.space_dir("p1", "code"), "mentions.md", "Siège : {{write:societe.md#adresse}}")
    assert "12 rue des Lilas" in T.read_published("p1", "code", "mentions.md")
    assert "{{write:societe.md#adresse}}" in (F.space_dir("p1", "code") / "mentions.md").read_text("utf-8")
    with A.acting(A.HUMAN):
        A.set_fact(a["id"], "adresse", "3 avenue Foch, Lyon")
    seen = T.read_published("p1", "code", "mentions.md")
    assert "3 avenue Foch" in seen and "Lilas" not in seen  # aucune mission, aucun modèle


def test_on_sait_qui_cite_un_fact():
    a = society()
    F.save(F.space_dir("p1", "code"), "mentions.md", "Siège : {{write:societe.md#adresse}}")
    F.save(F.space_dir("p1", "write"), "contrat.md", "Adresse : {{societe.md#adresse}}")  # même Space : sans préfixe
    assert {u["path"] for u in refs.users_of(a["id"], "adresse")} == {"mentions.md", "contrat.md"}
    F.save(F.space_dir("p1", "write"), "contrat.md", "Plus de référence")
    assert {u["path"] for u in refs.users_of(a["id"], "adresse")} == {"mentions.md"}


def test_une_reference_inconnue_n_est_jamais_remplacee_par_une_valeur():
    society()
    text, used, broken = refs.render("p1", "code", "{{write:societe.md#siren}} {{write:nulle.md#x}}")
    assert used == [] and text == "{{write:societe.md#siren}} {{write:nulle.md#x}}"
    assert "fact « siren » inconnu" in broken[0] and "fichier « nulle.md » inconnu" in broken[1]


def test_un_space_protege_n_est_pas_lisible_par_reference():
    F.save(F.space_dir("p1", "legal"), "marque.md", "Marque")
    with A.acting("FOURTH-Producteur"):
        A.set_fact(A.find("p1", "legal", "marque.md")["id"], "numero", "FR4812345")
    text, used, broken = refs.render("p1", "code", "N° {{legal:marque.md#numero}}")
    assert used == [] and "Space protégé" in broken[0]
    # son propre Space, lui, peut citer ses facts
    assert refs.render("p1", "legal", "N° {{marque.md#numero}}")[0] == "N° FR4812345"


def test_un_changement_de_fact_signale_ce_qui_a_ete_produit_en_lisant_le_document():
    a = society()
    F.save(F.space_dir("p1", "write"), "mentions.md", "Siège : {{societe.md#adresse}}")
    m = db.create_mission("p1", "three", "THREE-Site", "Toi", "page contact")
    with A.acting("FOURTH-Producteur", m):
        T.read_published("p1", "write", "mentions.md")  # il lit le document, qui cite le fact
        F.save(F.space_dir("p1", "code"), "contact.md", "Contact : 12 rue des Lilas, Paris")
    with A.acting(A.HUMAN):
        A.set_fact(a["id"], "adresse", "3 avenue Foch, Lyon")
    assert [r["path"] for r in R.listing("p1")] == ["contact.md"]


def test_la_verification_refuse_une_reference_cassee_sans_appeler_le_modele(prompts):
    prompts.queue.extend([
        tool("delegate_fourth", task="Écris mentions.md", expected=["mentions.md"]),
        tool("write_file", path="mentions.md", content="Siège : {{write:societe.md#adresse}}"), '{"final": "fait"}',
        tool("write_file", path="mentions.md", content="Siège : 12 rue des Lilas"), '{"final": "corrigé"}', OK])
    agents.run_space_mission({"project": "p1", "projectName": "Orbite", "space": "code", "spaces": CTX["spaces"], "files": []}, CTX["spaces"][1], "ui:p1:code", "écris les mentions", "Toi", [])
    why = [e["reason"] for e in db.all_("select reason from mission_events where event='verification_failed'")]
    assert len(why) == 1 and "Référence qui ne mène à rien" in why[0] and "siège" not in why[0].lower()


def test_une_ancienne_version_garde_les_valeurs_de_son_epoque():
    import time

    a = society()
    F.save(F.space_dir("p1", "code"), "mentions.md", "Siège : {{write:societe.md#adresse}}")
    A.promote(A.find("p1", "code", "mentions.md")["id"], "THREE-Site")  # version 1, stable
    time.sleep(0.01)
    with A.acting(A.HUMAN):
        A.set_fact(a["id"], "adresse", "3 avenue Foch, Lyon")
    F.save(F.space_dir("p1", "code"), "mentions.md", "Siège : {{write:societe.md#adresse}} (mis à jour)")
    page = A.find("p1", "code", "mentions.md")
    assert "3 avenue Foch" in T.read_published("p1", "code", "mentions.md")  # la dernière : valeur d'aujourd'hui
    assert "12 rue des Lilas" in T.read_published("p1", "code", "mentions.md", pinned=1)  # la version 1 : valeur de son époque
    assert page["version"] == 2


# ---- un artefact entier : le logo du Space design

LOGO = '<svg xmlns="http://www.w3.org/2000/svg"><circle r="5" fill="#7B6EF6"/></svg>'
LOGO2 = '<svg xmlns="http://www.w3.org/2000/svg"><circle r="9" fill="#0B0A12"/></svg>'


def brand():
    """Le Space design publie son logo (version stable) ; le site, une facture et une signature le citent."""
    F.save(F.space_dir("p1", "write"), "logo.svg", LOGO)
    logo = A.find("p1", "write", "logo.svg")
    A.promote(logo["id"], "THREE-Docs")
    F.save(F.space_dir("p1", "code"), "index.html", '<header><img src="{{write:logo.svg}}"></header>')
    F.save(F.space_dir("p1", "code"), "signature.txt", "Cordialement\n{{write:mentions.md}}")
    F.save(F.space_dir("p1", "write"), "mentions.md", "Orbite SAS · 3 rue X")
    A.promote(A.find("p1", "write", "mentions.md")["id"], "THREE-Docs")
    return logo


def test_une_image_se_cite_par_son_adresse_un_document_par_son_texte():
    logo = brand()
    text, used, broken = refs.render("p1", "code", "{{write:logo.svg}} | {{write:mentions.md}}")
    assert broken == [] and [u["fact"] for u in used] == [None, None]
    assert text.startswith(f"/api/ui/asset?project=p1&space=write&path=logo.svg | Orbite SAS")
    assert {u["path"] for u in refs.users_of(logo["id"], "")} == {"index.html"}  # on sait que le site cite le logo


def test_ce_qui_ressemble_a_une_reference_sans_en_etre_une_reste_intact():
    brand()
    page = "<p>{{ item.name }} {{ count }} {{ user.email }}</p>"
    assert refs.render("p1", "code", page) == (page, [], [])  # expressions de modèle : ni remplacées, ni refusées
    assert refs.render("p1", "code", "{{write:absent.svg}}")[2] == ["{{write:absent.svg}} (fichier « absent.svg » inconnu dans « write »)"]


def test_l_asset_sert_la_version_stable_pas_le_brouillon():
    from fastapi.testclient import TestClient

    from acrom import main

    logo = brand()
    F.save(F.space_dir("p1", "write"), "logo.svg", LOGO2)  # un brouillon : pas encore validé
    with TestClient(main.app, base_url="http://localhost:3000") as web:
        got = web.get("/api/ui/asset", params={"project": "p1", "space": "write", "path": "logo.svg"})
        assert got.status_code == 200 and got.text == LOGO and got.headers["content-type"] == "image/svg+xml"
        A.promote(logo["id"], "THREE-Docs")  # le nouveau logo est validé : tout le monde le voit
        assert web.get("/api/ui/asset", params={"project": "p1", "space": "write", "path": "logo.svg"}).text == LOGO2


def test_le_site_la_signature_et_la_facture_suivent_le_logo_sans_mission():
    from fastapi.testclient import TestClient

    from acrom import main

    logo = brand()
    with TestClient(main.app, base_url="http://localhost:3000") as web:
        site = web.get("/api/ui/preview/p1/code/index.html")
        assert '<img src="/api/ui/asset?project=p1&space=write&path=logo.svg">' in site.text
        sign = web.get("/api/ui/rendered", params={"project": "p1", "space": "code", "path": "signature.txt"})
        assert "Orbite SAS · 3 rue X" in sign.text and "{{" not in sign.text
        F.save(F.space_dir("p1", "write"), "mentions.md", "Orbite SAS · 8 avenue Y")
        A.promote(A.find("p1", "write", "mentions.md")["id"], "THREE-Docs")
        again = web.get("/api/ui/rendered", params={"project": "p1", "space": "code", "path": "signature.txt"})
        assert "8 avenue Y" in again.text and "3 rue X" not in again.text  # la mention change : la signature suit
        assert (F.space_dir("p1", "code") / "signature.txt").read_text("utf-8").endswith("{{write:mentions.md}}")  # le fichier garde la référence


def test_un_artefact_produit_a_partir_du_logo_est_a_revoir_quand_le_logo_change():
    logo = brand()
    m = db.create_mission("p1", "three", "THREE-Site", "Toi", "Fais la carte de visite", verifier="THREE-Site")
    with A.acting("FOURTH-Producteur", m):
        F.save(F.space_dir("p1", "code"), "carte.html", "Carte")
        T.read_published("p1", "code", "index.html")  # lit la page, donc le logo qu'elle cite
    F.save(F.space_dir("p1", "write"), "logo.svg", LOGO2)
    A.promote(logo["id"], "THREE-Docs")  # nouveau logo validé
    flagged = {r["path"] for r in R.listing("p1")}
    assert "carte.html" in flagged
    why = next(r["why"] for r in R.listing("p1") if r["path"] == "carte.html")
    assert "logo.svg" in why and "nouvelle version stable" in why


def test_un_texte_piege_ne_ralentit_pas_la_lecture():
    """Chaque lecture d'un fichier texte cherche des références : un document malveillant ne doit pas bloquer le serveur."""
    import time

    pieges = ["{{" + " " * 400, "{{x" + " " * 1600 + "y", "{{ " + "a " * 20000, "{{" + " a" * 20000, "{{a:" + "b " * 20000 + "#", "{{" * 5000]
    start = time.perf_counter()
    for text in pieges:
        refs.render("p1", "write", text)
        refs.find(text)
    assert time.perf_counter() - start < 1.0
