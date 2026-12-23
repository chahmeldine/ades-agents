"""Mémoire / RAG (architecture, chapitre 7), facultative.

Le périmètre d'abord, puis recherche par le sens (Qdrant) et par les mots (Meilisearch), fusion, résultat court.
L'index est dérivé : il se reconstruit depuis les fichiers.
"""
import base64
import hashlib
import os
import re
import time
from typing import Any, Callable

import httpx

from . import artefacts as A
from . import db
from . import files as F


def _cfg() -> dict:
    e = os.environ.get
    return {"embed": e("ACROM_AGENTS_URL") or "", "meili": e("ACROM_MEILI_URL") or "", "meili_key": e("ACROM_MEILI_KEY") or "",
            "qdrant": e("ACROM_QDRANT_URL") or "", "qdrant_key": e("ACROM_QDRANT_KEY") or "", "index": e("ACROM_RAG_INDEX") or "acrom"}


def enabled() -> bool:
    c = _cfg()
    return bool(c["embed"] and c["meili"] and c["qdrant"])


def _call(url: str, method: str, body: Any = None, headers: dict | None = None) -> Any:
    r = httpx.request(method, url, json=body, headers=headers or {}, timeout=120)
    if r.status_code >= 300:
        raise RuntimeError(f"{r.url.host} {r.status_code} : {r.text[:300]}")
    return r.json()


def _meili(path: str, method: str, body: Any = None) -> Any:
    c = _cfg()
    auth = {"authorization": f"Bearer {c['meili_key']}"}
    r = _call(f"{c['meili']}/indexes/{c['index']}{path}", method, body, auth)
    # Les écritures de Meilisearch sont asynchrones : on attend qu'elles soient cherchables.
    for _ in range(240 if "taskUid" in r else 0):
        t = _call(f"{c['meili']}/tasks/{r['taskUid']}", "GET", None, auth)
        if t["status"] == "succeeded":
            break
        if t["status"] in ("failed", "canceled"):
            raise RuntimeError(f"Meilisearch : {(t.get('error') or {}).get('message') or t['status']}")
        time.sleep(0.25)
    return r


def _qdrant(kind: str, path: str, method: str, body: Any = None) -> Any:
    c = _cfg()
    return _call(f"{c['qdrant']}/collections/{c['index']}-{kind}{path}", method, body, {"api-key": c["qdrant_key"]})


def _embed(kind: str, inputs: list[str]) -> list[list[float]]:
    return _call(f"{_cfg()['embed']}/embed", "POST", {"kind": kind, "inputs": inputs})["vectors"]


def chunks(text: str, size: int = 1200) -> list[str]:
    """Morceaux d'environ 1 200 caractères, coupés aux paragraphes quand il y en a."""
    out: list[str] = []
    current = ""
    for para in re.split(r"\n{2,}", text):
        for i in range(0, max(len(para), 1), size):
            piece = para[i:i + size]
            if current and len(current) + len(piece) > size:
                out.append(current.strip())
                current = ""
            current += piece + "\n\n"
        if len(out) >= 200:
            break
    if current.strip():
        out.append(current.strip())
    return out


def _id(*parts: Any) -> str:
    h = hashlib.sha256("\0".join(map(str, parts)).encode()).hexdigest()
    return f"{h[:8]}-{h[8:12]}-{h[12:16]}-{h[16:20]}-{h[20:32]}"  # Qdrant veut un UUID


def _forget(project: str, space: str, path: str) -> None:
    file = _id(project, space, path)
    _meili("/documents/delete", "POST", {"filter": f'file = "{file}"'})
    flt = {"must": [{"key": "file", "match": {"value": file}}]}
    _qdrant("text", "/points/delete", "POST", {"filter": flt})
    _qdrant("image", "/points/delete", "POST", {"filter": flt})
    db.run("delete from rag_files where project=? and space=? and path=?", project, space, path)


