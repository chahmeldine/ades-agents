"""Le Vault : OpenBao (créé par Acrom à l'inscription), ou le compte Infisical de la personne, avec un coffre chiffré local en secours.

Les clés valables partout sont à la racine. Chaque projet Acrom a son dossier dans le même compte Infisical.
Aucune valeur ne sort d'ici vers un agent, la base, un journal ou le navigateur.
"""
import json
import os
import re
import secrets
import time
from contextlib import contextmanager
from contextvars import ContextVar
from pathlib import Path
from typing import Iterator

import httpx
from cryptography.hazmat.primitives.ciphers.aead import AESGCM

from .db import data_dir


class LocalVault:
    # Le fichier garde le format de l'ancien backend (AES-256-GCM : iv 12, tag 16, puis le chiffré).
    name = "coffre local chiffré"

    def _key(self) -> bytes:
        f = data_dir() / "vault.key"
        if not f.exists():
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_bytes(secrets.token_bytes(32))
            f.chmod(0o600)
        return f.read_bytes()

    def _load(self) -> dict[str, dict[str, str]]:
        f = data_dir() / "vault.enc"
        if not f.exists():
            return {}
        b = f.read_bytes()
        return json.loads(AESGCM(self._key()).decrypt(b[:12], b[28:] + b[12:28], None))

    @staticmethod
    def _path(project: str | None) -> str:
        return f"/projet/{project}" if project else "/global"

    def projects(self) -> list[str]:
        return sorted(k[len("/projet/"):] for k in self._load() if k.startswith("/projet/"))

    def list_keys(self, project: str | None = None) -> list[str]:
        return sorted(self._load().get(self._path(project), {}))

    def get(self, key: str, project: str | None = None) -> str | None:
        return self._load().get(self._path(project), {}).get(key)

    def put(self, key: str, value: str, project: str | None = None) -> None:
        data = self._load()
        data.setdefault(self._path(project), {})[key] = value
        iv = secrets.token_bytes(12)
        out = AESGCM(self._key()).encrypt(iv, json.dumps(data).encode(), None)
        f = data_dir() / "vault.enc"
        f.write_bytes(iv + out[-16:] + out[:-16])
        f.chmod(0o600)


def _folder_name(project: str) -> str:
    """Lisible dans Infisical : « nom-du-projet--identifiant »."""
    from .projects import project_name, slug

    safe = re.sub(r"[^A-Za-z0-9_-]", "-", project)
    name = project_name(project)
    return f"{slug(name)}--{safe}" if name else safe


class InfisicalVault:
    name = "Infisical"

    def __init__(self, site: str, client_id: str, client_secret: str, project: str, env: str):
        self.site, self._id, self._secret, self.project, self.env = site.rstrip("/"), client_id, client_secret, project, env
        self._token, self._expires = "", 0.0
        self._known: dict[str, str] = {}

    def __repr__(self) -> str:  # jamais d'identifiant dans une trace
        return "InfisicalVault()"

    def _call(self, method: str, path: str, **kw) -> httpx.Response:
        if time.time() > self._expires:
            r = httpx.post(f"{self.site}/api/v1/auth/universal-auth/login", json={"clientId": self._id, "clientSecret": self._secret}, timeout=20)
            if r.status_code != 200:
                raise RuntimeError(f"Infisical : connexion refusée ({r.status_code})")
            self._token, self._expires = r.json()["accessToken"], time.time() + r.json()["expiresIn"] - 60
        return httpx.request(method, self.site + path, headers={"authorization": f"Bearer {self._token}"}, timeout=20, **kw)

    def _folders(self) -> list[str]:
        r = self._call("GET", "/api/v1/folders", params={"workspaceId": self.project, "environment": self.env, "path": "/"})
        if r.status_code != 200:
            raise RuntimeError(f"Infisical : dossiers illisibles ({r.status_code})")
        return [f["name"] for f in r.json()["folders"]]

    def _path(self, project: str | None, create: bool = False) -> str | None:
        if not project:
            return "/"
        if project in self._known:
            return "/" + self._known[project]
        safe = re.sub(r"[^A-Za-z0-9_-]", "-", project)
        found = next((n for n in self._folders() if n == safe or n.endswith(f"--{safe}")), None)
        if not found:
            if not create:
                return None
            found = _folder_name(project)
            r = self._call("POST", "/api/v1/folders", json={"workspaceId": self.project, "environment": self.env, "path": "/", "name": found})
            if r.status_code >= 300:
                raise RuntimeError(f"Infisical : dossier du projet impossible à créer ({r.status_code})")
        self._known[project] = found
        return "/" + found

    def ensure_project(self, project: str) -> None:
        self._path(project, create=True)

    def projects(self) -> list[str]:
        return sorted(n.rsplit("--", 1)[-1] for n in self._folders())

    def _read(self, project: str | None) -> dict[str, str]:
        path = self._path(project)
        if path is None:
            return {}
        r = self._call("GET", "/api/v3/secrets/raw", params={"workspaceId": self.project, "environment": self.env, "secretPath": path})
        if r.status_code == 404 and project:
            return {}
        if r.status_code != 200:
            raise RuntimeError(f"Infisical : lecture impossible ({r.status_code})")
        return {s["secretKey"]: s["secretValue"] for s in r.json()["secrets"]}

    def list_keys(self, project: str | None = None) -> list[str]:
        return sorted(self._read(project))

    def get(self, key: str, project: str | None = None) -> str | None:
        return self._read(project).get(key)

    def put(self, key: str, value: str, project: str | None = None) -> None:
        body = {"workspaceId": self.project, "environment": self.env, "secretPath": self._path(project, create=True), "secretValue": value}
        r = self._call("POST", f"/api/v3/secrets/raw/{key}", json=body)
        if r.status_code == 400:
            r = self._call("PATCH", f"/api/v3/secrets/raw/{key}", json=body)
        if r.status_code >= 300:
            raise RuntimeError(f"Infisical : écriture impossible ({r.status_code})")


