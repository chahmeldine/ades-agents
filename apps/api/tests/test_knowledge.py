"""Le Space Knowledge : créé avec le projet, publiable comme un site de documentation sans rien de protégé."""
import pytest
from fastapi.testclient import TestClient

from test_orchestrator import prompts, sandbox  # noqa: F401

from acrom import artefacts as A, files as F, knowledge as K, main, projects as P, protection

HERE = {"origin": "http://localhost:3000"}


def put(space, path, text):
    F.save(F.space_dir("p1", space), path, text)
    return A.find("p1", space, path)


@pytest.fixture
def projet():
    P.save_projects({"pNew": [{"id": "p1", "name": "Orbite", "spaces": ["knowledge", "graphic"]}]})
    for k, n, t in (("knowledge", "Savoir du projet", "Knowledge"), ("graphic", "Design", "Design")):
        F.ensure_space({"project": "p1", "projectName": "Orbite", "space": k, "spaceName": n, "type": t})


def test_un_nouveau_projet_a_un_space_knowledge_et_plus_de_space_documentation_office():
    assert [s["type"] for s in P.SPACES] == ["Coding", "Design", "Knowledge"]


def test_la_creation_range_la_documentation_dans_le_space_knowledge(monkeypatch):
    monkeypatch.setattr(P, "_ask_one", lambda *a, **k: {
        "name": "Orbite", "blurb": "Rencontres", "brief": "# Objectif\nRapprocher", "stack": {"front": "Nuxt"},
        "docs": {"SPECIFICATIONS.md": "# Fonctions\nProfils", "DESIGN_SYSTEM.md": "# Charte\nViolet"},
        "api": [{"method": "GET", "path": "/api/profils", "description": "liste"}], "pages": [], "design": {}})
    P.create_project("p1", "Orbite", ["une app"], None)
    know = F.space_dir("p1", "knowledge")
    assert {"SPECIFICATIONS.md", "STACK.md"} <= {e["path"] for e in F.listing(know)}
    assert "Profils" in (know / "SPECIFICATIONS.md").read_text("utf-8")


def test_le_site_publie_les_notes_avec_les_valeurs_d_aujourd_hui(projet):
    put("graphic", "DESIGN_SYSTEM.md", "# Charte\nViolet #7B6EF6")
    put("knowledge", "Charte.md", "# Charte de marque\n\n{{graphic:DESIGN_SYSTEM.md}}")
    put("knowledge", "index.md", "# Orbite\nBienvenue")
    s = K.site("p1")
    by = {f["path"]: f["content"] for f in s["files"]}
    assert "Violet #7B6EF6" in by["Charte.md"] and "{{" not in by["Charte.md"]
    assert by["index.md"].startswith("# Orbite")
    assert '"title": "Orbite"' in by[".vitepress/config.mjs"] and "/Charte" in by[".vitepress/config.mjs"]
    assert s["pages"] == 2 and not s["broken"]


def test_ce_qui_est_protege_en_lecture_ne_part_jamais(projet):
    put("knowledge", "Public.md", "# Public\nOK")
    put("knowledge", "Contrat.md", "# Contrat\nconfidentiel")
    protection.set_("p1", "knowledge", True, False, "Contrat.md")
    s = K.site("p1")
    assert s["private"] == ["Contrat.md"]
    assert all("confidentiel" not in f["content"] and f["path"] != "Contrat.md" for f in s["files"])


def test_une_valeur_d_un_space_protege_n_est_pas_publiee_ni_inventee(projet):
    put("graphic", "DESIGN_SYSTEM.md", "# Charte\nsecret de marque")
    protection.set_("p1", "graphic", True, False)
    put("knowledge", "Charte.md", "# Charte\n\n{{graphic:DESIGN_SYSTEM.md}}")
    s = K.site("p1")
    page = next(f["content"] for f in s["files"] if f["path"] == "Charte.md")
    assert "secret de marque" not in page and "[non publié]" in page and "{{" not in page
    assert s["broken"] and "Charte.md" in s["broken"][0]


