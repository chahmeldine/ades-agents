"""Envoie la même suite de requêtes au moteur Python et au moteur Rust, et compare réponses, fichiers et base.
Les agents y parlent à un faux Codex (parity/fake_codex.js) : missions complètes, sans modèle réel.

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


def scenario(c: httpx.Client, source: str) -> list:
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
    do("POST", "/api/ui/one", json={"messages": [{"me": True, "text": "Un site de recettes"}]})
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
    agents(c, do)
    one(c, do, source)
    store(c, do)
    for project in ("p1", "p2", "orbite"):
        do("GET", f"/api/ui/memory?project={project}")
    do("POST", "/api/ui/memory?project=p1", json={"id": "mem_inconnu", "action": "approve"}, headers={"origin": str(c.base_url).rstrip("/")})
    points(c, do)
    onebot(c, do)
    screens(c, do)
    knowledge(c, do)
    plans(c, do)
    return seen


def points(c: httpx.Client, do) -> None:
    """Points de restauration, voix et compétences (sans passer par GitHub)."""
    origin = {"origin": str(c.base_url).rstrip("/")}
    do("GET", "/api/ui/voice")
    do("POST", "/api/ui/voice/transcribe", content=b"son", headers={**origin, "content-type": "audio/webm"})
    do("POST", "/api/ui/snapshots", json={"project": "p1", "cause": "avant essai"}, headers=origin)
    do("POST", "/api/ui/snapshots", json={"project": "p1", "cause": "un Space", "space": "s1"}, headers=origin)
    do("GET", "/api/ui/snapshots?project=p1")
    do("POST", "/api/ui/restore", json={"project": "p1", "id": "pt_inconnu"}, headers=origin)
    do("POST", "/api/skills/save", json={"url": "https://exemple.org/a/b", "content": "---\nname: essai\ndescription: pour voir\n---\nTexte."})
    do("POST", "/api/skills/save", json={"url": "https://github.com/org/depot", "content": "---\nname: Mon Essai !\ndescription: pour voir\n---\nTexte."})


def screens(c: httpx.Client, do) -> None:
    """Tableur, aperçu, relecture et terminal."""
    origin = {"origin": str(c.base_url).rstrip("/"), "x-acrom": "terminal"}
    q = "project=p1&space=s1"
    sheets = [{"name": "Comptes", "rows": [["Nom", "Total"], ["A", "12"], ["=B2", "3.5"]]}]
    do("POST", f"/api/ui/table?{q}", json={"path": "comptes.xlsx", "sheets": sheets})
    do("GET", f"/api/ui/table?{q}&path=comptes.xlsx")
    do("POST", f"/api/ui/table?{q}", json={"path": "liste.csv", "sheets": sheets, "fresh": True})
    do("GET", f"/api/ui/table?{q}&path=liste.csv")
    do("GET", f"/api/ui/text?{q}&path=comptes.xlsx")
    do("GET", f"/api/ui/table?{q}&path=absent.csv")
    do("GET", "/api/ui/preview/p1/s1/liste.csv")
    do("GET", f"/api/ui/rendered?{q}&path=liste.csv")
    do("POST", "/api/ui/review?project=p1", json={"spaces": [{"key": "s1", "name": "Notes", "type": "Office"}]})
    do("GET", f"/api/ui/term?{q}")
    do("POST", f"/api/ui/term?{q}", json={"command": "cd .."}, headers=origin)
    do("POST", f"/api/ui/term?{q}", json={"command": "clear"}, headers=origin)
    do("POST", f"/api/ui/term?{q}", json={"command": "ls"})


def knowledge(c: httpx.Client, do) -> None:
    """Le Space Knowledge : liens, collecte, publication."""
    origin = {"origin": str(c.base_url).rstrip("/")}
    do("POST", "/api/ui/projects", json={"pNew": [{"id": "p9", "name": "Savoir", "blurb": "", "spaces": ["knowledge", "office", "finance"]}]})
    do("POST", "/api/ui/write?project=p9&space=knowledge", json={"path": "index.md", "content": "# Accueil\nVoir [[Guide du produit]] et [[Absent]]. Prix : {{office:tarifs.md#prix}}\n<script>x</script> [piege](javascript:alert(1))"})
    do("POST", "/api/ui/write?project=p9&space=knowledge", json={"path": "guides/guide-du-produit.md", "content": "# Guide du produit\n[[index|Retour]] token=sk-abcdefghijklmnop"})
    do("POST", "/api/ui/write?project=p9&space=office", json={"path": "tarifs.md", "content": "prix : 12 €"})
    do("POST", "/api/ui/write?project=p9&space=finance", json={"path": "comptes.md", "content": "secret"})
    do("GET", "/api/ui/knowledge/graph?project=p9")
    do("GET", "/api/ui/knowledge/links?project=p9&path=index.md")
    do("GET", "/api/ui/knowledge/links?project=p9&path=rien.md")
    do("GET", "/api/ui/knowledge/graph?project=p1")
    do("GET", "/api/ui/knowledge/published?project=p9")
    do("POST", "/api/ui/knowledge/publish", json={"project": "p9"})
    done = c.post("/api/ui/knowledge/publish", json={"project": "p9"}, headers=origin)
    token = done.json().get("token", "")
    do("GET", "/api/ui/knowledge/site?project=p9")
    do("GET", "/docs/inconnu-inconnu-inconnu/")
    do("GET", "/api/ui/missions?project=p9")
    page = c.get(f"/docs/{token}/")
    assert page.status_code == 200 and "<script>" not in page.text and 'href="javascript' not in page.text, page.text
    assert c.get(f"/docs/{token}/guides/guide-du-produit").status_code == 200
    assert "comptes" not in c.get(f"/docs/{token}/").text


def plans(c: httpx.Client, do) -> None:
    """TWO pose un plan : un Space reçoit ce qu'un autre produit, puis une source change."""
    spaces = [{"key": "coding", "name": "Application web", "type": "Coding", "specs": ""}, {"key": "office", "name": "Documents", "type": "Office", "specs": ""}]
    do("POST", "/api/ui/chat", json={"project": "p7", "projectName": "Relais", "space": "", "text": "EN-PLAN : accueil puis reprise", "files": [], "spaces": spaces})
    for _ in range(400):
        if not c.get("/api/ui/chat?project=p7").json()["busy"]:
            break
        time.sleep(0.1)
    do("GET", "/api/ui/chat?project=p7")
    do("GET", "/api/ui/files?project=p7&space=office")
    do("GET", "/api/ui/graph?project=p7")
    do("GET", "/api/ui/stale?project=p7")
    do("POST", "/api/ui/fact?project=p7&space=coding", json={"path": "hello.md", "name": "titre", "action": "retire", "why": "change"}, headers={"origin": str(c.base_url).rstrip("/")})
    do("GET", "/api/ui/stale?project=p7")
    do("GET", "/api/ui/graph?project=p7")
    do("POST", "/api/ui/review?project=p7", json={"spaces": spaces})
    # Publication refusée (un brouillon), puis sans clé dans le Vault : rien ne sort de la machine.
    origin = {"origin": str(c.base_url).rstrip("/")}
    body = {"project": "p8", "projectName": "Vitrine", "text": "Publie", "space": "coding", "spaceName": "Site"}
    do("POST", "/api/ui/publish", json=body, headers=origin)
    do("POST", "/api/ui/write?project=p8&space=coding", json={"path": "index.html", "content": "<h1>Ok</h1>"})
    do("POST", "/api/ui/publish", json=body, headers=origin)
    do("POST", "/api/ui/artefact?project=p8&space=coding", json={"path": "index.html", "action": "stable"}, headers=origin)
    do("GET", "/api/ui/chat?project=p8&space=coding")


