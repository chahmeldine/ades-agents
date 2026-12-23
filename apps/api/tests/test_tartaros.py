"""Tartaros : les tests d'intégration demandent un serveur OpenSandbox (ADES_SANDBOX_KEY), sinon ils sont ignorés."""

import io
import os
import tarfile

import pytest

from acrom import tartaros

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
