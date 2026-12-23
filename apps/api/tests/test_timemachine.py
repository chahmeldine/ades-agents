"""La machine à remonter le temps : points du Projet et d'un Space, restauration qui se défait elle-même, aucun secret copié."""
import re
import time
import zipfile

import pytest
from fastapi.testclient import TestClient

from test_orchestrator import CTX, sandbox  # noqa: F401

from acrom import artefacts as A, db, files as F, main, timemachine as T

HERE = {"origin": "http://localhost:3000"}


def put(space, path, text):
    F.save(F.space_dir("p1", space), path, text)


def read(space, path):
    return F.inside(F.space_dir("p1", space), path).read_text("utf-8")


def test_restaurer_remet_les_fichiers_et_les_facts_du_projet():
    put("write", "charte.md", "violet")
    a = A.find("p1", "write", "charte.md")
    A.set_fact(a["id"], "couleur", "violet")
    point = T.take("p1", "avant la refonte")
    put("write", "charte.md", "rouge")
    put("code", "page.html", "<p>neuf</p>")
    A.set_fact(A.find("p1", "write", "charte.md")["id"], "couleur", "rouge")
    r = T.restore("p1", point["id"], "Toi", project_name="Orbite")
    assert read("write", "charte.md") == "violet"
    assert not F.inside(F.space_dir("p1", "code"), "page.html").exists()  # ce qui n'existait pas encore disparaît
    assert next(f for f in A.facts(A.find("p1", "write", "charte.md")["id"]) if f["name"] == "couleur")["value"] == "violet"
    m = db.one("select * from missions where id=?", r["mission"])
    assert (m["level"], m["agent_name"], m["status"]) == ("two", "TWO-Orbite", "done")


def test_une_restauration_se_defait_elle_meme():
    put("write", "a.md", "un")
    point = T.take("p1", "un")
    put("write", "a.md", "deux")
    r = T.restore("p1", point["id"], "Toi")
    assert read("write", "a.md") == "un"
    T.restore("p1", r["before"], "Toi")  # le point « avant restauration » ramène l'état d'avant
    assert read("write", "a.md") == "deux"
    assert {s["kind"] for s in T.listing("p1")} >= {"manuel", "avant-restauration"}


def test_un_space_se_restaure_seul_sans_toucher_au_reste():
    put("write", "a.md", "un")
    put("code", "b.md", "un")
    point = T.take("p1", "un", space="write")
    put("write", "a.md", "deux")
    put("code", "b.md", "deux")
    r = T.restore("p1", point["id"], "Toi", space="write")
    assert (read("write", "a.md"), read("code", "b.md")) == ("un", "deux")
    assert db.one("select level,agent_name from missions where id=?", r["mission"])["level"] == "three"
    with pytest.raises(ValueError, match="qu'un Space"):
        T.restore("p1", point["id"], "Toi")  # un point de Space ne remet pas tout le Projet


def test_aucun_secret_n_entre_dans_un_point():
    put("write", "ok.md", "public")
    folder = F.space_dir("p1", "write")
    (folder / ".env").write_text("CLE=valeur-secrete")
    (folder / "id_rsa").write_text("clef privée")
    (folder / "x.pem").write_text("clef")
    point = T.take("p1", "test")
    with zipfile.ZipFile(T._folder("p1") / f"{point['id']}.zip") as z:
        names = z.namelist()
        assert "files/write/ok.md" in names and not [n for n in names if re.search(r"\.env|id_rsa|\.pem", n)]
        assert "valeur-secrete" not in z.read("state.json").decode()
    put("write", "ok.md", "changé")
    T.restore("p1", point["id"], "Toi")
    assert (folder / ".env").read_text() == "CLE=valeur-secrete"  # le secret n'est ni copié ni écrasé


def test_un_point_regulier_par_semaine_configurable(monkeypatch):
    put("write", "a.md", "x")
    assert T.ensure_regular("p1")["kind"] == "régulier"
    assert T.ensure_regular("p1") is None  # déjà un point cette semaine
    monkeypatch.setenv("ACROM_SNAPSHOT_DAYS", "0")
    assert not T.due("p1")
    monkeypatch.setenv("ACROM_SNAPSHOT_DAYS", "0.00000001")
    time.sleep(0.02)
    assert T.due("p1")


def test_routes_reservees_a_la_page():
    web = TestClient(main.app, base_url="http://localhost:3000")
    put("write", "a.md", "x")
    assert web.post("/api/ui/snapshots", json={"project": "p1"}).status_code == 403
    p = web.post("/api/ui/snapshots", json={"project": "p1", "cause": "avant le lancement"}, headers=HERE)
    assert p.status_code == 200
    assert web.get("/api/ui/snapshots", params={"project": "p1"}).json()[0]["cause"] == "avant le lancement"
    assert web.post("/api/ui/restore", json={"project": "p1", "id": p.json()["id"]}).status_code == 403
    assert web.post("/api/ui/restore", json={"project": "p1", "id": p.json()["id"]}, headers=HERE).status_code == 200
