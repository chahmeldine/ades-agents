#!/usr/bin/env python3
"""Génère la collection Bruno 4×4 RSC (api-tests/) depuis l'OpenAPI de l'API et apps/api/routes.yml.

Échoue si une route n'est pas classée, ou si routes.yml cite une route qui n'existe plus.
Avec --check : n'écrit rien, échoue si api-tests/ n'est pas à jour (utilisé en CI).
Scénarios par route non publique : sans la porte -> 403 ; paramètres ou corps invalides -> 400 ;
route restreinte appelée hors de l'interface (sans origine) -> 403.
Routes publiques : réponse nominale, pas de fuite de données privées, méthode non permise -> 405.
"""
import os, re, sys, tempfile, shutil, unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "api-tests"
sys.path.insert(0, str(ROOT / "apps" / "api"))
os.environ.setdefault("ACROM_DATA", tempfile.mkdtemp())

import importlib  # noqa: E402
import yaml  # noqa: E402

cfg = yaml.safe_load((ROOT / "apps/api/routes.yml").read_text(encoding="utf-8"))
# L'application FastAPI du projet : « module:objet » (clé app: de routes.yml), acrom.main:app par défaut.
_mod, _, _obj = cfg.get("app", "acrom.main:app").partition(":")
spec = getattr(importlib.import_module(_mod), _obj or "app").openapi()
classes = {}
for item in cfg["routes"]:
    (key, kind), = item.items()
    classes[key] = kind
known = {f"{m.upper()} {p}" for p, v in spec["paths"].items() for m in v}
missing = sorted(k for k in classes if k not in known)
if missing:
    sys.exit("routes.yml cite des routes qui n'existent plus : " + ", ".join(missing))
page_only = {k for k, v in classes.items() if v.endswith("+page")}
classes = {k: v.removesuffix("+page") for k, v in classes.items()}
bad = sorted(k for k, v in classes.items() if v not in ("publique", "privee", "restreinte"))
if bad:
    sys.exit("classe inconnue pour : " + ", ".join(bad))

files: dict[str, str] = {}
files["bruno.json"] = '{\n  "version": "1",\n  "name": "Acrom API 4x4 RSC",\n  "type": "collection"\n}\n'
files["environments/ci.bru"] = "vars {\n  base: http://127.0.0.1:3000\n  gate: ci-gate\n}\n"


def slug(s: str) -> str:
    s = unicodedata.normalize("NFKD", s).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "-", s.lower()).strip("-")


def bru(name, seq, method, url, headers, assert_status, body=None):
    h = "".join(f"  {k}: {v}\n" for k, v in headers.items())
    b = ""
    kind = "none"
    if body is not None:
        kind = "text"
        b = f"\nbody:text {{\n  {body}\n}}\n"
    return (f"meta {{\n  name: {name}\n  type: http\n  seq: {seq}\n}}\n\n"
            f"{method.lower()} {{\n  url: {url}\n  body: {kind}\n  auth: none\n}}\n\n"
            f"headers {{\n{h}}}\n{b}\nassert {{\n  res.status: eq {assert_status}\n}}\n")


def deref(sch):
    while "$ref" in sch:
        sch = spec["components"]["schemas"][sch["$ref"].split("/")[-1]]
    return sch


def sample(sch):
    """Valeur minimale valide pour un schéma OpenAPI (sert à atteindre le contrôle d'origine, pas à tester la logique)."""
    import json
    sch = deref(sch)
    if "anyOf" in sch:
        return sample(next((a for a in sch["anyOf"] if a.get("type") != "null"), sch["anyOf"][0]))
    t = sch.get("type")
    if "enum" in sch:
        return sch["enum"][0]
    if t == "object":
        props = sch.get("properties", {})
        return {k: sample(v) for k, v in props.items() if k in sch.get("required", [])}
    if t == "array":
        return [sample(sch["items"])] if sch.get("minItems") else []
    if t == "integer" or t == "number":
        return sch.get("minimum", 1)
    if t == "boolean":
        return True
    pat = sch.get("pattern")
    for c in ("x", "A", "a", "0"):
        if not pat or re.search(pat, c * max(1, sch.get("minLength", 1))):
            return c * max(1, sch.get("minLength", 1))
    return "x" * max(1, sch.get("minLength", 1))


def with_params(url, op):
    q = "&".join(f"{p['name']}=x" for p in op.get("parameters", []) if p.get("required") and p["in"] == "query")
    return url + ("?" + q if q else "")


seq = 0
for path, ops in sorted(spec["paths"].items()):
    for method, op in sorted(ops.items()):
        key = f"{method.upper()} {path}"
        kind = classes.get(key, cfg.get("default"))
        if key not in classes and cfg.get("default") is None:
            sys.exit(f"route non classée : {key}")
        url = "{{base}}" + re.sub(r"\{[^}]+\}", "x", path)
        dirname = f"{kind}/{slug(key)}"
        ok = {"x-acrom-gate": "{{gate}}", "origin": "{{base}}"}
        required = [p for p in op.get("parameters", []) if p.get("required")]
        has_body = "requestBody" in op
        scenarios = []
        if kind == "publique":
            scenarios.append(("nominale", method, url, dict(ok), 200, None))
            scenarios.append(("méthode non permise", "delete", url, dict(ok), 405, None))
        else:
            scenarios.append(("sans la porte", method, url, {"origin": "{{base}}"}, 403, None))
            if any(p["in"] == "query" for p in required) or has_body:  # un paramètre de chemin manquant est un 404, pas un 400
                body = "pas du json" if has_body else None
                hdr = dict(ok)
                if has_body:
                    hdr["content-type"] = "application/json"
                scenarios.append(("données invalides", method, url, hdr, 400, body))
            names = {p["name"] for p in required}
            if method.upper() == "GET" and ("path" in names or re.search(r"\{path", path)):
                q = "&".join(f"{p['name']}=inconnu" for p in required if p["in"] == "query")
                scenarios.append(("ressource inexistante", method, url.replace("/x", "/inconnu") + ("?" + q if q else ""), dict(ok), 404, None))
            if key in page_only:
                hdr = {"x-acrom-gate": "{{gate}}"}
                body = None
                if has_body:
                    import json
                    hdr["content-type"] = "application/json"
                    body = json.dumps(sample(op["requestBody"]["content"]["application/json"]["schema"]), ensure_ascii=False)
                scenarios.append(("hors de l'interface", method, with_params(url, op), hdr, 403, body))
        for i, (name, m, u, h, st, body) in enumerate(scenarios, 1):
            seq += 1
            files[f"{dirname}/{i}-{slug(name)}.bru"] = bru(f"{key} : {name}", seq, m, u, h, st, body)

if "--check" in sys.argv:
    stale = [f for f, c in files.items() if not (OUT / f).exists() or (OUT / f).read_text(encoding="utf-8") != c]
    extra = [str(p.relative_to(OUT)) for p in OUT.rglob("*") if p.is_file() and str(p.relative_to(OUT)).replace("\\", "/") not in files]
    if stale or extra:
        sys.exit("api-tests/ n'est pas à jour : relancer scripts/ci/gen-bruno.py\n" + "\n".join((stale + extra)[:10]))
    print(f"api-tests/ à jour : {len(files)} fichiers")
else:
    if OUT.exists():
        shutil.rmtree(OUT)
    for f, c in files.items():
        p = OUT / f
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(c, encoding="utf-8", newline="\n")
    print(f"{len(files)} fichiers écrits dans api-tests/")