def test_un_secret_colle_dans_une_note_est_masque(projet):
    put("knowledge", "Deploiement.md", "# Déploiement\nAPI_TOKEN=abc123verysecret\nlancer npm start")
    page = next(f["content"] for f in K.site("p1")["files"] if f["path"] == "Deploiement.md")
    assert "abc123verysecret" not in page and "npm start" in page


def test_sans_space_knowledge_il_n_y_a_pas_de_site():
    with pytest.raises(LookupError):
        K.site("inconnu")


def test_la_route_donne_le_site(projet):
    put("knowledge", "index.md", "# Orbite")
    c = TestClient(main.app, base_url="http://localhost:3000")
    got = c.get("/api/ui/knowledge/site?project=p1", headers=HERE)
    assert got.status_code == 200 and got.json()["pages"] == 1
    assert c.get("/api/ui/knowledge/site?project=rien", headers=HERE).status_code == 404


# ---- les liens entre fichiers, comme dans Obsidian

from acrom import wiki  # noqa: E402


def test_un_lien_designe_un_fichier_par_son_nom_ou_son_titre(projet):
    put("knowledge", "Marque.md", "# Identité de marque\nVoir [[Public]] et [[identité DE marque|nous]]")
    put("knowledge", "Public.md", "# Le public\nRetour : [[marque]]")
    g = wiki.scan("p1", "knowledge")
    by = {n["path"]: n for n in g["nodes"]}
    assert by["Marque.md"]["out"] == ["Public.md"]       # « Public » : le nom du fichier ; son propre titre est ignoré
    assert by["Public.md"]["out"] == ["Marque.md"]       # « marque » : sans majuscule
    assert by["Public.md"]["back"] == ["Marque.md"] and by["Marque.md"]["back"] == ["Public.md"]
    assert {"from": "Marque.md", "to": "Public.md"} in g["edges"]


def test_un_lien_vers_rien_est_signale_jamais_invente(projet):
    put("knowledge", "A.md", "# A\n[[Inconnu]] [[Autre|texte]]")
    n = wiki.scan("p1", "knowledge")["nodes"][0]
    assert n["out"] == [] and n["broken"] == ["Inconnu", "Autre"]


def test_les_crochets_proteges_par_l_editeur_se_lisent_aussi(projet):
    put("knowledge", "A.md", "# A\n\\[\\[B\\]\\]")
    put("knowledge", "B.md", "# B")
    assert wiki.link_page("p1", "knowledge", "A.md")["out"] == [{"path": "B.md", "title": "B"}]
    assert wiki.link_page("p1", "knowledge", "B.md")["back"] == [{"path": "A.md", "title": "A"}]


def test_les_fichiers_proteges_en_lecture_sont_marques(projet):
    put("knowledge", "Secret.md", "# Secret")
    protection.set_("p1", "knowledge", True, False, "Secret.md")
    assert next(n for n in wiki.scan("p1", "knowledge")["nodes"] if n["path"] == "Secret.md")["private"] is True


def test_le_site_transforme_les_liens_en_liens_de_pages_et_ne_mene_pas_a_un_fichier_prive(projet):
    put("knowledge", "A.md", "# A\nVoir [[B]], [[Prive|le privé]] et [[Rien]]")
    put("knowledge", "B.md", "# B")
    put("knowledge", "Prive.md", "# Prive\nconfidentiel")
    protection.set_("p1", "knowledge", True, False, "Prive.md")
    page = next(f["content"] for f in K.site("p1")["files"] if f["path"] == "A.md")
    assert "[B](/B)" in page and "le privé" in page and "(/Prive)" not in page and "[[" not in page and "Rien" in page


def test_les_routes_des_liens(projet):
    put("knowledge", "A.md", "# A\n[[B]]")
    put("knowledge", "B.md", "# B")
    c = TestClient(main.app, base_url="http://localhost:3000")
    g = c.get("/api/ui/knowledge/graph?project=p1", headers=HERE).json()
    assert g["space"] == "knowledge" and g["edges"] == [{"from": "A.md", "to": "B.md"}]
    assert c.get("/api/ui/knowledge/links?project=p1&path=B.md", headers=HERE).json()["back"] == [{"path": "A.md", "title": "A"}]
    assert c.get("/api/ui/knowledge/links?project=p1&path=Z.md", headers=HERE).status_code == 404
    assert c.get("/api/ui/knowledge/graph?project=rien", headers=HERE).status_code == 404


