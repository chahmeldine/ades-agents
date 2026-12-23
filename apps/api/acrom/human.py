"""Ce que seule la personne déclenche, depuis l'interface : terminal, connexion ChatGPT, mise en ligne.

Aucun agent n'a accès à ce module.
"""
import base64
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path
from typing import Any
from urllib.parse import quote

import httpx

from . import artefacts as A
from . import db
from . import files as F
from . import tartaros
from .llm import codex_cmd, codex_connected, safe_env
from .projects import slug
from .vault import mask, scoped, server_secret

_ANSI = re.compile(r"\x1b\[[0-9;?]*[A-Za-z]")

# ---- terminal d'un Space de code

_terms: dict[str, dict] = {}
_TERM_ENV = ["PATH", "Path", "PATHEXT", "SystemRoot", "SystemDrive", "ComSpec", "TEMP", "TMP", "APPDATA", "LOCALAPPDATA", "USERPROFILE", "HOME", "ProgramFiles", "ProgramData", "LANG"]


def _term(key: str, root: Path) -> dict:
    t = _terms.get(key)
    if not t or not t["cwd"].is_relative_to(root.resolve()):
        t = _terms[key] = {"cwd": root.resolve(), "output": "", "proc": None}
    return t


def _add(t: dict, text: str) -> None:
    t["output"] = (t["output"] + _ANSI.sub("", text))[-100_000:]


def term_busy() -> bool:
    return any(t["proc"] is not None for t in _terms.values())


def term_state(key: str, root: Path) -> dict:
    t = _term(key, root)
    rel = t["cwd"].relative_to(root.resolve()).as_posix()
    return {"output": t["output"], "running": t["proc"] is not None, "cwd": "" if rel == "." else rel}


