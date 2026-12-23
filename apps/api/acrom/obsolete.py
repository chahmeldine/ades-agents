"""Ce qui est confirmé, ce qui ne l'est pas, ce qui est périmé.

Un fact n'est un fact qu'une fois confirmé : ce qu'un agent repère ou écrit reste « en-cours », un candidat. La personne, ou
un agent qui n'est pas celui qui l'a produit, le confirme ; sinon il est refusé et disparaît. Un artefact suit la règle
qu'il avait déjà : brouillon tant qu'il n'est pas validé.

`scan` repère, sans modèle, ce qui est obsolète, avec la raison à chaque fois. Aucune durée, aucun seuil : un élément est
signalé parce qu'un fait précis le rend périmé (une valeur plus récente ailleurs, une source changée, un lien cassé), jamais
parce qu'il est « vieux ».
"""
from . import artefacts as A
from . import protection, reactive, refs
from .db import all_, one

IGNORED = ("resume",)  # le résumé d'un fichier n'est pas une donnée que d'autres citent


def scan(project: str, spaces: list[dict], here: str = "", reader: str | None = None) -> list[dict]:
    """Les éléments à nettoyer. TWO voit tous les Spaces non protégés ; THREE son Space (`here`) et les non protégés."""
    visible = {s["key"] for s in spaces if (s["key"] == here or not refs.protected(project, s["key"]))}
    arts = {a["id"]: a for a in all_("select * from artefacts where project=? and deleted=0", project) if a["space"] in visible}
    out: list[dict] = []

    def add(kind: str, a: dict, why: str, name: str = "") -> None:
        out.append({"kind": kind, "space": a["space"], "path": a["path"], "name": name, "why": why})

    rows = all_("select f.*, a.project from facts f join artefacts a on a.id=f.artefact_id where a.project=? and a.deleted=0 and f.status<>'retired'", project)
    if reader is not None:  # pour un agent : ni les fichiers ni les facts protégés des autres Spaces
        arts = {k: a for k, a in arts.items() if not protection.hidden(project, reader, a["space"], a["path"])}
        rows = [f for f in rows if f["artefact_id"] in arts and not protection.hidden(project, reader, arts[f["artefact_id"]]["space"], arts[f["artefact_id"]]["path"], f["name"])]
    for f in rows:
        a = arts.get(f["artefact_id"])
        if not a or f["name"] in IGNORED:
            continue
        newer = [o for o in rows if o["name"] == f["name"] and o["artefact_id"] != f["artefact_id"] and o["value"] != f["value"] and o["ts"] > f["ts"] and o["artefact_id"] in arts]
        if newer and f["name"].split("_")[0] not in ("email", "telephone", "url", "couleur"):  # un document peut avoir plusieurs adresses ou couleurs
            o = arts[newer[0]["artefact_id"]]
            add("fact", a, f"« {newer[0]['value']} » plus récent dans « {o['path']} » ; celui-ci dit « {f['value']} »", f["name"])
    live = {r["artefact"] for r in all_("select artefact from stale where project=? and resolved is null", project)}
    for a in arts.values():
        if a["id"] in live:
            row = reactive.listing(project, reader)
            why = next((r["why"] for r in row if r["artefact"] == a["id"]), "une source a changé")
            add("artefact", a, f"à revoir : {why}")
    for link in all_("select * from links where project=?", project):
        target = one("select * from artefacts where id=?", link["target"])
        if (not target or target["deleted"]) and link["space"] in visible:
            out.append({"kind": "lien", "space": link["space"], "path": (target or {}).get("path", link["target"]), "name": "", "why": "le fichier visé a été supprimé"})
    for r in all_("select r.*, a.space, a.path from refs r join artefacts a on a.id=r.artefact where r.project=? and a.deleted=0", project):
        if r["space"] in visible:
            found, why = refs.lookup(project, r["space"], r["source_space"], r["source_path"], r["fact"], reader=reader)
            if not found:
                out.append({"kind": "référence", "space": r["space"], "path": r["path"], "name": r["fact"], "why": f"{{{{{r['source_space']}:{r['source_path']}{'#' + r['fact'] if r['fact'] else ''}}}}} : {why}"})
    return out


