"""La voix : du son au texte, avec le modèle de reconnaissance de son choix.

Acrom n'embarque aucun moteur : il parle au format de transcription d'OpenAI (`POST <base>/audio/transcriptions`), que comprennent
Whisper en local (whisper.cpp, faster-whisper-server, LocalAI…), Groq et OpenAI. Le choix se fait par l'administrateur :

  ACROM_STT_URL    adresse de base, ex. http://127.0.0.1:8178/v1 (Whisper local) ; vide : la dictée du navigateur prend le relais
  ACROM_STT_MODEL  nom du modèle, ex. whisper-1 (whisper.cpp l'ignore), large-v3, whisper-large-v3-turbo
  ACROM_STT_KEY    clé du service, seulement s'il en demande une ; jamais montrée ni journalisée
  ACROM_STT_LANG   langue parlée (ISO 639-1), « fr » par défaut ; vide : détection automatique

Avec une adresse locale, le son ne quitte pas la machine. Sur une adresse distante, la personne doit l'avoir autorisée : l'interface le dit.
"""
import ipaddress
import os
import socket
from urllib.parse import urlparse

import httpx

MAX_AUDIO = 25_000_000


def _base() -> str:
    return (os.environ.get("ACROM_STT_URL") or "").strip().rstrip("/")


def _is_local(host: str) -> bool:
    if host in ("localhost", "::1"):
        return True
    try:
        ip = ipaddress.ip_address(host)
    except ValueError:
        try:
            ip = ipaddress.ip_address(socket.gethostbyname(host))
        except OSError:
            return False
    return ip.is_loopback or ip.is_private


def status() -> dict:
    """Ce que la page doit savoir pour choisir entre le modèle du serveur et la dictée du navigateur."""
    base = _base()
    if not base:
        return {"configured": False, "local": False, "model": None, "host": None}
    u = urlparse(base)
    return {"configured": True, "local": _is_local(u.hostname or ""), "model": os.environ.get("ACROM_STT_MODEL") or "whisper-1", "host": u.netloc}


def transcribe(audio: bytes, filename: str = "voix.webm", mime: str = "audio/webm") -> str:
    base = _base()
    if not base:
        raise ValueError("Aucun modèle de reconnaissance vocale n'est configuré (ACROM_STT_URL)")
    if not audio:
        raise ValueError("Son vide")
    if len(audio) > MAX_AUDIO:
        raise ValueError("Enregistrement trop long")
    u = urlparse(base)
    if u.scheme not in ("http", "https") or not u.hostname:
        raise ValueError("ACROM_STT_URL doit être une adresse http(s)")
    headers = {}
    if os.environ.get("ACROM_STT_KEY"):
        headers["authorization"] = f"Bearer {os.environ['ACROM_STT_KEY']}"
    data = {"model": os.environ.get("ACROM_STT_MODEL") or "whisper-1", "response_format": "json"}
    if os.environ.get("ACROM_STT_LANG", "fr"):
        data["language"] = os.environ.get("ACROM_STT_LANG", "fr")
    local = _is_local(u.hostname)
    try:
        # Jamais de redirection (elle pourrait envoyer le son ailleurs) ; en local, les réglages de proxy sont ignorés.
        r = httpx.post(f"{base}/audio/transcriptions", headers=headers, data=data, files={"file": (filename, audio, mime)},
                       timeout=90, follow_redirects=False, trust_env=not local)
    except httpx.HTTPError as e:
        raise RuntimeError(f"Le modèle de reconnaissance ne répond pas ({type(e).__name__})") from None
    if r.status_code != 200:
        raise RuntimeError(f"Le modèle de reconnaissance a refusé le son (code {r.status_code})")
    try:
        return str(r.json().get("text", "")).strip()
    except ValueError:
        return r.text.strip()
