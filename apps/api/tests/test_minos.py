"""Minos : un verdict à trois valeurs, des preuves qui ne se réécrivent pas, et rien ne part en ligne sans validation."""
import json
import sqlite3
import subprocess

import pytest

from test_orchestrator import CTX, OK, final, prompts, sandbox, tool  # noqa: F401

from acrom import agents, artefacts as A, db, files as F, human, protection as P

WRITE = CTX["spaces"][0]
DO = [tool("delegate_fourth", task="Écris a.md", expected=["a.md"]), tool("write_file", path="a.md", content="bonjour"), final("fait")]


def mission(prompts, *answers):
    prompts.queue.extend(answers)
    agents.run_space_mission(CTX, P.annotate("p1", [dict(WRITE)])[0], CTX["key"], "Écris a.md", "Toi", [])
    return db.all_("select * from missions where level='three' and project_id='p1' order by rowid desc")[0]


def reviews(m):
    return db.all_("select * from reviews where mission=? order by id", m["id"])


def test_un_verdict_illisible_est_inconclusif_et_ne_relance_pas_la_production(prompts):
    m = mission(prompts, *DO, final("je ne sais pas"))
    assert m["status"] == "asking"
    assert [r["verdict"] for r in reviews(m)] == ["INCONCLUSIVE"]
    assert not prompts.queue
    assert A.find("p1", "write", "a.md")["stable_version"] is None


def test_chaque_tentative_garde_sa_preuve_et_ne_se_reecrit_pas(prompts):
    refus = final('{"ok": false, "reason": "incomplet"}')
    m = mission(prompts, *DO, refus, *DO[1:], OK)
    got = reviews(m)
    assert [r["verdict"] for r in got] == ["FAIL", "PASS"]
    assert json.loads(got[1]["files"])["a.md"]
    with pytest.raises(sqlite3.IntegrityError):
        db.run("update reviews set verdict='PASS' where id=?", got[0]["id"])
    with pytest.raises(sqlite3.IntegrityError):
        db.run("delete from reviews where id=?", got[0]["id"])


def test_une_mission_avec_un_fichier_retenu_attend_la_personne(prompts):
    F.save(F.space_dir("p1", "write"), "a.md", "avant")
    P.set_("p1", "write", read=False, write=False)
    P.set_("p1", "write", read=False, write=True, path="a.md")
    m = mission(prompts, *DO, OK)
    assert m["status"] == "waiting"


def coding(path, text, approve):
    F.save(F.space_dir("p1", "code"), path, text)
    if approve:
        A.promote(A.find("p1", "code", path)["id"])


def test_la_publication_refuse_un_brouillon(sandbox):
    coding("index.html", "v1", approve=False)
    with pytest.raises(ValueError, match="index.html"):
        human.approved_files("p1", "code")


def test_la_publication_refuse_ce_qui_a_change_depuis_la_validation(sandbox):
    coding("index.html", "v1", approve=True)
    assert human.approved_files("p1", "code")["index.html"] == b"v1"
    (F.space_dir("p1", "code") / "index.html").write_text("modifié hors validation", "utf-8")
    with pytest.raises(ValueError, match="index.html"):
        human.approved_files("p1", "code")


def git(*a):
    return subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout


def test_le_push_ajoute_a_l_historique_distant_sans_le_forcer(tmp_path):
    remote = str(tmp_path / "remote.git")
    git("init", "-q", "--bare", "-b", "main", remote)
    for text in ("un", "deux"):
        folder = tmp_path / text
        folder.mkdir()
        (folder / "a.txt").write_text(text, "utf-8")
        human.push_on_top(folder, f"file://{remote}")  # par le protocole, comme GitHub : le clone est superficiel
    assert git("-C", remote, "show", "main:a.txt") == "deux"
    assert git("-C", remote, "rev-list", "--count", "main").strip() == "2"
