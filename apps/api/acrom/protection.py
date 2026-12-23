"""La protection d'un Space, d'un artefact ou d'un fact, en lecture, en écriture ou les deux.

Elle ne dépend pas du type du Space : n'importe quel Space, artefact ou fact peut être protégé, et la personne le décide.
- lecture protégée : les autres Spaces ne le voient pas (ni recherche, ni référence, ni plan) ;
- écriture protégée : rien n'y devient stable et rien n'y est modifié de l'extérieur sans la personne ;
  les agents du Space écrivent des brouillons, qui restent en-cours.
Le plus restrictif gagne : un fact protégé dans un Space libre reste protégé.
Un Space créé avant ce réglage sous les anciens types Legal ou Finance reste protégé tant que la personne ne l'a pas changé.
"""
import re

from . import files as F
from .db import all_, one, run
from .spacetypes import LEGACY_PROTECTED


def _legacy(project: str, space: str, type_: str = "") -> bool:
    if LEGACY_PROTECTED.search(space) or LEGACY_PROTECTED.search(type_ or ""):
        return True
    f = F.space_dir(project, space) / "SPACE.md"
    m = re.search(r"Type : (.+)", f.read_text("utf-8")[:400]) if f.exists() else None
    return bool(m and LEGACY_PROTECTED.search(m.group(1)))


def level(project: str, space: str, type_: str = "") -> dict:
    """Le réglage du Space lui-même : {"read": bool, "write": bool}."""
    row = one("select r,w from protection where project=? and space=? and path='' and fact=''", project, space)
    if row:
        return {"read": bool(row["r"]), "write": bool(row["w"])}
    both = _legacy(project, space, type_)
    return {"read": both, "write": both}


def annotate(project: str, spaces: list[dict]) -> list[dict]:
    """Pose le réglage de chaque Space dans sa description, pour que les outils le lisent sans retourner à la base."""
    for s in spaces:
        s["protect"] = level(project, s["key"], s.get("type", ""))
    return spaces


def _knowledge(project: str) -> None:
    """Une protection qui change : le Space Knowledge reprend ce qu'il a le droit de montrer (retire les pages d'un Space devenu protégé)."""
    try:
        from . import knowledge

        knowledge.auto(project, "")
    except Exception:
        pass


def set_(project: str, space: str, read: bool, write: bool, path: str = "", fact: str = "") -> dict:
    if fact and not path:
        raise ValueError("Un fact se protège avec son fichier")
    run("insert into protection(project,space,path,fact,r,w) values(?,?,?,?,?,?) on conflict(project,space,path,fact) do update set r=excluded.r, w=excluded.w",
        project, space, path, fact, int(read), int(write))
    _knowledge(project)
    return {"project": project, "space": space, "path": path, "fact": fact, "read": read, "write": write}


def clear(project: str, space: str, path: str = "", fact: str = "") -> None:
    run("delete from protection where project=? and space=? and path=? and fact=?", project, space, path, fact)
    _knowledge(project)


def listing(project: str) -> list[dict]:
    return [{"space": r["space"], "path": r["path"], "fact": r["fact"], "read": bool(r["r"]), "write": bool(r["w"])}
            for r in all_("select space,path,fact,r,w from protection where project=? order by space,path,fact", project)]


def locked(project: str, space: str, mode: str, path: str = "", fact: str = "", type_: str = "") -> bool:
    """Vrai si le Space, le fichier ou le fact est protégé pour ce mode ("read" ou "write")."""
    col = "r" if mode == "read" else "w"
    if level(project, space, type_)[mode]:
        return True
    if path and one(f"select 1 from protection where project=? and space=? and path=? and fact='' and {col}=1", project, space, path):
        return True
    return bool(fact and path and one(f"select 1 from protection where project=? and space=? and path=? and fact=? and {col}=1", project, space, path, fact))


def canonical(project: str, space: str, path: str) -> str:
    """Le nom unique d'un fichier dans son Space : « ./a.md » et « x/../a.md » désignent « a.md »."""
    folder = F.space_dir(project, space)
    return F.inside(folder, path).relative_to(folder.resolve()).as_posix()


def hidden(project: str, reader: str, space: str, path: str = "", fact: str = "") -> bool:
    """La décision d'accès en lecture : vrai si le Space `reader` ne doit pas voir ce Space, ce fichier ou ce fact.
    Un Space voit toujours le sien ; `reader` vide (TWO, publication) ne possède aucun Space."""
    return reader != space and locked(project, space, "read", path, fact)


def moved(project: str, space: str, src: str, dst: str) -> None:
    """Un fichier ou un dossier renommé garde sa protection."""
    for r in all_("select path,fact from protection where project=? and space=? and path<>''", project, space):
        if r["path"] == src or r["path"].startswith(src + "/"):
            run("update or replace protection set path=? where project=? and space=? and path=? and fact=?", dst + r["path"][len(src):], project, space, r["path"], r["fact"])
