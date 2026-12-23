"""La voix : le modèle de reconnaissance est celui que l'administrateur a choisi ; le son ne va nulle part ailleurs."""
import json
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer

import pytest
from fastapi.testclient import TestClient

from acrom import main, voice

HERE = {"origin": "http://localhost:3000"}
SEEN: list[dict] = []


class Whisper(BaseHTTPRequestHandler):
    def do_POST(self):
        body = self.rfile.read(int(self.headers["content-length"]))
        SEEN.append({"path": self.path, "auth": self.headers.get("authorization"), "body": body})
        if self.path.startswith("/redirect"):
            self.send_response(302)
            self.send_header("location", "http://127.0.0.1:1/ailleurs")
            self.end_headers()
            return
        code, out = (500, b"{}") if self.path.startswith("/panne") else (200, json.dumps({"text": " Ouvre le Space Docs. "}).encode())
        self.send_response(code)
        self.send_header("content-type", "application/json")
        self.end_headers()
        self.wfile.write(out)

    def log_message(self, *a):
        pass


@pytest.fixture
def server(monkeypatch):
    SEEN.clear()
    s = HTTPServer(("127.0.0.1", 0), Whisper)
    threading.Thread(target=s.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{s.server_port}"
    for k in ("ACROM_STT_URL", "ACROM_STT_MODEL", "ACROM_STT_KEY", "ACROM_STT_LANG"):
        monkeypatch.delenv(k, raising=False)
    yield base
    s.shutdown()


def test_sans_modele_configure_la_page_garde_la_dictee_du_navigateur(server):
    assert voice.status() == {"configured": False, "local": False, "model": None, "host": None}
    with pytest.raises(ValueError, match="ACROM_STT_URL"):
        voice.transcribe(b"x")


def test_un_whisper_local_transcrit_et_le_son_reste_en_local(server, monkeypatch):
    monkeypatch.setenv("ACROM_STT_URL", server + "/v1")
    monkeypatch.setenv("ACROM_STT_MODEL", "large-v3")
    s = voice.status()
    assert s["configured"] and s["local"] and s["model"] == "large-v3"
    assert voice.transcribe(b"RIFFfake", "voix.webm", "audio/webm") == "Ouvre le Space Docs."
    got = SEEN[0]
    assert got["path"] == "/v1/audio/transcriptions" and got["auth"] is None
    assert b'name="model"' in got["body"] and b"large-v3" in got["body"] and b'name="language"' in got["body"] and b"fr" in got["body"]


def test_la_cle_n_est_envoyee_qu_au_service_choisi_et_jamais_montree(server, monkeypatch):
    monkeypatch.setenv("ACROM_STT_URL", server + "/v1")
    monkeypatch.setenv("ACROM_STT_KEY", "cle-de-test-123")
    voice.transcribe(b"x")
    assert SEEN[0]["auth"] == "Bearer cle-de-test-123"
    assert "cle-de-test" not in json.dumps(voice.status())


def test_un_service_distant_est_signale_comme_non_local(monkeypatch):
    monkeypatch.setenv("ACROM_STT_URL", "https://api.example.com/v1")
    monkeypatch.setattr(voice, "_is_local", lambda h: False)
    assert voice.status()["local"] is False


def test_aucune_redirection_n_envoie_le_son_ailleurs(server, monkeypatch):
    monkeypatch.setenv("ACROM_STT_URL", server + "/redirect")
    with pytest.raises(RuntimeError, match="refusé"):
        voice.transcribe(b"x")
    assert len(SEEN) == 1  # une seule requête : la redirection n'a pas été suivie


def test_une_panne_du_modele_est_dite_sans_details_internes(server, monkeypatch):
    monkeypatch.setenv("ACROM_STT_URL", server + "/panne")
    monkeypatch.setenv("ACROM_STT_KEY", "cle-de-test-123")
    with pytest.raises(RuntimeError) as e:
        voice.transcribe(b"x")
    assert "cle-de-test" not in str(e.value)


def test_son_vide_ou_enorme_refuse(server, monkeypatch):
    monkeypatch.setenv("ACROM_STT_URL", server + "/v1")
    with pytest.raises(ValueError):
        voice.transcribe(b"")
    with pytest.raises(ValueError, match="trop long"):
        voice.transcribe(b"x" * (voice.MAX_AUDIO + 1))


def test_la_route_est_reservee_a_la_page(server, monkeypatch):
    monkeypatch.setenv("ACROM_STT_URL", server + "/v1")
    web = TestClient(main.app, base_url="http://localhost:3000")
    assert web.post("/api/ui/voice/transcribe", content=b"x", headers={"content-type": "audio/webm"}).status_code == 403
    r = web.post("/api/ui/voice/transcribe", content=b"RIFFfake", headers={**HERE, "content-type": "audio/webm;codecs=opus"})
    assert r.status_code == 200 and r.json() == {"text": "Ouvre le Space Docs."}
    assert web.get("/api/ui/voice").json()["local"] is True