# ---- le Space Knowledge se nourrit des autres Spaces (SIX collecte, THREE-Knowledge répond)

from acrom import db, human, protection  # noqa: E402


def _spaces(monkeypatch):
    known = {"p1": {"name": "Orbite", "blurb": "", "spaces": [
        {"key": "knowledge", "name": "Knowledge", "type": "Knowledge", "specs": ""},
        {"key": "graphic", "name": "Design", "type": "Design", "specs": ""},
        {"key": "coding", "name": "Coding", "type": "Coding", "specs": ""}]}}
    monkeypatch.setattr(P, "known_projects", lambda: known)
    monkeypatch.setattr(P, "project_name", lambda pid: known.get(pid, {}).get("name", ""))


def test_la_collecte_rassemble_harnais_historique_et_charte(projet, monkeypatch):
    _spaces(monkeypatch)
    put("graphic", "DESIGN_SYSTEM.md", "# Charte\nViolet #7B6EF6")
    put("coding", "openapi.json", '{"paths": {"/api/profils": {"get": {"summary": "liste"}}}}')
    db.create_mission("p1", "three", "THREE-Design", "Toi", "Dessiner la charte", verifier="Toi")
    out = K.collect("p1")
    know = F.space_dir("p1", "knowledge")
    assert {"Spaces/Design.md", "Spaces/Coding.md", "Historique.md", "Changelog.md", "Design/Charte-de-marque.md", "Interfaces/Contrat-d-interface.md"} <= set(out["written"])
    assert "{{graphic:DESIGN_SYSTEM.md}}" in (know / "Design/Charte-de-marque.md").read_text("utf-8")
    assert "/api/profils" in (know / "Interfaces/Contrat-d-interface.md").read_text("utf-8")
    assert "Dessiner la charte" in (know / "Historique.md").read_text("utf-8")


def test_la_collecte_est_tracee_et_sans_modele(projet, monkeypatch):
    _spaces(monkeypatch)
    out = K.collect("p1")
    levels = {m["agent_name"]: m for m in db.all_("select * from missions where project_id=?", "p1")}
    assert levels["SIX-Knowledge"]["level"] == "six" and levels["SIX-Knowledge"]["verifier"] == "THREE-Knowledge"  # l'exécutant ne se vérifie pas
    assert levels["THREE-Knowledge"]["level"] == "three" and levels["SIX-Knowledge"]["parent_id"] == out["mission"]
    assert levels["SIX-Knowledge"]["cost_usd"] == 0 and levels["SIX-Knowledge"]["tokens"] == 0
    art = A.find("p1", "knowledge", "Historique.md")
    assert art and not art["stable_version"]  # des brouillons : rien ne devient stable sans la personne


def test_un_space_protege_en_lecture_ne_se_retrouve_pas_dans_knowledge(projet, monkeypatch):
    _spaces(monkeypatch)
    put("graphic", "DESIGN_SYSTEM.md", "# Charte secrète")
    put("coding", "notes.md", "# Notes")
    db.create_mission("p1", "three", "THREE-Design", "Toi", "Mission du Design secret", verifier="Toi")
    protection.set_("p1", "graphic", True, False)
    out = K.collect("p1")
    assert "Spaces/Design.md" not in out["written"] and "Design/Charte-de-marque.md" not in out["written"]
    assert "Mission du Design secret" not in (F.space_dir("p1", "knowledge") / "Historique.md").read_text("utf-8")
    protection.clear("p1", "graphic")
    protection.set_("p1", "coding", True, False, "notes.md")  # un seul fichier protégé
    put("coding", "ok.md", "# Ok")
    K.collect("p1")
    page = (F.space_dir("p1", "knowledge") / "Spaces/Coding.md").read_text("utf-8")
    assert "ok.md" in page and "notes.md" not in page