def term_exec(key: str, root: Path, command: str) -> None:
    t = _term(key, root)
    if t["proc"]:
        raise ValueError("Une commande tourne déjà : arrête-la d'abord")
    _add(t, f"\n> {command}\n")
    if command in ("clear", "cls"):
        t["output"] = ""
        return
    cd = re.match(r"^cd(?:\s+(.*))?$", command.strip())
    if cd:
        wanted = re.sub(r"""^["']|["']$""", "", cd.group(1) or "")
        target = (t["cwd"] / wanted).resolve() if wanted else root.resolve()
        if not target.is_relative_to(root.resolve()) or not target.is_dir():
            _add(t, "Dossier introuvable dans ce Space\n")
        else:
            t["cwd"] = target
        return
    if tartaros.enabled():
        _sandbox_exec(t, root.resolve(), command)
        return
    args = ["powershell.exe", "-NoProfile", "-NonInteractive", "-Command", f"[Console]::OutputEncoding=[Text.Encoding]::UTF8; {command}"] if sys.platform == "win32" else ["/bin/sh", "-c", command]
    env = {k: os.environ[k] for k in _TERM_ENV if os.environ.get(k)}
    p = subprocess.Popen(args, cwd=t["cwd"], env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    t["proc"] = p

    def pump() -> None:
        assert p.stdout
        for chunk in iter(lambda: p.stdout.read1(4096), b""):
            _add(t, chunk.decode("utf-8", "replace"))
        code = p.wait()
        if code:
            _add(t, f"(code {code})\n")
        t["proc"] = None

    threading.Thread(target=pump, daemon=True).start()


def _sandbox_exec(t: dict, root: Path, command: str) -> None:
    """La même commande, dans une sandbox Tartaros. Jamais de repli sur la machine si la sandbox échoue."""
    cancel = t["proc"] = threading.Event()
    rel = t["cwd"].relative_to(root).as_posix()
    allow = tuple(d.strip() for d in os.environ.get("ADES_SANDBOX_ALLOW", "").split(",") if d.strip())

    def work() -> None:
        try:
            result = tartaros.run(
                root, command, cwd="" if rel == "." else rel, allow=allow, cancel=cancel,
                timeout=int(os.environ.get("ADES_SANDBOX_TIMEOUT") or 300), on_output=lambda text: _add(t, text),
            )
            refused = tartaros.apply(root, result)
            if refused:
                _add(t, "Non reporté dans le Space (changé entre-temps ou lien) : " + ", ".join(refused[:20]) + "\n")
            if result.code:
                _add(t, f"(code {result.code})\n")
        except tartaros.Stopped:
            _add(t, "Arrêté : rien n'a été reporté dans le Space\n")
        except Exception as error:  # le terminal doit toujours se libérer et dire pourquoi
            _add(t, f"Sandbox Tartaros : {str(error)[:500]}\n")
        finally:
            t["proc"] = None

    _add(t, "[sandbox Tartaros]\n")
    threading.Thread(target=work, daemon=True).start()


def term_stop(key: str) -> None:
    p = (_terms.get(key) or {}).get("proc")
    if not p:
        return
    if isinstance(p, threading.Event):
        p.set()
        return
    if sys.platform == "win32":
        subprocess.run(["taskkill", "/pid", str(p.pid), "/T", "/F"], capture_output=True)
    else:
        p.kill()


# ---- abonnement ChatGPT : connexion par lien + code, sans navigateur dans le conteneur

_login: dict | None = None


def chatgpt_status() -> dict:
    text = _ANSI.sub("", _login["output"]) if _login else ""
    url, code = re.search(r"https://\S+", text), re.search(r"\b[A-Z0-9]{4,6}-[A-Z0-9]{4,6}\b", text)
    return {"connected": codex_connected(), "pending": _login is not None, "url": url.group(0) if url else "", "code": code.group(0) if code else ""}


def chatgpt_start() -> dict:
    global _login
    if codex_connected() or _login:
        return chatgpt_status()
    p = subprocess.Popen([*codex_cmd(), "login", "--device-auth"], env=safe_env(), stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    mine = _login = {"proc": p, "output": ""}
    timer = threading.Timer(16 * 60, p.kill)
    timer.daemon = True
    timer.start()

    def pump() -> None:
        global _login
        assert p.stdout
        for chunk in iter(lambda: p.stdout.read1(4096), b""):
            mine["output"] = (mine["output"] + chunk.decode("utf-8", "replace"))[-5000:]
        p.wait()
        timer.cancel()
        if _login is mine:
            _login = None

    threading.Thread(target=pump, daemon=True).start()
    for _ in range(30):
        if _login is not mine or chatgpt_status()["code"]:
            break
        time.sleep(0.5)
    return chatgpt_status()


def chatgpt_logout() -> dict:
    global _login
    if _login:
        _login["proc"].kill()
        _login = None
    subprocess.run([*codex_cmd(), "logout"], env=safe_env(), timeout=20, capture_output=True)
    return chatgpt_status()


# ---- mise en ligne. Le serveur fait courtier : il lit les clés au Vault et s'en sert, rien d'autre ne les voit.


def _call(method: str, url: str, token: str, **kw: Any) -> tuple[bool, int, Any]:
    r = httpx.request(method, url, headers={"authorization": f"Bearer {token}", "accept": "application/vnd.github+json" if "api.github.com" in url else "application/json", "user-agent": "acrom"}, timeout=60, **kw)
    try:
        body = r.json()
    except ValueError:
        body = {}
    return r.status_code < 300, r.status_code, body


def _audit(keys: str, command: str, code: int) -> None:
    db.run("insert into audit(ts,agent,keys,command,code) values(?,?,?,?,?)", db.now(), "Toi", keys, command, code)


def _step(name: str, ok: bool, kind: str, detail: str, **more: Any) -> dict:
    return {"name": name, "ok": ok, "kind": kind, "detail": detail, **more}


def push_on_top(folder: Path, url: str, env: dict | None = None) -> None:
    """Pose le contenu de `folder` en un commit au-dessus de la branche distante. Jamais de push forcé : l'historique reste."""
    def git(*a: str) -> subprocess.CompletedProcess:
        return subprocess.run(["git", "-C", str(folder), "-c", "user.name=Acrom", "-c", "user.email=acrom@localhost", *a], env=env or safe_env(), capture_output=True, text=True, check=True, timeout=180)

    git("init", "-q", "-b", "main")
    try:
        git("fetch", "-q", "--depth", "1", url, "main")
        git("reset", "-q", "--soft", "FETCH_HEAD")
    except subprocess.CalledProcessError:
        pass  # dépôt encore vide ; s'il ne l'est pas, le push sans force sera refusé
    git("add", "-A")
    try:
        git("commit", "-q", "-m", "Publication par Acrom")
    except subprocess.CalledProcessError:
        pass  # rien à valider
    git("push", "-q", url, "HEAD:main")


def approved_files(project: str, space: str) -> dict[str, bytes]:
    """Ce qui a le droit de partir en ligne : chaque fichier dans sa version validée, et identique à ce qui est sur le disque.
    Un seul brouillon, et rien ne part : publier à moitié mettrait en ligne un assemblage que personne n'a validé."""
    folder = F.space_dir(project, space)
    out: dict[str, bytes] = {}
    drafts: list[str] = []
    for e in F.listing(folder):
        path = e["path"]
        if e["folder"]:
            continue
        if not A.tracked(path):
            if path == "SPACE.md" or path.rsplit("/", 1)[-1] == ".gitignore":  # tenus à part des artefacts
                out[path] = (folder / path).read_bytes()
            continue  # les autres fichiers cachés ne sont jamais publiés
        a = A.adopt(project, space, path, F.inside(folder, path))
        data = (folder / path).read_bytes()
        if a and a["stable_version"] and A.content_of(a["id"], a["stable_version"]) == data:
            out[path] = data
        else:
            drafts.append(path)
    if drafts:
        raise ValueError(f"Publication refusée, à valider d'abord ({len(drafts)}) : {', '.join(drafts[:20])}")
    if not [p for p in out if p != "SPACE.md"]:
        raise ValueError("Publication refusée : aucun fichier validé à publier")
    return out


def _github(folder: Path, name: str) -> dict:
    token, owner = server_secret("GITHUB_TOKEN"), server_secret("GITHUB_OWNER")
    _, _, me = _call("GET", "https://api.github.com/user", token)
    ok, status, _ = _call("POST", "https://api.github.com/user/repos" if me.get("login") == owner else f"https://api.github.com/orgs/{quote(owner)}/repos", token, json={"name": name, "private": True, "description": "Créé par Acrom"})
    if not ok and status != 422:
        return _step("GitHub", False, "code", f"création du dépôt refusée ({status})")
    env = {**safe_env(), "GIT_TERMINAL_PROMPT": "0", "GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "http.https://github.com/.extraheader", "GIT_CONFIG_VALUE_0": "AUTHORIZATION: basic " + base64.b64encode(f"x-access-token:{token}".encode()).decode()}

    try:
        push_on_top(folder, f"https://github.com/{owner}/{name}.git", env)
    except (subprocess.SubprocessError, OSError) as e:
        _audit("GITHUB_TOKEN", f"git push {owner}/{name}", 1)
        return _step("GitHub", False, "code", mask(str(getattr(e, "stderr", "") or e), {"GITHUB_TOKEN": token})[:300])
    _audit("GITHUB_TOKEN", f"git push {owner}/{name}", 0)
    return _step("GitHub", True, "code", "code poussé sur main", url=f"https://github.com/{owner}/{name}", repo=f"{owner}/{name}")


def _vercel(folder: Path, name: str) -> dict:
    token = server_secret("VERCEL_API_TOKEN")
    _, _, teams = _call("GET", "https://api.vercel.com/v2/teams", token)
    team = (teams.get("teams") or [{}])[0].get("id")
    q = {"teamId": team} if team else {}
    files = [{"file": e["path"], "data": (folder / e["path"]).read_text("utf-8", "replace")} for e in F.listing(folder) if not e["folder"] and not re.match(r"(api/|SPACE\.md$|\.git)", e["path"])]
    return _deploy(token, q, name, files, {"framework": None})


def _deploy(token: str, q: dict, name: str, files: list[dict], settings: dict) -> dict:
    ok, status, d = _call("POST", "https://api.vercel.com/v13/deployments", token, params={**q, "skipAutoDetectionConfirmation": 1}, json={"name": name, "files": files, "target": "production", "projectSettings": settings})
    _audit("VERCEL_API_TOKEN", f"vercel deploy {name}", 0 if ok else 1)
    if not ok:
        return _step("Vercel", False, "site", (d.get("error") or {}).get("message") or f"refusé ({status})")
    state, alias = d.get("readyState"), d.get("alias") or []
    for _ in range(30):
        if state in ("READY", "ERROR"):
            break
        time.sleep(3)
        _, _, s = _call("GET", f"https://api.vercel.com/v13/deployments/{d['id']}", token, params=q)
        state, alias = s.get("readyState"), s.get("alias") or alias
    short = [a for a in alias if a.endswith(".vercel.app")]
    host = next((a for a in short if a == f"{name}.vercel.app"), None) or next((a for a in short if "-projects" not in a), None) or (short[0] if short else d.get("url"))
    _, _, doms = _call("GET", f"https://api.vercel.com/v9/projects/{name}/domains", token, params=q)
    public = next((x["name"] for x in doms.get("domains") or [] if "-projects" not in x["name"]), host)
    return _step("Site (Vercel)", state == "READY", "site", "en ligne" if state == "READY" else f"état : {state}", url=f"https://{public}")


def publish_docs(project: str, project_name: str, pages: list[dict]) -> dict:
    """Met en ligne la documentation du projet : Vercel construit le site VitePress à partir de ses sources."""
    with scoped(project):
        token = server_secret("VERCEL_API_TOKEN")
        _, _, teams = _call("GET", "https://api.vercel.com/v2/teams", token)
        team = (teams.get("teams") or [{}])[0].get("id")
        files = [{"file": p["path"], "data": p["content"]} for p in pages]
        return _deploy(token, {"teamId": team} if team else {}, f"{slug(project_name)}-docs", files, {"framework": "vitepress"})


def _render(name: str, repo: str | None) -> dict:
    if not repo:
        return _step("API (Render)", False, "mon", "il faut d'abord le dépôt GitHub")
    token, owner = server_secret("RENDER_API_KEY"), server_secret("RENDER_OWNER_ID")
    _, _, found = _call("GET", "https://api.render.com/v1/services", token, params={"name": f"{name}-api", "limit": 1})
    svc = found[0].get("service") if isinstance(found, list) and found else None
    if not svc:
        ok, status, body = _call("POST", "https://api.render.com/v1/services", token, json={"type": "web_service", "name": f"{name}-api", "ownerId": owner, "repo": f"https://github.com/{repo}", "branch": "main", "rootDir": "api", "autoDeploy": "yes",
                                 "serviceDetails": {"runtime": "node", "plan": "free", "region": "frankfurt", "envSpecificDetails": {"buildCommand": "npm install", "startCommand": "node server.js"}}})
        _audit("RENDER_API_KEY", f"render create {name}-api", 0 if ok else 1)
        if not ok:
            return _step("API (Render)", False, "mon", body.get("message") or f"refusé ({status})")
        svc = body["service"]
    else:
        ok, _, _ = _call("POST", f"https://api.render.com/v1/services/{svc['id']}/deploys", token, json={})
        _audit("RENDER_API_KEY", f"render deploy {name}-api", 0 if ok else 1)
    return _step("API (Render)", True, "mon", "déploiement lancé (2 à 5 minutes)", url=(svc.get("serviceDetails") or {}).get("url") or f"https://{name}-api.onrender.com")


def publish(project: str, project_name: str) -> list[dict]:
    with scoped(project):  # les clés rangées dans le dossier du projet passent avant celles du compte
        return _publish(project, project_name)


def _publish(project: str, project_name: str) -> list[dict]:
    approved, name = approved_files(project, "coding"), slug(project_name)
    proof = {p: hashlib.sha256(d).hexdigest()[:12] for p, d in approved.items()}
    _audit("", f"publication {name} : {json.dumps(proof, ensure_ascii=False)}"[:4000], 0)

    def safely(label: str, kind: str, f, *a) -> dict:
        try:
            return f(*a)
        except Exception as e:
            return _step(label, False, kind, str(e)[:300])

    with tempfile.TemporaryDirectory(prefix="acrom-pub-") as tmp:  # une copie des versions validées, pas le dossier de travail
        folder = Path(tmp)
        for path, data in approved.items():
            (folder / path).parent.mkdir(parents=True, exist_ok=True)
            (folder / path).write_bytes(data)
        steps = [safely("GitHub", "code", _github, folder, name)]
        steps.append(safely("Site (Vercel)", "site", _vercel, folder, name))
        if (folder / "api" / "server.js").exists():
            steps.append(safely("API (Render)", "mon", _render, name, steps[0].get("repo")))
    return steps


def check_access() -> dict:
    """Vérifie les accès sans rien créer."""
    out = {}
    ok, status, _ = _call("GET", "https://api.github.com/user", server_secret("GITHUB_TOKEN"))
    out["github"] = "ok" if ok else str(status)
    ok, status, _ = _call("GET", "https://api.vercel.com/v2/user", server_secret("VERCEL_API_TOKEN"))
    out["vercel"] = "ok" if ok else str(status)
    ok, status, owners = _call("GET", "https://api.render.com/v1/owners", server_secret("RENDER_API_KEY"), params={"limit": 20})
    mine = server_secret("RENDER_OWNER_ID")
    out["render"] = ("ok" if any((o.get("owner") or {}).get("id") == mine for o in owners) else "compte absent") if ok else str(status)
    return out
