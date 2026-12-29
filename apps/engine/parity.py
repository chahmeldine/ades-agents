"""Envoie la même suite de requêtes au moteur Python et au moteur Rust, et compare réponses et fichiers.

Usage, depuis apps/ : <python avec les dépendances de apps/api> engine/parity.py
"""
import io
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import zipfile
from pathlib import Path

import httpx

APPS = Path(__file__).resolve().parents[1]
Q = "project=p1&space=coding"
SPACE = {"project": "p1", "projectName": "Orbite", "space": "coding", "spaceName": "Application web", "type": "Coding",
         "specs": "Rester simple.", "brief": "Une application.", "spaces": [{"name": "Application web", "type": "Coding"}],
         "agents": [{"name": "THREE-Application web", "space": "Application web", "role": "Chef du Space."}]}


def archive() -> bytes:
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w") as z:
        z.writestr("site/index.html", "<p>ok</p>")
        z.writestr("site/.env", "X=1")
        z.writestr("../dehors.txt", "non")
    return out.getvalue()


def scenario(c: httpx.Client) -> list:
    seen = []

    def do(method, url, **kw):
        r = c.request(method, url, **kw)
        try:
            body = r.json()
        except ValueError:
            body = r.text
        seen.append([f"{method} {url}", r.status_code, body])

    do("GET", "/api/health")
    do("GET", "/api/ui/projects")
    do("POST", "/api/ui/projects", json={"pNew": [{"id": "p1", "name": "Orbite"}]})
    do("GET", "/api/ui/projects")
    do("POST", "/api/ui/space", json=SPACE)
    do("POST", f"/api/ui/write?{Q}", json={"path": "a.md", "content": "bonjour"})
    do("POST", f"/api/ui/write?{Q}", json={"path": "a.md", "content": "encore", "fresh": True})
    do("POST", f"/api/ui/write?{Q}", json={"path": "img.bin", "content": "AAEC", "base64": True})
    do("GET", f"/api/ui/text?{Q}&path=a.md")
    do("GET", f"/api/ui/text?{Q}&path=img.bin")
    do("GET", f"/api/ui/text?{Q}&path=absent.md")
    do("GET", f"/api/ui/raw?{Q}&path=a.md")
    for bad in ["../x", "/etc/passwd", ".env", "C:/x", ".git/config"]:
        do("POST", f"/api/ui/write?{Q}", json={"path": bad, "content": "x"})
    do("POST", f"/api/ui/write?{Q}", json={"chemin": "x"})
    do("POST", f"/api/ui/mkdir?{Q}", json={"path": "docs"})
    do("POST", f"/api/ui/mkdir?{Q}", json={"path": "docs"})
    do("POST", f"/api/ui/move?{Q}", json={"from": "a.md", "to": "docs/b.md"})
    do("POST", f"/api/ui/move?{Q}", json={"from": "a (2).md", "to": "docs/b.md"})
    do("POST", f"/api/ui/upload?{Q}&dir=docs", files=[("files", ("c.md", b"c")), ("files", (".env", b"K=1"))])
    do("POST", f"/api/ui/upload?{Q}&unzip=1", files=[("files", ("lot.zip", archive()))])
    do("POST", f"/api/ui/trash?{Q}", json={"path": "docs 2"})
    do("POST", f"/api/ui/trash?{Q}", json={"path": "a (2).md"})
    do("GET", f"/api/ui/files?{Q}")
    do("GET", "/api/ui/chat?project=p1")
    do("GET", "/api/busy")
    do("POST", "/api/ui/space", json={**SPACE, "spaceName": "Site", "brief": None})
    do("GET", f"/api/ui/files?{Q}")
    return seen


def normalize(value, root: str):
    """Ce qui change d'un lancement à l'autre : les dates, les tailles de dossiers et l'emplacement temporaire."""
    if isinstance(value, dict):
        return {k: 0 if k == "at" or (k == "size" and value.get("folder")) else normalize(v, root) for k, v in value.items()}
    if isinstance(value, list):
        return [normalize(v, root) for v in value]
    if isinstance(value, str):
        return re.sub(r"\d\d/\d\d/\d{4} \d\d:\d\d:\d\d", "DATE", value.replace(root, "ROOT"))
    return value


def state(root: Path) -> dict:
    """Ce qui reste sur le disque et dans la base."""
    import sqlite3

    files = {p.relative_to(root / "ws").as_posix(): normalize(p.read_bytes().decode("utf-8", "replace"), str(root))
             for p in sorted((root / "ws").rglob("*")) if p.is_file() and ".corbeille" not in p.parts}
    db = sqlite3.connect(root / "data" / "acrom.db")
    rows = db.execute("select a.path,a.type,a.version,a.deleted,v.version,v.hash,v.author from artefacts a left join artefact_versions v on v.artefact_id=a.id order by 1,4,5").fetchall()
    return {"files": files, "versions": [list(r) for r in rows]}


def run(command: list, port: int, extra: dict) -> tuple:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve()
        env = {**os.environ, "ACROM_DATA": str(root / "data"), "ACROM_WORKSPACE": str(root / "ws"), "ACROM_LOOKOUT_SECONDS": "0", **extra}
        p = subprocess.Popen(command, env=env, cwd=APPS / "api", stdout=subprocess.DEVNULL)
        try:
            base = f"http://127.0.0.1:{port}"
            with httpx.Client(base_url=base, timeout=30, trust_env=False) as c:
                for _ in range(100):
                    try:
                        c.get("/api/health")
                        break
                    except httpx.TransportError:
                        time.sleep(0.1)
                answers = [normalize(a, str(root)) for a in scenario(c)]
            return answers, state(root)
        finally:
            p.terminate()
            p.wait()


def main() -> None:
    subprocess.run(["cargo", "build", "-q", "-p", "ades-engine", "--example", "serve"], cwd=APPS, check=True)
    py = run([sys.executable, "-m", "uvicorn", "acrom.main:app", "--port", "47411", "--log-level", "critical"], 47411, {})
    rs = run([str(APPS / "target/debug/examples/serve")], 47412, {"ADES_PORT": "47412"})
    wrong = 0
    for a, b in zip(py[0], rs[0]):
        if a != b:
            wrong += 1
            print(f"≠ {a[0]}\n  python {a[1]} {json.dumps(a[2], ensure_ascii=False)[:400]}\n  rust   {b[1]} {json.dumps(b[2], ensure_ascii=False)[:400]}")
    for key in py[1]:
        if py[1][key] != rs[1][key]:
            wrong += 1
            print(f"≠ {key}\n  python {json.dumps(py[1][key], ensure_ascii=False)[:1500]}\n  rust   {json.dumps(rs[1][key], ensure_ascii=False)[:1500]}")
    print(f"{len(py[0])} requêtes comparées, {wrong} écarts")
    sys.exit(1 if wrong else 0)


if __name__ == "__main__":
    main()