def test_la_collecte_ne_reecrit_que_son_bloc(projet, monkeypatch):
    _spaces(monkeypatch)
    put("coding", "a.md", "# A")
    K.collect("p1")
    page = F.space_dir("p1", "knowledge") / "Spaces/Coding.md"
    page.write_text(page.read_text("utf-8") + "\nMa note à moi.\n", "utf-8")
    put("coding", "b.md", "# B")
    K.collect("p1")
    text = page.read_text("utf-8")
    assert "Ma note à moi." in text and "b.md" in text
    page.write_text("# Reprise à la main\n", "utf-8")  # plus de bloc automatique : la collecte n'y touche plus
    K.collect("p1")
    assert page.read_text("utf-8") == "# Reprise à la main\n"


def test_un_secret_dans_un_harnais_est_masque(projet, monkeypatch):
    _spaces(monkeypatch)
    put("coding", "a.md", "# A")
    a = A.find("p1", "coding", "a.md")
    A.set_fact(a["id"], "cle", "sk-abcdefghijklmnopqrstuvwxyz")
    A.confirm_fact(a["id"], "cle", "Toi")
    K.collect("p1")
    assert "sk-abcdefghijkl" not in (F.space_dir("p1", "knowledge") / "Spaces/Coding.md").read_text("utf-8")


def test_le_site_range_les_pages_par_rubrique(projet, monkeypatch):
    _spaces(monkeypatch)
    put("graphic", "DESIGN_SYSTEM.md", "# Charte\nViolet")
    K.collect("p1")
    cfg = next(f["content"] for f in K.site("p1")["files"] if f["path"] == ".vitepress/config.mjs")
    assert '"text": "Design"' in cfg and '"items"' in cfg and "/Design/Charte-de-marque" in cfg


def test_la_publication_vercel_met_le_site_en_ligne_et_garde_l_adresse(projet, monkeypatch):
    _spaces(monkeypatch)
    put("graphic", "DESIGN_SYSTEM.md", "# Charte\nViolet")
    sent = {}

    def fake(project, name, pages):
        sent.update(project=project, name=name, files=[p["path"] for p in pages])
        return {"name": "Site (Vercel)", "ok": True, "kind": "site", "detail": "en ligne", "url": "https://orbite-docs.vercel.app"}

    monkeypatch.setattr(human, "publish_docs", fake)
    out = K.publish("p1", "vercel")
    assert out["url"] == "https://orbite-docs.vercel.app" and ".vitepress/config.mjs" in sent["files"]
    assert K.published("p1")["url"] == "https://orbite-docs.vercel.app"
    assert db.one("select status from missions where task like 'Publier la documentation%'")["status"] == "done"


def test_la_publication_refusee_ne_garde_pas_d_adresse(projet, monkeypatch):
    _spaces(monkeypatch)
    put("graphic", "DESIGN_SYSTEM.md", "# Charte")
    monkeypatch.setattr(human, "publish_docs", lambda *a: {"name": "Site (Vercel)", "ok": False, "kind": "site", "detail": "refusé (403)"})
    assert K.publish("p1", "vercel")["ok"] is False
    assert K.published("p1") == {}


def test_les_routes_de_publication_viennent_de_la_page(projet, monkeypatch):
    _spaces(monkeypatch)
    monkeypatch.setattr(human, "publish_docs", lambda *a: {"name": "Site (Vercel)", "ok": True, "kind": "site", "detail": "en ligne", "url": "https://x.vercel.app"})
    c = TestClient(main.app, base_url="http://localhost:3000")
    assert c.post("/api/ui/knowledge/publish", json={"project": "p1"}).status_code == 403
    assert c.post("/api/ui/knowledge/publish", json={"project": "p1", "target": "vercel"}, headers=HERE).json()["url"] == "https://x.vercel.app"
    assert c.get("/api/ui/knowledge/published?project=p1", headers=HERE).json()["url"] == "https://x.vercel.app"
    assert c.post("/api/ui/knowledge/publish", json={"project": "rien"}, headers=HERE).status_code == 404


def test_five_se_confie_a_un_modele_et_six_n_en_a_pas(projet):
    c = TestClient(main.app, base_url="http://localhost:3000")
    assert c.post("/api/models/assign", json={"level": "five", "model": None}).status_code == 200
    assert c.post("/api/models/assign", json={"level": "six", "model": None}).status_code == 400