def to_confirm(project: str, spaces: list[dict], here: str = "") -> list[dict]:
    """Les facts proposés (ou une nouvelle valeur proposée) qui attendent d'être confirmés."""
    visible = {s["key"] for s in spaces if (s["key"] == here or not refs.protected(project, s["key"]))}
    rows = all_("select f.*, a.space, a.path from facts f join artefacts a on a.id=f.artefact_id where a.project=? and a.deleted=0 and f.status<>'retired' and (f.status='en-cours' or f.proposal is not null) and f.name<>'resume' order by a.space, a.path, f.name", project)
    return [{"space": r["space"], "path": r["path"], "name": r["name"], "value": r["proposal"] or r["value"], "was": r["value"] if r["proposal"] else None, "by": r["proposal_by"] or r["author"]}
            for r in rows if r["space"] in visible]


def line(i: dict) -> str:
    where = f"{i['path']}" + (f" · {i['name']}" if i["name"] else "")
    return f"- [{i['kind']}] {i['space']}/{where} : {i['why']}"


def tools(project: str, spaces: list[dict], who: str, space: str = ""):
    """THREE confirme ou refuse dans son Space ; TWO, dans le projet. Un agent ne confirme jamais ce qu'il a produit, ni dans un Space protégé."""
    import os as _os

    from .llm import Tool

    manual = _os.environ.get("ACROM_VALIDATION") == "manual"

    def target(a: dict) -> tuple[dict, str]:
        sp = str(a.get("space") or space)
        art = A.find(project, sp, str(a["path"]))
        if not art or (space and sp != space) or sp not in {s["key"] for s in spaces}:
            raise ValueError("Fichier inconnu, ou hors de ton harnais")
        return art, sp

    def pending(_: dict) -> str:
        rows = [r for r in to_confirm(project, spaces, space) if not protection.hidden(project, space, r["space"], r["path"], r["name"])]
        if space:
            rows = [r for r in rows if r["space"] == space or not refs.protected(project, r["space"])]
        return "\n".join(f"- {r['space']}/{r['path']} · {r['name']} = {r['value']}" + (f" (remplacerait « {r['was']} »)" if r["was"] else "") + f", proposé par {r['by']}" for r in rows) or "Aucun fact en attente."

    def confirm(a: dict) -> str:
        art, sp = target(a)
        if refs.protected(project, sp) or manual:
            raise ValueError("Ce Space est protégé (ou la validation est manuelle) : seule la personne confirme un fact")
        A.confirm_fact(art["id"], str(a["name"]), who)
        return "Confirmé : c'est bien un fact."

    def reject(a: dict) -> str:
        art, sp = target(a)
        A.reject_fact(art["id"], str(a["name"]), who)
        return "Refusé : ce n'est pas un fact de ce fichier (ou pas cette valeur)."

    def old(_: dict) -> str:
        return "\n".join(line(i) for i in scan(project, spaces, space, reader=space)) or "Rien d'obsolète."

    base = {"path": "texte", "name": "texte"}
    out = [Tool("unconfirmed_facts", "Les facts proposés qui attendent d'être confirmés, avec qui les a proposés.", {}, pending),
           Tool("obsolete_items", "Ce qui est obsolète ou cassé dans le projet : facts jamais confirmés, remplacés ou inutilisés, brouillons abandonnés, liens et références cassés, artefacts à revoir.", {}, old),
           Tool("confirm_fact", "Confirme qu'une valeur est bien un fact. Jamais pour un fact que tu as toi-même proposé.", {**base, "space?": "texte"}, confirm),
           Tool("reject_fact", "Refuse un fact proposé : ce n'est pas un fact, ou pas cette valeur.", {**base, "space?": "texte"}, reject)]
    return out