def onebot(c: httpx.Client, do) -> None:
    origin = {"origin": str(c.base_url).rstrip("/")}
    spaces = [{"key": "s1", "name": "Notes", "type": "Office", "specs": ""}]
    say = {"project": "p1", "projectName": "Essai", "spaces": spaces, "text": "bonjour"}
    do("GET", "/api/ui/onebot?project=p1")
    do("POST", "/api/ui/onebot/say", json=say, headers=origin)
    do("POST", "/api/ui/onebot/mode", json={"project": "p1", "mode": "guide"}, headers=origin)
    do("POST", "/api/ui/onebot/mode", json={"project": "p1"}, headers=origin)
    do("POST", "/api/ui/onebot/validate", json={"id": "ob_inconnu", "ok": True}, headers=origin)
    do("GET", "/api/ui/onebot?project=p1")


def store(c: httpx.Client, do) -> None:
    """Le Vault et le Store de modèles. Sans réseau vers les fournisseurs : les deux moteurs le disent pareil."""
    origin = {"origin": str(c.base_url).rstrip("/")}
    do("GET", "/api/vault")
    do("POST", "/api/vault", json={"key": "DEEPSEEK_API_KEY", "value": "faux-1"})
    do("POST", "/api/vault", json={"key": "DEEPSEEK_API_KEY", "value": "faux-1"}, headers=origin)
    do("POST", "/api/vault", json={"key": "STRIPE_KEY", "value": "faux-2", "project": "p2"}, headers=origin)
    do("POST", "/api/vault", json={"key": "minuscule", "value": "x"}, headers=origin)
    do("GET", "/api/vault")
    do("GET", "/api/vault/infisical")
    do("GET", "/api/models")
    do("GET", "/api/models?view=catalog&open=open&kinds=conversation,inconnu")
    jev = {"id": "jev/jev", "name": "Jev", "publisher": "jev", "open": False, "hf": "", "context": 0, "priceIn": None, "priceOut": None, "source": "Jev", "kind": "decision"}
    for publisher in ("jev", "openai", "deepseek"):
        do("POST", "/api/models/options", json={"model": {**jev, "publisher": publisher, "source": "OpenRouter"}})
    do("POST", "/api/models/activate", json={"model": {**jev, "source": "OpenRouter"}, "method": "openrouter"})
    do("POST", "/api/models/assign", json={"level": "two", "model": jev})
    do("POST", "/api/models/assign", json={"level": "two", "model": None})
    do("POST", "/api/models/deactivate", json={"id": "jev/jev"})
    do("POST", "/api/modelcard", json={"url": "https://exemple.org/org/modele"})
    do("POST", "/api/modelcard/keep", json={"url": "https://huggingface.co/org/modele"})
    do("POST", "/api/tools/connect", json={"tool": "Été Cloud!", "method": "api", "url": "", "value": ""})
    do("POST", "/api/tools/connect", json={"tool": "Été Cloud!", "method": "api", "url": "", "value": "faux-3"})
    do("POST", "/api/tools/connect", json={"tool": "Serveur", "method": "mcp", "url": "http://non", "value": ""})
    do("POST", "/api/tools/connect", json={"tool": "Figma", "method": "none", "url": "", "value": ""})
    do("GET", "/api/tools")
    do("GET", "/api/vault")


