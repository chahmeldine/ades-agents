"""Les routes, telles que l'interface les appelle."""
import io
import zipfile

import pytest
from fastapi.testclient import TestClient

from acrom import artefacts as A
from acrom import main, rag, vault
from acrom.projects import merge

HERE = {"origin": "http://localhost:3000"}
Q = {"project": "p1", "space": "write"}


@pytest.fixture(autouse=True)
def sandbox(tmp_path, monkeypatch):
    monkeypatch.setenv("ACROM_DATA", str(tmp_path / "data"))
    monkeypatch.setenv("ACROM_WORKSPACE", str(tmp_path / "projets"))
    monkeypatch.delenv("ACROM_GATE", raising=False)
    monkeypatch.setattr(vault, "_vault", vault.LocalVault())


@pytest.fixture
def web():
    with TestClient(main.app, base_url="http://localhost:3000") as c:
        c.post("/api/ui/space", json={"project": "p1", "projectName": "Orbite", "space": "write", "spaceName": "Docs", "type": "Administratif", "specs": "Ton simple"}).raise_for_status()
        yield c


def write(web, path, content):
    web.post("/api/ui/write", params=Q, json={"path": path, "content": content}).raise_for_status()


def artefact(web, path):
    return web.get("/api/ui/artefact", params={**Q, "path": path}).json()


def act(web, **body):
    return web.post("/api/ui/artefact", params=Q, json=body, headers=HERE)


def test_un_space_est_un_dossier(web, tmp_path):
    write(web, "offre.md", "bonjour")
    assert (tmp_path / "projets" / "Orbite" / "Docs" / "offre.md").read_text("utf-8") == "bonjour"
    assert "Ton simple" in (tmp_path / "projets" / "Orbite" / "Docs" / "SPACE.md").read_text("utf-8")
    assert {e["path"] for e in web.get("/api/ui/files", params=Q).json()} == {"SPACE.md", "offre.md"}


def test_versions_validation_restauration(web):
    write(web, "offre.md", "v1")
    assert artefact(web, "offre.md")["stable"] is False
    assert act(web, path="offre.md", action="stable").status_code == 200
    write(web, "offre.md", "v2")
    a = artefact(web, "offre.md")
    assert (a["version"], a["stable_version"], a["stable"]) == (2, 1, False)
    assert act(web, path="offre.md", action="restore", version=1).status_code == 200
    a = artefact(web, "offre.md")
    assert a["versions"][0]["author"] == "Toi (restauration)"
    assert web.get("/api/ui/text", params={**Q, "path": "offre.md"}).json()["text"] == "v1"


def test_les_frappes_rapprochees_font_une_version(web):
    for text in ("a", "ab", "abc", "abcd"):
        write(web, "note.md", text)
    assert artefact(web, "note.md")["version"] == 2


def test_renommer_garde_l_identite(web):
    write(web, "offre.md", "v1")
    before = artefact(web, "offre.md")["id"]
    web.post("/api/ui/move", params=Q, json={"from": "offre.md", "to": "clients/offre.md"}).raise_for_status()
    assert artefact(web, "clients/offre.md")["id"] == before


def test_fact_humain_protege_des_agents(web):
    write(web, "offre.md", "v1")
    assert act(web, path="offre.md", action="fact", name="siren", value="123").status_code == 200
    aid = artefact(web, "offre.md")["id"]
    with A.acting("FOURTH-Producteur"), pytest.raises(ValueError, match="fixé à la main"):
        A.set_fact(aid, "siren", "999")
    assert artefact(web, "offre.md")["facts"][0]["value"] == "123"


def test_liens_vivant_et_fige(web):
    write(web, "offre.md", "v1")
    target = artefact(web, "offre.md")["id"]
    lid = A.link("p1", "graphic", target, "figé")
    assert A.used_by(target)[0]["version"] == 1
    assert A.link("p1", "graphic", target, "vivant") == lid
    assert A.used_by(target)[0]["version"] is None
    with pytest.raises(ValueError, match="dans ce projet"):
        A.link("p2", "graphic", target, "vivant")