class OpenBaoVault:
    """OpenBao (fork libre de Vault), piloté entièrement par API : l'espace de la personne ou de l'équipe est créé à l'inscription.

    Le jeton reçu ne voit que son espace (`<montage>/<espace>/…`), et se renouvelle de lui-même.
    """
    name = "OpenBao"

    def __init__(self, url: str, token: str, mount: str, space: str):
        self.url, self._token, self.mount, self.space = url.rstrip("/"), token, mount, space
        self._renewed = 0.0

    def __repr__(self) -> str:  # jamais de jeton dans une trace
        return "OpenBaoVault()"

    def _call(self, method: str, path: str, **kw) -> httpx.Response:
        if time.time() - self._renewed > 12 * 3600:
            r = httpx.post(f"{self.url}/v1/auth/token/renew-self", headers={"x-vault-token": self._token}, timeout=20)
            if r.status_code != 200:
                raise RuntimeError(f"OpenBao : jeton refusé ({r.status_code})")
            self._renewed = time.time()
        headers = {"x-vault-token": self._token, **kw.pop("headers", {})}
        return httpx.request(method, f"{self.url}/v1/{path}", headers=headers, timeout=20, **kw)

    @staticmethod
    def _slot(project: str | None) -> str:
        return f"projet/{re.sub(r'[^A-Za-z0-9_-]', '-', project)}" if project else "global"

    def _data(self, slot: str) -> str:
        return f"{self.mount}/data/{self.space}/{slot}"

    def ensure_project(self, project: str) -> None:
        slot = self._slot(project)
        if self._call("GET", self._data(slot)).status_code == 404:
            r = self._call("POST", self._data(slot), json={"data": {}})
            if r.status_code >= 300:
                raise RuntimeError(f"OpenBao : espace du projet impossible à créer ({r.status_code})")

    def projects(self) -> list[str]:
        r = self._call("GET", f"{self.mount}/metadata/{self.space}/projet", params={"list": "true"})
        if r.status_code == 404:
            return []
        if r.status_code != 200:
            raise RuntimeError(f"OpenBao : projets illisibles ({r.status_code})")
        return sorted(k.rstrip("/") for k in r.json()["data"]["keys"])

    def _read(self, project: str | None) -> dict[str, str]:
        r = self._call("GET", self._data(self._slot(project)))
        if r.status_code == 404:
            return {}
        if r.status_code != 200:
            raise RuntimeError(f"OpenBao : lecture impossible ({r.status_code})")
        return r.json()["data"]["data"] or {}

    def list_keys(self, project: str | None = None) -> list[str]:
        return sorted(self._read(project))

    def get(self, key: str, project: str | None = None) -> str | None:
        return self._read(project).get(key)

    def put(self, key: str, value: str, project: str | None = None) -> None:
        slot = self._data(self._slot(project))
        r = self._call("PATCH", slot, json={"data": {key: value}}, headers={"content-type": "application/merge-patch+json"})
        if r.status_code == 404:  # premier secret de cet espace
            r = self._call("POST", slot, json={"data": {key: value}})
        if r.status_code >= 300:
            raise RuntimeError(f"OpenBao : écriture impossible ({r.status_code})")