def secrets_of(data: Path) -> dict:
    """Le coffre local, ouvert avec la bibliothèque du moteur Python : les deux moteurs gardent le même format."""
    from cryptography.hazmat.primitives.ciphers.aead import AESGCM

    b = (data / "vault.enc").read_bytes()
    return json.loads(AESGCM((data / "vault.key").read_bytes()).decrypt(b[:12], b[28:] + b[12:28], None))


def one(c: httpx.Client, do, source: str) -> None:
    """ONE : créer un projet, pré-remplir son Brief, importer un dossier, transmettre à un TWO."""
    do("POST", "/api/ui/create", json={"id": "p4", "name": "Carnet", "conversation": ["Un site de recettes"]})
    do("POST", "/api/ui/brief", json={"id": "p4", "since": ""})
    do("POST", "/api/ui/brief", json={"id": "inconnu", "since": ""})
    do("POST", "/api/ui/import-scan", json={"path": source})
    do("POST", "/api/ui/import-scan", json={"path": source + "/absent"})
    do("POST", "/api/ui/import", json={"id": "p5", "name": "Ancien", "path": source, "answers": ["Des clients"]})
    do("POST", "/api/ui/create", json={"id": "../x", "name": "n", "conversation": []})
    do("POST", "/api/ui/projects", json={"pNew": [{"id": "p2", "name": "Orbite", "spaces": ["coding"]}], "spSpec": {"p2|coding": {"obj": "Simple."}}})
    do("POST", "/api/ui/one", json={"messages": [{"me": True, "text": "Où en sont mes projets ?"}]})
    do("POST", "/api/ui/one", json={"messages": [{"me": True, "text": "TRANSMETS à Orbite"}]})
    for _ in range(300):
        if not c.get("/api/ui/chat?project=p2").json()["busy"]:
            break
        time.sleep(0.1)
    do("GET", "/api/ui/chat?project=p2")
    do("GET", "/api/ui/files?project=p4&space=coding")
    do("GET", "/api/ui/files?project=p5&space=legal")
    do("GET", "/api/ui/missions")


