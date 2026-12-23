"""Tartaros : les tests d'intégration demandent un serveur OpenSandbox (ADES_SANDBOX_KEY), sinon ils sont ignorés."""

import io
import os
import tarfile
import time

import pytest

from acrom import human, tartaros

needs_server = pytest.mark.skipif(not os.environ.get("ADES_SANDBOX_KEY"), reason="pas de serveur OpenSandbox")


def test_les_secrets_et_les_liens_restent_dehors(tmp_path):
    (tmp_path / "a.py").write_text("x")
    (tmp_path / ".env").write_text("CLE=1")
    (tmp_path / "cle.pem").write_text("k")
    (tmp_path / "lien").symlink_to("/etc/passwd")
    assert list(tartaros.snapshot(tmp_path)) == ["a.py"]


def test_une_archive_hostile_est_filtree():
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w:gz") as tar:
        for name in ("../dehors", "/etc/x", ".env", ".git/config", "ok.txt"):
            tar.addfile(tarfile.TarInfo(name), io.BytesIO(b""))
        link = tarfile.TarInfo("lien")
        link.type, link.linkname = tarfile.SYMTYPE, "/etc/passwd"
        tar.addfile(link)
    assert list(tartaros.unpack(out.getvalue())) == ["ok.txt"]


@needs_server
def test_les_resultats_reviennent_sans_toucher_au_space(tmp_path):
    (tmp_path / "a.txt").write_text("un")
    (tmp_path / "b.txt").write_text("deux")
    r = tartaros.run(tmp_path, "echo salut; echo ici > c.txt; rm b.txt; exit 3")
    assert (r.code, r.stdout) == (3, "salut\n")
    assert r.changed == {"c.txt": b"ici\n"} and r.deleted == ["b.txt"]
    assert (tmp_path / "b.txt").exists() and not (tmp_path / "c.txt").exists()


@needs_server
def test_ni_root_ni_variables_du_serveur(tmp_path, monkeypatch):
    monkeypatch.setenv("ANTHROPIC_API_KEY", "factice-a-ne-pas-voir")
    r = tartaros.run(tmp_path, "id -u; env")
    assert r.stdout.splitlines()[0] == "1000"
    assert "factice-a-ne-pas-voir" not in r.stdout and os.environ["ADES_SANDBOX_KEY"] not in r.stdout


_JOIN = "python -c \"import urllib.request as u; u.urlopen('https://pypi.org/simple/pip/', timeout=10); print('joint')\""
_IP = "python -c \"import socket; socket.create_connection(('1.1.1.1', 443), 5); print('joint')\""


@needs_server
def test_reseau_ferme_par_defaut(tmp_path):
    assert tartaros.run(tmp_path, _JOIN).code != 0
    assert tartaros.run(tmp_path, _IP).code != 0


@needs_server
def test_reseau_ouvert_au_seul_domaine_cite(tmp_path):
    assert tartaros.run(tmp_path, _JOIN, allow=("pypi.org",)).stdout == "joint\n"
    assert tartaros.run(tmp_path, _IP, allow=("pypi.org",)).code != 0


@needs_server
def test_delai_et_memoire_bornes(tmp_path):
    assert tartaros.run(tmp_path, "sleep 60", timeout=3).code != 0
    assert tartaros.run(tmp_path, "python -c 'x = bytearray(600*1024*1024)'", memory="256Mi").code != 0


def _attendre(human, key, root, secondes=90):
    fin = time.time() + secondes
    while human.term_state(key, root)["running"]:
        assert time.time() < fin, "la commande ne finit pas"
        time.sleep(0.2)
    return human.term_state(key, root)["output"]


def test_le_report_refuse_les_liens_et_les_conflits(tmp_path):
    root, dehors = tmp_path / "space", tmp_path / "dehors"
    root.mkdir()
    dehors.mkdir()
    (root / "lien").symlink_to(dehors)
    (root / "a.txt").write_text("modifié par la personne")
    result = tartaros.Result(0, "", "", changed={"lien/x": b"1", "a.txt": b"2", "d/neuf": b"3"}, before={"a.txt": b"ancien"})
    assert sorted(tartaros.apply(root, result)) == ["a.txt", "lien/x"]
    assert not (dehors / "x").exists() and (root / "d" / "neuf").read_bytes() == b"3"


def test_sans_serveur_pas_de_repli_sur_la_machine(tmp_path, monkeypatch):
    monkeypatch.setenv("ADES_SANDBOX_KEY", "factice")
    monkeypatch.setenv("ADES_SANDBOX_URL", "127.0.0.1:1")
    human.term_exec("absent", tmp_path, "echo x > sur-la-machine")
    assert "Sandbox Tartaros" in _attendre(human, "absent", tmp_path)
    assert not (tmp_path / "sur-la-machine").exists()


@needs_server
def test_le_terminal_passe_par_la_sandbox(tmp_path):
    (tmp_path / "sous").mkdir()
    (tmp_path / "go.sh").write_text("#!/bin/sh\necho lance\n")
    (tmp_path / "go.sh").chmod(0o755)
    human.term_exec("t", tmp_path, "cd sous")
    human.term_exec("t", tmp_path, "../go.sh; echo ici > f.txt; mkdir vide; id -u")
    output = _attendre(human, "t", tmp_path)
    assert "[sandbox Tartaros]" in output and "lance" in output and "1000" in output
    assert (tmp_path / "sous" / "f.txt").read_text() == "ici\n" and (tmp_path / "sous" / "vide").is_dir()


@needs_server
def test_le_bouton_arreter_detruit_la_sandbox(tmp_path):
    human.term_exec("s", tmp_path, "echo debut; touch trace; sleep 120")
    fin = time.time() + 90
    while "[sandbox Tartaros]\ndebut" not in human.term_state("s", tmp_path)["output"]:
        assert time.time() < fin, "pas de sortie en direct"
        time.sleep(0.2)
    human.term_stop("s")
    assert "Arrêté" in _attendre(human, "s", tmp_path, 30)
    assert not (tmp_path / "trace").exists()


@needs_server
def test_arreter_pendant_la_creation_ne_laisse_pas_de_sandbox(tmp_path):
    from opensandbox import SandboxManagerSync
    from opensandbox.config import ConnectionConfigSync
    from opensandbox.models.sandboxes import SandboxFilter

    human.term_exec("c", tmp_path, "sleep 120")
    time.sleep(0.05)
    human.term_stop("c")
    assert "Arrêté" in _attendre(human, "c", tmp_path, 60)
    config = ConnectionConfigSync(domain=os.environ.get("ADES_SANDBOX_URL", "127.0.0.1:8080"), api_key=os.environ["ADES_SANDBOX_KEY"])
    found = SandboxManagerSync.create(config).list_sandbox_infos(SandboxFilter())
    assert [s for s in found.sandbox_infos if s.status.state.lower() == "running"] == []