Vault = LocalVault | InfisicalVault | OpenBaoVault


def _saved() -> Path:
    return data_dir() / "infisical.json"


def _configured() -> Vault:
    e = os.environ
    if _saved().exists():  # le compte Infisical que la personne a branché depuis sa page compte
        c = json.loads(_saved().read_text("utf-8"))
        return InfisicalVault(c["url"], c["clientId"], c["clientSecret"], c["projectId"], c["env"])
    if e.get("ACROM_OPENBAO_URL") and e.get("ACROM_OPENBAO_TOKEN") and e.get("ACROM_OPENBAO_SPACE"):
        # Retiré de l'environnement dès qu'il est lu, comme le secret Infisical.
        return OpenBaoVault(e["ACROM_OPENBAO_URL"], e.pop("ACROM_OPENBAO_TOKEN"), e.get("ACROM_OPENBAO_MOUNT") or "acrom", e["ACROM_OPENBAO_SPACE"])
    if e.get("ACROM_INFISICAL_CLIENT_ID") and e.get("ACROM_INFISICAL_CLIENT_SECRET") and e.get("ACROM_INFISICAL_PROJECT_ID"):
        # Retiré de l'environnement dès qu'il est lu : les programmes lancés ensuite n'en héritent pas.
        return InfisicalVault(e.get("ACROM_INFISICAL_URL") or "https://app.infisical.com", e["ACROM_INFISICAL_CLIENT_ID"],
                              e.pop("ACROM_INFISICAL_CLIENT_SECRET"), e["ACROM_INFISICAL_PROJECT_ID"], e.get("ACROM_INFISICAL_ENV") or "prod")
    if e.get("ACROM_MCP_CONFIG"):
        c = json.loads(Path(e["ACROM_MCP_CONFIG"]).read_text("utf-8"))["mcpServers"]["secrets-sync"]["env"]
        return InfisicalVault(c["INFISICAL_SITE_URL"], c["INFISICAL_CLIENT_ID"], c["INFISICAL_CLIENT_SECRET"], c["INFISICAL_PROJECT_ID"], c.get("INFISICAL_ENV") or "prod")
    return LocalVault()


_vault: Vault | None = None


def vault() -> Vault:
    global _vault
    if _vault is None:
        _vault = _configured()
    return _vault


def connect(client_id: str, client_secret: str, project_id: str) -> None:
    """Branche le compte Infisical de la personne. Les clés déjà saisies en local y sont copiées, sans rien écraser."""
    global _vault
    # Les adresses possibles sont fixées ici ou par l'administrateur, jamais par le formulaire.
    sites = (os.environ.get("ACROM_INFISICAL_SITES") or "https://app.infisical.com,https://eu.infisical.com").split(",")
    found, why = None, ""
    for site in sites:
        candidate = InfisicalVault(site.strip(), client_id, client_secret, project_id, "prod")
        try:
            candidate.list_keys()
            found = candidate
            break
        except (RuntimeError, httpx.HTTPError) as e:
            why = str(e)
    if not found:
        raise ValueError(f"Infisical n'a pas accepté ces identifiants. Vérifie que l'identité est bien ajoutée au projet. ({why})")
    local = LocalVault()
    for project in [None, *local.projects()]:
        there = set(found.list_keys(project))
        for key in local.list_keys(project):
            if key not in there:
                found.put(key, local.get(key, project) or "", project)
    f = _saved()
    f.touch(mode=0o600)
    f.write_text(json.dumps({"url": found.site, "clientId": client_id, "clientSecret": client_secret, "projectId": project_id, "env": "prod"}), "utf-8")
    _vault = found


def disconnect() -> None:
    global _vault
    _saved().unlink(missing_ok=True)
    _vault = None


_scope: ContextVar[str | None] = ContextVar("vault_project", default=None)


@contextmanager
def scoped(project: str) -> Iterator[None]:
    """Le temps d'une action sur un projet : ses clés passent avant celles du compte."""
    token = _scope.set(project)
    try:
        yield
    finally:
        _scope.reset(token)


def server_secret(key: str) -> str:
    """Réservé au serveur : jamais exposé par une route ni par un outil d'agent."""
    project = _scope.get()
    v = (vault().get(key, project) if project else None) or vault().get(key)
    if not v:
        raise RuntimeError(f"Accès absent du Vault : {key}")
    return v


def mask(text: str, values: dict[str, str]) -> str:
    for k, v in values.items():
        if v:
            text = text.replace(v, f"***{k}***")
    return text