def test_la_collecte_part_seule_quand_un_space_finit_un_travail(projet, monkeypatch):
    _spaces(monkeypatch)
    m = db.create_mission("p1", "three", "THREE-Design", "Toi", "Dessiner la charte", verifier="Toi")
    assert not (F.space_dir("p1", "knowledge") / "Historique.md").exists()
    db.set_mission(m, status="done", ended_at=db.now())
    assert "Dessiner la charte" in (F.space_dir("p1", "knowledge") / "Historique.md").read_text("utf-8")


def test_un_fichier_qui_passe_en_stable_entre_seul_dans_le_changelog(projet, monkeypatch):
    _spaces(monkeypatch)
    put("graphic", "DESIGN_SYSTEM.md", "# Charte")
    A.promote(A.find("p1", "graphic", "DESIGN_SYSTEM.md")["id"])
    assert "DESIGN_SYSTEM.md est passé en stable" in (F.space_dir("p1", "knowledge") / "Changelog.md").read_text("utf-8")


def test_rien_de_nouveau_ne_cree_aucune_mission(projet, monkeypatch):
    _spaces(monkeypatch)
    K.collect("p1")
    n = len(db.all_("select id from missions where project_id=?", "p1"))
    assert K.collect("p1")["written"] == []
    assert len(db.all_("select id from missions where project_id=?", "p1")) == n


def test_les_liens_de_reseaux_et_les_stats_viennent_des_spaces_communication(projet, monkeypatch):
    known = {"p1": {"name": "Orbite", "blurb": "", "spaces": [
        {"key": "knowledge", "name": "Knowledge", "type": "Knowledge", "specs": ""},
        {"key": "communication", "name": "Communication", "type": "Communication", "specs": ""}]}}
    monkeypatch.setattr(P, "known_projects", lambda: known)
    put("communication", "reseaux.md", "# Réseaux")
    a = A.find("p1", "communication", "reseaux.md")
    A.set_fact(a["id"], "instagram", "https://instagram.com/orbite")
    A.confirm_fact(a["id"], "instagram", "Toi")
    K.collect("p1")
    page = (F.space_dir("p1", "knowledge") / "Réseaux et stats/Communication.md").read_text("utf-8")
    assert "https://instagram.com/orbite" in page


# ---- l'adresse d'Acrom : la documentation servie en lecture seule


def _publie(monkeypatch):
    _spaces(monkeypatch)
    put("knowledge", "Marque.md", "# Marque\nVoir [[Public]] <script>alert(1)</script> [clic](javascript:alert(1))")
    put("knowledge", "Public.md", "# Public\nBonjour")
    put("knowledge", "Secret.md", "# Secret\nnon")
    protection.set_("p1", "knowledge", True, False, "Secret.md")
    return K.publish("p1", "acrom")["token"]


def test_l_adresse_d_acrom_sert_les_pages_publiees(projet, monkeypatch):
    token = _publie(monkeypatch)
    c = TestClient(main.app, base_url="http://localhost:3000")
    page = c.get(f"/docs/{token}/Marque")
    assert page.status_code == 200 and "Marque" in page.text
    assert 'href="Public"' in page.text  # le lien de page est relatif : il marche derrière n'importe quel préfixe
    assert "default-src 'none'" in page.headers["content-security-policy"] and page.headers["x-robots-tag"] == "noindex"
    assert c.get(f"/docs/{token}/").status_code == 200
    assert "Marque" in c.get(f"/docs/{token}/").text  # le menu


def test_l_adresse_d_acrom_n_execute_rien_et_ne_montre_pas_le_protege(projet, monkeypatch):
    token = _publie(monkeypatch)
    c = TestClient(main.app, base_url="http://localhost:3000")
    html = c.get(f"/docs/{token}/Marque").text
    assert "<script>alert" not in html and 'href="javascript:' not in html
    assert c.get(f"/docs/{token}/Secret").status_code == 404
    assert "Secret" not in html


def test_un_jeton_inconnu_ou_un_chemin_pirate_ne_donnent_rien(projet, monkeypatch):
    token = _publie(monkeypatch)
    c = TestClient(main.app, base_url="http://localhost:3000")
    assert c.get("/docs/inconnuinconnuinconnu/Marque").status_code == 404
    assert c.get("/docs/court/Marque").status_code == 404
    for bad in ("../../etc/passwd", "..%2f..%2fSPACE", "Marque.md", ".vitepress/config.mjs"):
        assert c.get(f"/docs/{token}/{bad}").status_code == 404
    assert c.delete(f"/docs/{token}/Marque").status_code == 405