def fixture(root: Path) -> None:
    """Un petit projet existant à importer, avec un fichier de secrets qui ne doit ni être copié ni lu."""
    for path, text in {"package.json": json.dumps({"dependencies": {"nuxt": "3"}, "scripts": {"dev": "nuxt"}}), "README.md": "# Ancien\nPar ici token=sk-abcdefghijklmnop",
                       ".env": "API_KEY=valeur-secrete\nexport AUTRE=1", "pages/index.vue": "<p/>", "docs/cgv.md": "Conditions", "logo.svg": "<svg/>",
                       "node_modules/x/index.js": "non"}.items():
        (root / path).parent.mkdir(parents=True, exist_ok=True)
        (root / path).write_text(text, "utf-8")


def turn(c: httpx.Client, do, space: str, text: str) -> None:
    """Un message dans la discussion, puis on attend la fin du tour."""
    body = {"project": "p2", "projectName": "Orbite", "space": space, "text": text, "files": [],
            "spaces": [{"key": "coding", "name": "Application web", "type": "Coding", "specs": "Simple."}]}
    do("POST", "/api/ui/chat", json=body)
    url = f"/api/ui/chat?project=p2{'&space=' + space if space else ''}"
    for _ in range(300):
        if not c.get(url).json()["busy"]:
            break
        time.sleep(0.1)
    do("GET", url)


def agents(c: httpx.Client, do) -> None:
    q = "project=p2&space=coding"
    origin = {"origin": str(c.base_url).rstrip("/")}
    turn(c, do, "coding", "Écris un mot d'accueil.")
    do("GET", f"/api/ui/artefact?{q}&path=hello.md")
    turn(c, do, "coding", "SEULEMENT REPONDRE : qu'y a-t-il ?")
    turn(c, do, "coding", "QUESTION : écris un mot.")
    turn(c, do, "coding", "Un ton chaleureux.")
    turn(c, do, "coding", "RATE puis corrige.")
    turn(c, do, "coding", "Écris un mot, à valider avant.")
    do("POST", f"/api/ui/fact?{q}", json={"path": "hello.md", "name": "titre", "action": "confirm"}, headers=origin)
    do("POST", f"/api/ui/artefact?{q}", json={"path": "hello.md", "action": "stable"}, headers=origin)
    do("POST", f"/api/ui/artefact?{q}", json={"path": "hello.md", "action": "stable"})
    do("POST", f"/api/ui/artefact?{q}", json={"path": "hello.md", "action": "fact", "name": "titre", "value": "Bienvenue"}, headers=origin)
    do("POST", f"/api/ui/artefact?{q}", json={"path": "hello.md", "action": "restore", "version": 1}, headers=origin)
    turn(c, do, "coding", "Écris encore.")
    turn(c, do, "", "Fais un mot d'accueil.")
    do("POST", "/api/ui/protection", json={"project": "p2", "space": "coding", "write": True}, headers=origin)
    do("GET", "/api/ui/protection?project=p2")
    turn(c, do, "coding", "Écris sous protection.")
    do("GET", f"/api/ui/artefact?{q}&path=hello.md")
    do("GET", "/api/ui/missions")


def normalize(value, root: str):
    """Ce qui change d'un lancement à l'autre : les dates, les tailles de dossiers et l'emplacement temporaire."""
    if isinstance(value, dict):
        if value.get("event") == "output_schema":
            value = {**value, "reason": None}  # le contrat coupé à 300 caractères ; il est comparé entier dans les preuves
        clocks = {"sig", "at", "created_at", "ts", "ms", "seconds", "since_start_s", "created_at", "ended_at", "started_at", "verified_at", "validated_at"}
        return {k: (None if v is None else 0) if k in clocks or (k == "size" and value.get("folder")) else normalize(v, root) for k, v in value.items()}
    if isinstance(value, list):
        return [normalize(v, root) for v in value]
    if value in ("Aucune session ChatGPT trouvée.", "Aucun abonnement connecté et autorisé : voir l'écran « Tes abonnements »."):
        return "PAS DE SESSION"  # différence voulue : le moteur Rust n'utilise qu'un abonnement choisi par la personne
    if isinstance(value, str):
        value = value.replace("Acrom s'en sert", "ADÈS s'en sert")  # le nom du produit, voulu
        if value[:1] in "{[":  # du JSON rangé en texte : seuls les espaces diffèrent d'un moteur à l'autre
            try:
                return normalize(json.loads(value), root)
            except ValueError:
                pass
        value = re.sub(r"\d\d/\d\d/\d{4} \d\d:\d\d:\d\d|\d{4}-\d\d-\d\dT[\d:.]+(Z|\+00:00)|\d{4}-\d\d-\d\d \d\d:\d\d(:\d\d)?", "DATE", value.replace(root, "ROOT"))
        return re.sub(r"(?<![0-9a-f])[0-9a-f]{8}(?![0-9a-f])", "ID", value)
    return value