def test_valider_exige_la_page_d_acrom(web):
    write(web, "offre.md", "v1")
    r = web.post("/api/ui/artefact", params=Q, json={"path": "offre.md", "action": "stable"})
    assert r.status_code == 403


def test_origine_et_hote_etrangers_refuses(web):
    assert web.post("/api/ui/write", params=Q, json={"path": "x.md", "content": "x"}, headers={"origin": "https://pirate.example"}).status_code == 403
    assert web.get("/api/ui/files", params=Q, headers={"host": "pirate.example"}).status_code == 403


def test_porte_fermee_sans_le_secret(web, monkeypatch):
    monkeypatch.setenv("ACROM_GATE", "bon")
    assert web.get("/api/ui/projects").status_code == 403
    assert web.get("/api/ui/projects", headers={"x-acrom-gate": "bon"}).status_code == 200


@pytest.mark.parametrize("path", ["../dehors.md", "a/../../dehors.md", ".env", "sous/.git/config", "C:/Windows/win.ini"])
def test_chemins_hors_du_space_refuses(web, path):
    r = web.post("/api/ui/write", params=Q, json={"path": path, "content": "x"})
    assert r.status_code == 400


def test_terminal_reserve_a_la_page(web):
    assert web.post("/api/ui/term", params=Q, json={"command": "echo non"}, headers=HERE).status_code == 403


def test_corbeille(web, tmp_path):
    write(web, "offre.md", "v1")
    web.post("/api/ui/trash", params=Q, json={"path": "offre.md"}).raise_for_status()
    assert [p.read_text("utf-8") for p in (tmp_path / "projets" / ".corbeille").rglob("offre.md")] == ["v1"]


def test_depot_de_fichiers_et_zip(web):
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w") as z:
        z.writestr("site/index.html", "<p>ok</p>")
        z.writestr("site/.env", "X=1")
    r = web.post("/api/ui/upload", params={**Q, "unzip": "1"}, files=[("files", ("lot.zip", buf.getvalue()))])
    assert r.json() == {"added": ["imports/lot"], "skipped": 1}
    r = web.post("/api/ui/upload", params={**Q, "dir": "recu"}, data={"paths": '["a/b.txt"]'}, files=[("files", ("b.txt", b"salut"))])
    assert r.json() == {"added": ["recu/a/b.txt"], "skipped": 0}


def test_excel_aller_retour(web):
    sheets = [{"name": "Ventes", "rows": [["mois", "total"], ["mai", "1200"], ["=1+1", "3.5"]]}]
    web.post("/api/ui/table", params=Q, json={"path": "ventes.xlsx", "sheets": sheets}).raise_for_status()
    assert web.get("/api/ui/table", params={**Q, "path": "ventes.xlsx"}).json() == {"sheets": sheets}


def test_word_aller_retour(web):
    web.post("/api/ui/docx", params=Q, json={"path": "lettre.docx", "html": "<h1>Bonjour</h1><p>Voici l'offre.</p>"}).raise_for_status()
    assert "Voici l'offre." in web.get("/api/ui/html", params={**Q, "path": "lettre.docx"}).json()["html"]


def test_apercu_en_bac_a_sable(web):
    write(web, "site/index.html", "<script>1</script>")
    r = web.get("/api/ui/preview/p1/write/site/index.html")
    assert r.headers["content-security-policy"].startswith("sandbox") and r.headers["content-type"].startswith("text/html")
    assert web.get("/api/ui/raw", params={**Q, "path": "site/index.html"}).headers["content-type"].startswith("text/plain")


def test_vault_ne_rend_que_les_noms(web, tmp_path):
    assert web.post("/api/vault", json={"key": "OPENAI_API_KEY", "value": "valeur-de-test"}, headers=HERE).status_code == 200
    r = web.get("/api/vault")
    assert r.json() == {"name": "coffre local chiffré", "keys": ["OPENAI_API_KEY"], "projects": {}}
    assert b"valeur-de-test" not in (tmp_path / "data" / "vault.enc").read_bytes()
    assert vault.server_secret("OPENAI_API_KEY") == "valeur-de-test"