def test_republier_garde_la_meme_adresse(projet, monkeypatch):
    token = _publie(monkeypatch)
    assert K.publish("p1", "acrom")["token"] == token
    assert K.published("p1")["token"] == token


def test_la_route_publie_vers_l_adresse_d_acrom_par_defaut(projet, monkeypatch):
    _spaces(monkeypatch)
    put("knowledge", "A.md", "# A")
    c = TestClient(main.app, base_url="http://localhost:3000")
    out = c.post("/api/ui/knowledge/publish", json={"project": "p1"}, headers=HERE).json()
    assert out["ok"] and out["token"] and c.get(f"/docs/{out['token']}/A").status_code == 200
    assert c.post("/api/ui/knowledge/publish", json={"project": "p1", "target": "ailleurs"}, headers=HERE).status_code == 400


def _files(project="p1"):
    return {f["path"]: f["content"] for f in K.site(project)["files"]}


def test_proteger_un_space_apres_sa_collecte_retire_ses_pages(projet, monkeypatch):
    _spaces(monkeypatch)
    put("graphic", "DESIGN_SYSTEM.md", "# Charte secrète")
    db.create_mission("p1", "three", "THREE-Design", "Toi", "Mission du Design secret", verifier="Toi")
    K.collect("p1")
    kn = F.space_dir("p1", "knowledge")
    assert (kn / "Spaces/Design.md").exists() and "Mission du Design secret" in (kn / "Historique.md").read_text("utf-8")
    protection.set_("p1", "graphic", True, False)  # la protection lance seule la mise à jour
    assert not (kn / "Spaces/Design.md").exists() and not (kn / "Design/Charte-de-marque.md").exists()
    assert "Mission du Design secret" not in (kn / "Historique.md").read_text("utf-8")
    files = _files()
    assert "Spaces/Design.md" not in files and "Design/Charte-de-marque.md" not in files
    assert "Mission du Design secret" not in "".join(files.values())
    assert "Spaces/Coding.md" in files  # les autres restent


def test_une_page_reprise_a_la_main_d_un_space_protege_n_est_pas_publiee(projet, monkeypatch):
    _spaces(monkeypatch)
    put("graphic", "DESIGN_SYSTEM.md", "# Charte")
    K.collect("p1")
    kn = F.space_dir("p1", "knowledge")
    (kn / "Spaces/Design.md").write_text("# Design\n\nMes notes à moi\n", "utf-8")  # plus de bloc automatique
    protection.set_("p1", "graphic", True, False)
    assert (kn / "Spaces/Design.md").exists()  # ce que la personne a écrit n'est pas effacé
    assert "Spaces/Design.md" not in _files()  # mais ça ne sort pas


def test_le_texte_ecrit_a_la_main_sous_le_bloc_reste_quand_la_page_est_retiree(projet, monkeypatch):
    _spaces(monkeypatch)
    put("graphic", "DESIGN_SYSTEM.md", "# Charte")
    K.collect("p1")
    kn = F.space_dir("p1", "knowledge")
    page = kn / "Spaces/Design.md"
    page.write_text(page.read_text("utf-8") + "\nMon commentaire\n", "utf-8")
    protection.set_("p1", "graphic", True, False)
    assert page.exists() and "Mon commentaire" in page.read_text("utf-8") and K.START not in page.read_text("utf-8")
    assert "Spaces/Design.md" not in _files()


def test_proteger_un_seul_fichier_le_sort_de_la_page_du_harnais(projet, monkeypatch):
    _spaces(monkeypatch)
    put("coding", "notes.md", "# Notes")
    put("coding", "ok.md", "# Ok")
    K.collect("p1")
    kn = F.space_dir("p1", "knowledge")
    assert "notes.md" in (kn / "Spaces/Coding.md").read_text("utf-8")
    protection.set_("p1", "coding", True, False, "notes.md")
    assert "notes.md" not in (kn / "Spaces/Coding.md").read_text("utf-8")
