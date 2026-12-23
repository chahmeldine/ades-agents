"""Avant de lancer une tâche : que risque-t-elle d'impacter parmi ce qui tourne déjà ?

Pas de plafond ni de règle « un Space à la fois ». On regarde seulement deux choses :
  - la même demande : une tâche semblable est déjà en cours dans ce Space, on ne la refait pas, on attend celle-là ;
  - le même fichier : une tâche en cours travaille sur un fichier que celle-ci va aussi écrire, on attend qu'elle ait fini.
Tout le reste tourne en même temps, dans le même Space comme dans des Spaces différents.
"""
import re

from .db import all_

FILE = re.compile(r"[\w][\w./-]*\.(?:md|txt|html?|css|js|mjs|ts|vue|py|json|csv|svg|png|jpe?g|webp|pdf|docx?|xlsx?)\b", re.I)
SAME = 0.6  # part de mots communs au-delà de laquelle deux demandes sont la même
ALIVE = ("doing", "waiting", "asking")


def _own(task: str) -> str:
    """La demande elle-même, sans les données venues d'autres Spaces ni le contexte ajouté."""
    return re.split(r"\n\nInformations venues d'autres Spaces", task)[0][:400]


def _words(text: str) -> set[str]:
    return {w for w in re.findall(r"\w{4,}", text.lower())}


def _files(text: str) -> set[str]:
    return {f.lower().rsplit("/", 1)[-1] for f in FILE.findall(text)}


def between(a: str, b: str, same_space: bool) -> str:
    """Pourquoi ces deux tâches ne doivent pas tourner ensemble, ou « »."""
    a, b = _own(a), _own(b)
    shared = _files(a) & _files(b)
    if shared:
        return f"le même fichier : {', '.join(sorted(shared))}"
    wa, wb = _words(a), _words(b)
    if same_space and len(wa) >= 3 and len(wb) >= 3 and len(wa & wb) / len(wa | wb) >= SAME:
        return "la même demande"
    return ""


def check(project: str, agent: str, task: str) -> dict | None:
    """La mission en cours qui gêne cette tâche, avec la raison ; rien si la voie est libre."""
    for m in all_("select id,agent_name,task from missions where project_id=? and level='three' and status in ('doing','waiting','asking')", project):
        why = between(task, m["task"] or "", m["agent_name"] == agent)
        if why:
            return {"mission": m["id"], "why": why}
    return None