def test_fusion_a_deux_personnes():
    base = {"p": [{"id": 1, "name": "A"}]}
    mine = {"p": [{"id": 1, "name": "A"}, {"id": 2, "name": "B"}]}
    theirs = {"p": [{"id": 1, "name": "A renommé"}, {"id": 3, "name": "C"}]}
    assert merge(base, mine, theirs) == {"p": [{"id": 1, "name": "A renommé"}, {"id": 3, "name": "C"}, {"id": 2, "name": "B"}]}


def test_recherche_fusion_le_valide_remonte():
    a, b = {"space": "w", "path": "a.md", "text": "a"}, {"space": "w", "path": "b.md", "text": "b"}
    assert [h["path"] for h in rag.fuse([[a, b]], lambda s, p: p == "b.md")] == ["b.md", "a.md"]
    assert all(len(c) <= 1300 for c in rag.chunks("mot " * 3000))


def test_une_cle_de_projet_passe_avant_celle_du_compte(web):
    for body in ({"key": "VERCEL_API_TOKEN", "value": "du-compte"}, {"key": "VERCEL_API_TOKEN", "value": "du-projet", "project": "p1"}):
        assert web.post("/api/vault", json=body, headers=HERE).status_code == 200
    r = web.get("/api/vault")
    assert r.json() == {"name": "coffre local chiffré", "keys": ["VERCEL_API_TOKEN"], "projects": {"p1": ["VERCEL_API_TOKEN"]}}
    assert "du-projet" not in r.text and "du-compte" not in r.text
    assert vault.server_secret("VERCEL_API_TOKEN") == "du-compte"
    with vault.scoped("p1"):
        assert vault.server_secret("VERCEL_API_TOKEN") == "du-projet"
    with vault.scoped("p2"):
        assert vault.server_secret("VERCEL_API_TOKEN") == "du-compte"


def test_openbao_vault_range_par_espace_et_projet(monkeypatch):
    """Le pilote OpenBao lit et écrit dans l'espace de la personne, un secret KV v2 par projet, sans jamais lister de valeur."""
    from acrom import vault as V

    store: dict[str, dict] = {}
    calls: list[tuple[str, str]] = []

    class R:
        def __init__(self, status, body=None):
            self.status_code, self._b = status, body or {}

        def json(self):
            return self._b

    def fake(method, url, headers=None, json=None, params=None, timeout=0):
        path = url.split("/v1/", 1)[1]
        calls.append((method, path))
        assert headers["x-vault-token"] == "t"
        if path == "auth/token/renew-self":
            return R(200)
        if path.startswith("acrom/metadata/espace/projet"):
            ks = sorted({k.split("/")[4] + "/" for k in store if k.startswith("acrom/data/espace/projet/")})
            return R(200, {"data": {"keys": ks}}) if ks else R(404)
        if method == "GET":
            return R(200, {"data": {"data": store[path]}}) if path in store else R(404)
        if method == "PATCH":
            if path not in store:
                return R(404)
            store[path].update(json["data"])
            return R(200)
        store[path] = dict(json["data"])
        return R(200)

    monkeypatch.setattr(V.httpx, "request", fake)
    monkeypatch.setattr(V.httpx, "post", lambda url, **kw: fake("POST", url, **kw))
    v = V.OpenBaoVault("http://bao:8200", "t", "acrom", "espace")
    v.put("A", "1")
    v.put("B", "2", "p1")
    v.put("C", "3", "p1")
    assert v.list_keys() == ["A"] and v.list_keys("p1") == ["B", "C"] and v.get("C", "p1") == "3"
    assert v.projects() == ["p1"] and v.list_keys("absent") == []
    assert all(p.startswith(("acrom/data/espace/", "acrom/metadata/espace", "auth/token")) for _, p in calls)
