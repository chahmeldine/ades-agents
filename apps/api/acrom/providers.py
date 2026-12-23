"""Le référentiel des fournisseurs que Lookout sait lire.

Une fiche dit qui fournit, quelle ressource (c'est elle qui décide du traitement), quelle clé du Vault il faut et comment
lire. Lire rend l'échange brut, pour le journal ; une ressource à éléments y ajoute `items`, sous une forme commune.
Ajouter un fournisseur : une fiche et son lecteur.
"""
import json
import re
import time
from dataclasses import dataclass
from typing import Callable
from urllib.parse import urlencode

import httpx

from .tools import _public_https
from .vault import server_secret

TIMEOUT = 60  # un service endormi met du temps à se réveiller
BODY_MAX = 16_384  # octets de réponse gardés ; la taille totale reste notée
SENTRY_HOSTS = {"": "sentry.io", "us": "us.sentry.io", "de": "de.sentry.io"}
SLUG = re.compile(r"^[a-z0-9][a-z0-9_-]{0,63}$")


def _exchange(url: str, **kw) -> tuple[dict, httpx.Response | None]:
    start = time.monotonic()
    try:
        r = httpx.get(url, timeout=TIMEOUT, follow_redirects=False, **kw)
    except httpx.HTTPError as e:
        return {"ok": False, "ms": None, "note": f"pas de réponse ({type(e).__name__})"}, None
    return {"ok": True, "ms": int((time.monotonic() - start) * 1000), "note": f"HTTP {r.status_code}", "status": r.status_code,
            "size": len(r.content), "headers": dict(r.headers), "body": r.content[:BODY_MAX].decode("utf-8", "replace")}, r


def check_web(url: str, limit: int) -> dict:
    """Une requête sans suivre les redirections ; en ligne si le code est sous `limit`."""
    if not _public_https(url):
        return {"ok": False, "ms": None, "note": "adresse refusée"}
    got, r = _exchange(url)
    return {**got, "ok": r is not None and r.status_code < limit}


def sentry_url(organization: str, project: str, region: str = "") -> str:
    """L'adresse de l'API des erreurs non résolues. L'hôte est choisi dans une liste : la clé ne part que chez Sentry."""
    if not SLUG.match(organization) or not SLUG.match(project) or region not in SENTRY_HOSTS:
        raise ValueError("Sentry : « organization » et « project » sont les identifiants courts, « region » vaut us, de ou rien")
    query = urlencode({"project": project, "query": "is:unresolved", "statsPeriod": "14d", "sort": "date", "limit": 100})
    return f"https://{SENTRY_HOSTS[region]}/api/0/organizations/{organization}/issues/?{query}"


def read_sentry(url: str) -> dict:
    try:
        token = server_secret("SENTRY_AUTH_TOKEN")
    except RuntimeError as e:
        return {"ok": False, "ms": None, "note": str(e)}
    got, r = _exchange(url, headers={"authorization": f"Bearer {token}", "accept": "application/json"})
    if r is None:
        return got
    try:
        issues = json.loads(r.content) if r.status_code == 200 else None
    except ValueError:
        issues = None
    if not isinstance(issues, list):
        return {**got, "ok": False}
    items = [{"id": str(i["id"]), "ref": i.get("shortId") or str(i["id"]), "title": " ".join(str(i.get("title") or "").split())[:120],
              "level": i.get("level") or "unknown", "count": int(i.get("count") or 0), "users": int(i.get("userCount") or 0),
              "state": i.get("substatus") or "", "link": i.get("permalink") or ""} for i in issues if isinstance(i, dict) and i.get("id")]
    return {**got, "items": items, "complete": len(issues) < 100, "note": f"HTTP 200, {len(items)} erreur(s) ouverte(s)"}


@dataclass(frozen=True)
class Provider:
    label: str
    resource: str  # « disponibilite » ou « erreur » : décide du traitement
    secret: str | None
    read: Callable[[str], dict]
    every: int = 5  # minutes entre deux lectures, réglable pour chaque cible


# Une page doit répondre ; une API peut n'avoir rien à sa racine (404), seule une erreur serveur la met en panne.
REGISTRY: dict[str, Provider] = {
    "site": Provider("Contrôle intégré (page)", "disponibilite", None, lambda url: check_web(url, 400)),
    "mon": Provider("Contrôle intégré (API)", "disponibilite", None, lambda url: check_web(url, 500)),
    "sentry": Provider("Sentry", "erreur", "SENTRY_AUTH_TOKEN", read_sentry),
}