def state(root: Path) -> dict:
    """Ce qui reste sur le disque et dans la base."""
    import sqlite3

    files = {p.relative_to(root / "ws").as_posix(): "(classeur)" if p.suffix == ".xlsx" else normalize(p.read_bytes().decode("utf-8", "replace"), str(root))
             for p in sorted((root / "ws").rglob("*")) if p.is_file() and ".corbeille" not in p.parts}
    db = sqlite3.connect(root / "data" / "acrom.db")
    rows = db.execute("select a.path,a.type,a.version,a.deleted,v.version,v.hash,v.author from artefacts a left join artefact_versions v on v.artefact_id=a.id order by 1,4,5").fetchall()
    facts = db.execute("select a.path,f.name,f.value,f.author,f.status,f.confirmed_by,f.proposal from facts f join artefacts a on a.id=f.artefact_id order by 1,2,3,4,5").fetchall()
    reviews = db.execute("select attempt,verdict,reason,files,criteria from reviews order by rowid").fetchall()
    return {"files": files, "versions": [[*r[:5], "(classeur)" if r[0].endswith(".xlsx") else r[5], r[6]] for r in rows], "vault": secrets_of(root / "data"), "facts": [list(r) for r in facts], "reviews": [normalize([*r[:3], json.loads(r[3]), json.loads(r[4])], str(root)) for r in reviews]}


def run(command: list, port: int, extra: dict, source: str) -> tuple:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve()
        (root / "data").mkdir()
        (root / "data" / "subscriptions.json").write_text('{"allowed":["codex"]}')  # le moteur Rust n'utilise qu'un abonnement choisi
        env = {**os.environ, "ACROM_DATA": str(root / "data"), "ACROM_WORKSPACE": str(root / "ws"), "ACROM_LOOKOUT_SECONDS": "0", "CODEX_HOME": str(root / "codex"),
               "ACROM_CODEX_JS": str(APPS / "engine" / "parity" / "fake_codex.js"), **extra}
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
                answers = [normalize(a, str(root)) for a in scenario(c, source)]
            return answers, state(root)
        finally:
            p.terminate()
            p.wait()


def main() -> None:
    subprocess.run(["cargo", "build", "-q", "-p", "ades-engine", "--example", "serve"], cwd=APPS, check=True)
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp).resolve() / "ancien"
        fixture(source)
        py = run([sys.executable, "-m", "uvicorn", "acrom.main:app", "--port", "47411", "--log-level", "critical"], 47411, {}, str(source))
        rs = run([str(APPS / "target/debug/examples/serve")], 47412, {"ADES_PORT": "47412"}, str(source))
    wrong = 0
    for a, b in zip(py[0], rs[0]):
        if a != b:
            wrong += 1
            x, y = json.dumps(a[2], ensure_ascii=False, sort_keys=True), json.dumps(b[2], ensure_ascii=False, sort_keys=True)
            at = next((i for i, (m, n) in enumerate(zip(x, y)) if m != n), min(len(x), len(y)))
            print(f"≠ {a[0]} (au caractère {at})\n  python {a[1]} {x[max(0, at - 200):at + 300]}\n  rust   {b[1]} {y[max(0, at - 200):at + 300]}")
    for key in py[1]:
        if py[1][key] != rs[1][key]:
            wrong += 1
            print(f"≠ {key}\n  python {json.dumps(py[1][key], ensure_ascii=False)[:1500]}\n  rust   {json.dumps(rs[1][key], ensure_ascii=False)[:1500]}")
    print(f"{len(py[0])} requêtes comparées, {wrong} écarts")
    sys.exit(1 if wrong else 0)


if __name__ == "__main__":
    main()