def _add(project: str, space: str, path: str, at: float) -> None:
    full = F.inside(F.space_dir(project, space), path)
    file = _id(project, space, path)
    base = {"file": file, "project": project, "scope": f"{project}/{space}", "space": space, "path": path}
    if F.IMAGE.search(path):
        vector = _embed("clip-image", [base64.b64encode(full.read_bytes()).decode()])[0]
        _qdrant("image", "/points?wait=true", "PUT", {"points": [{"id": file, "vector": vector, "payload": {**base, "text": "(image)"}}]})
    else:
        text = ""
        if not path.lower().endswith(".acrom"):
            try:
                text = F.extract_text(full)[:240_000]
            except Exception:
                pass  # illisible : indexé par son nom
        parts = chunks(f"{path}\n\n{text}")
        ids = [_id(file, i) for i in range(len(parts))]
        for i in range(0, len(parts), 32):
            batch = parts[i:i + 32]
            vectors = _embed("text", batch)
            _qdrant("text", "/points?wait=true", "PUT", {"points": [{"id": ids[i + k], "vector": vectors[k], "payload": {**base, "text": t}} for k, t in enumerate(batch)]})
        _meili("/documents?primaryKey=id", "POST", [{"id": ids[i], **base, "text": t} for i, t in enumerate(parts)])
    db.run("insert into rag_files values(?,?,?,?) on conflict(project,space,path) do update set at=excluded.at", project, space, path, at)


_configured = False


def sync(project: str, space: str) -> None:
    """Seuls les fichiers nouveaux, modifiés ou disparus sont traités."""
    global _configured
    db.run("create table if not exists rag_files(project text, space text, path text, at real, primary key(project, space, path))")
    if not _configured:
        _meili("/settings", "PATCH", {"filterableAttributes": ["file", "scope"], "searchableAttributes": ["path", "text"]})
        _configured = True
    known = {r["path"]: r["at"] for r in db.all_("select path,at from rag_files where project=? and space=?", project, space)}
    files = [e for e in F.listing(F.space_dir(project, space)) if not e["folder"] and e["path"] != "SPACE.md" and e["size"] < 25_000_000][:1500]
    for e in files:
        before = known.pop(e["path"], None)
        if before is not None and abs(before - e["at"]) < 1:
            continue
        if before is not None:
            _forget(project, space, e["path"])
        _add(project, space, e["path"], e["at"])
    for path in known:
        _forget(project, space, path)


def fuse(lists: list[list[dict]], stable: Callable[[str, str], bool], limit: int = 8) -> list[dict]:
    """Fusion par rang (RRF) ; le contenu validé remonte."""
    found: dict[tuple, dict] = {}
    for results in lists:
        for rank, r in enumerate(results):
            key = (r["space"], r["path"], r["text"])
            hit = found.setdefault(key, {"space": r["space"], "path": r["path"], "text": r["text"], "score": 0.0, "stable": stable(r["space"], r["path"])})
            hit["score"] += 1 / (60 + rank)
    return sorted(({**h, "score": h["score"] * (1.25 if h["stable"] else 1)} for h in found.values()), key=lambda h: -h["score"])[:limit]


def search(project: str, spaces: list[str], query: str) -> list[dict]:
    """Cherche dans les Spaces autorisés, et nulle part ailleurs."""
    if not spaces:
        return []
    for s in spaces:
        sync(project, s)
    scopes = [f"{project}/{s}" for s in spaces]
    flt = {"must": [{"key": "scope", "match": {"any": scopes}}]}
    vector, clip = _embed("text", [query])[0], _embed("clip-text", [query])[0]
    sense = _qdrant("text", "/points/search", "POST", {"vector": vector, "filter": flt, "limit": 20, "with_payload": True})
    words = _meili("/search", "POST", {"q": query, "filter": "scope IN [" + ",".join(f'"{s}"' for s in scopes) + "]", "limit": 20})
    images = _qdrant("image", "/points/search", "POST", {"vector": clip, "filter": flt, "limit": 4, "with_payload": True})

    def keep(rows: list[dict]) -> list[dict]:  # même si un index renvoyait autre chose, rien ne sort du périmètre
        return [r for r in rows if r.get("scope") in scopes]

    def stable(space: str, path: str) -> bool:
        a = A.adopt(project, space, path, F.inside(F.space_dir(project, space), path))
        return bool(a) and A.published(a)[1]

    return fuse([keep([p["payload"] for p in sense["result"]]), keep(words["hits"]), keep([p["payload"] for p in images["result"]])], stable)
