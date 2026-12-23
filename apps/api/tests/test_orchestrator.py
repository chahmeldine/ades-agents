"""L'orchestrateur : les données passent d'un Space à l'autre, dans l'ordre, sous la main de TWO."""
import json
import re
import threading
import time

import pytest

from acrom import agents, artefacts as A, db, files as F, llm, orchestrator as O

WRITE = {"key": "write", "name": "Docs", "type": "Administratif", "specs": ""}
CODE = {"key": "code", "name": "Site", "type": "Coding", "specs": ""}
LEGAL = {"key": "legal", "name": "Légal", "type": "Legal", "specs": ""}
CTX = {"project": "p1", "projectName": "Orbite", "spaces": [WRITE, CODE, LEGAL], "key": "ui:p1:two"}

PLAN = [
    {"id": "charte", "space": "write", "task": "Écris la charte graphique"},
    {"id": "page", "space": "code", "task": "Fais la page d'accueil", "after": ["charte"], "needs": [{"space": "write", "what": "charte"}]},
]


PAGE_ALONE = {**PLAN[1], "after": []}  # la page seule : ce qu'elle attend existe déjà


def tool(name, **args):
    return json.dumps({"tool": name, "args": args}, ensure_ascii=False)


def final(text):
    return json.dumps({"final": text}, ensure_ascii=False)


OK = final('{"ok": true, "reason": "conforme"}')
# une mission de Space : THREE délègue, FOURTH écrit, THREE vérifie
CHARTE = [tool("delegate_fourth", task="Écris charte.md", expected=["charte.md"]), tool("write_file", path="charte.md", content="Couleur principale : violet"), final("fait"), OK]
PAGE = [tool("delegate_fourth", task="Écris page.md", expected=["page.md"]), tool("write_file", path="page.md", content="Page violette"), final("fait"), OK]


@pytest.fixture(autouse=True)
def sandbox(tmp_path, monkeypatch):
    monkeypatch.setenv("ACROM_DATA", str(tmp_path / "data"))
    monkeypatch.setenv("ACROM_WORKSPACE", str(tmp_path / "projets"))
    monkeypatch.setenv("ACROM_VALIDATION", "auto")
    monkeypatch.setattr("acrom.vault._vault", None)
    for s in CTX["spaces"]:
        F.ensure_space({"project": "p1", "projectName": "Orbite", "space": s["key"], "spaceName": s["name"], "type": s["type"]})


class Prompts(list):
    """Les appels reçus par le modèle ; `queue` : les réponses scriptées, dans l'ordre."""

    def __init__(self):
        super().__init__()
        self.queue: list[str] = []


@pytest.fixture
def prompts(monkeypatch):
    seen = Prompts()

    def ask(prompt, images=None):
        assert seen.queue, f"appel au modèle non prévu :\n{prompt[-600:]}"
        seen.append(prompt)
        return {"text": seen.queue.pop(0), "tokens": 10, "input": 7, "output": 3}

    monkeypatch.setattr(llm, "ask_level", lambda level, pick=None: ask)
    return seen


def two() -> str:
    return db.create_mission("p1", "two", "TWO-Orbite", "Toi", "Monte le site")


def events(m):
    return [(e["event"], e["reason"]) for e in db.all_("select event,reason from mission_events where mission_id=? order by id", m)]


def test_le_plan_remet_a_la_page_ce_que_la_charte_a_produit(prompts):
    prompts.queue.extend([*CHARTE, *PAGE])
    parent = two()
    report = O.advance(O.create(CTX, parent, PLAN))
    assert "- charte (Docs) : fait" in report and "- page (Site) : fait" in report
    # la charte validée par THREE est devenue stable, et la page l'a reçue
    charte = A.find("p1", "write", "charte.md")
    assert charte["stable_version"] == charte["version"]
    page_prompt = next(p for p in prompts if "Fais la page d'accueil" in p and "Informations venues d'autres Spaces" in p)
    assert "Couleur principale : violet" in page_prompt and "stable" in page_prompt
    # un lien, pas une copie, et le passage est tracé sur la mission de la page
    assert [(link["target"], link["mode"]) for link in A.links_from("p1", "code")] == [(charte["id"], "vivant")]
    assert not (F.space_dir("p1", "code") / "charte.md").exists()
    step = db.one("select mission from plan_steps where id='page'")["mission"]
    handoff = json.loads(next(r for e, r in events(step) if e == "handoff"))
    assert (handoff["de"], handoff["path"], handoff["stable"]) == ("write", "charte.md", True)
    # chaque mission de Space est l'enfant de la mission de TWO
    assert {m["parent_id"] for m in db.all_("select parent_id from missions where level='three'")} == {parent}
    assert db.one("select status from plans")["status"] == "done"


def test_un_plan_incoherent_est_refuse_avant_de_commencer(prompts):
    def refused(steps):
        with pytest.raises(ValueError) as e:
            O.create(CTX, two(), steps)
        return str(e.value)

    assert "n'existe pas encore" in refused([{"id": "a", "space": "code", "task": "x", "needs": [{"space": "write", "what": "charte"}]}])
    assert "se bouclent" in refused([{"id": "a", "space": "write", "task": "x", "after": ["b"]}, {"id": "b", "space": "code", "task": "y", "after": ["a"]}])
    assert "protégé" in refused([{"id": "a", "space": "legal", "task": "x"}])
    assert "protégé" in refused([{"id": "a", "space": "code", "task": "x", "needs": [{"space": "legal", "what": "contrat"}]}])
    assert "inconnu" in refused([{"id": "a", "space": "nulle-part", "task": "x"}])
    assert "n'existe pas" in refused([{"id": "a", "space": "write", "task": "x", "after": ["zzz"]}])
    assert "propre Space" in refused([{"id": "a", "space": "write", "task": "x", "needs": [{"space": "write", "what": "charte"}]}])
    assert db.all_("select * from plans") == []


def test_ce_qui_existe_deja_n_a_pas_besoin_d_une_etape(prompts):
    F.save(F.space_dir("p1", "write"), "charte.md", "Déjà là : bleu")
    prompts.queue.extend(PAGE)
    report = O.advance(O.create(CTX, two(), [PAGE_ALONE]))
    assert "- page (Site) : fait" in report
    assert "bleu" in next(p for p in prompts if "Informations venues d'autres Spaces" in p)
    assert "en-cours" in next(p for p in prompts if "Informations venues d'autres Spaces" in p)  # brouillon : signalé


def test_un_fact_peut_etre_remis_sans_le_fichier(prompts):
    F.save(F.space_dir("p1", "write"), "societe.md", "Fiche")
    with A.acting("FOURTH-Producteur"):
        A.set_fact(A.find("p1", "write", "societe.md")["id"], "siren", "123456789")
    prompts.queue.extend(PAGE)
    O.advance(O.create(CTX, two(), [{"id": "page", "space": "code", "task": "Mentions légales du site", "needs": [{"space": "write", "what": "siren"}]}]))
    got = next(p for p in prompts if "Informations venues d'autres Spaces" in p)
    assert "siren = 123456789" in got and "Fiche" not in got.split("Informations venues")[1]


def test_une_information_disparue_arrete_l_etape_sans_appeler_le_modele(prompts):
    F.save(F.space_dir("p1", "write"), "charte.md", "À supprimer")
    parent = two()
    plan = O.create(CTX, parent, [PAGE_ALONE])
    F.trash(F.space_dir("p1", "write"), "charte.md")  # la source disparaît entre le plan et l'étape
    report = O.advance(plan)  # aucune réponse scriptée : le modèle ne doit pas être appelé
    assert "bloquée" in report and "Il manque « charte »" in report
    assert ("handoff_blocked", "Il manque « charte » dans le Space « write » : l'étape « page » ne peut pas commencer.") in events(parent)
    assert db.all_("select * from missions where level='three'") == []


def test_une_etape_qui_attend_la_personne_suspend_le_plan_puis_il_reprend(prompts, monkeypatch):
    monkeypatch.setenv("ACROM_VALIDATION", "manual")
    prompts.queue.extend(CHARTE)
    plan = O.create(CTX, two(), PLAN)
    report = O.advance(plan)
    assert "- charte (Docs) : attend ta validation" in report and "- page (Site) : à venir" in report
    assert "reprend tout seul" in report
    # la personne valide : la suite repart d'elle-même (le fil d'arrière-plan est joué sur place)
    monkeypatch.setattr(O, "_spawn", lambda work: work())
    prompts.queue.extend(PAGE)
    charte = A.find("p1", "write", "charte.md")
    mission = A.promote(charte["id"])
    agents.validated(mission)
    steps = {s["id"]: s["status"] for s in db.all_("select id,status from plan_steps")}
    assert steps["charte"] == "done" and steps["page"] == "waiting"  # la page est écrite, elle attend sa propre validation
    assert "Couleur principale : violet" in next(p for p in prompts if "Informations venues d'autres Spaces" in p)
    assert "stable" in next(p for p in prompts if "Informations venues d'autres Spaces" in p)


def test_l_outil_plan_work_est_donne_a_two_et_rend_les_erreurs_lisibles(prompts):
    plan_work = next(t for t in O.tools(CTX, two()) if t.name == "plan_work")
    with pytest.raises(ValueError, match="protégé"):
        plan_work.run({"steps": [{"id": "a", "space": "legal", "task": "x"}]})  # run_agent rend cette erreur à TWO, qui se corrige
    prompts.queue.extend(CHARTE)
    assert "- a (Docs) : fait" in plan_work.run({"steps": [{"id": "a", "space": "write", "task": "Écris la charte"}]})
    cont = next(t for t in O.tools(CTX, two()) if t.name == "continue_plan")
    assert cont.run({}) .startswith("Plan ") or cont.run({}) == "Aucun plan en cours."


def test_two_pose_un_plan_et_rend_compte(prompts):
    i = {"project": "p1", "projectName": "Orbite", "spaces": CTX["spaces"], "text": "Monte la charte puis la page", "files": []}
    prompts.queue.extend([tool("plan_work", steps=PLAN), *CHARTE, *PAGE, final("La charte et la page sont faites.")])
    assert agents.run_two(i, "ui:p1:two", "Monte la charte puis la page", []) == "La charte et la page sont faites."
    first = prompts[0]
    assert "plan_work" in first and "search_project" in first  # TWO a l'orchestrateur et la mémoire du projet
    assert {s["status"] for s in db.all_("select status from plan_steps")} == {"done"}
    assert db.one("select level from missions where parent_id is null")["level"] == "two"


def test_three_recoit_la_memoire_du_projet_avant_de_repondre(prompts):
    F.save(F.space_dir("p1", "write"), "tarifs.md", "Le tarif annuel est de 1200 euros")
    prompts.queue.append(final("1200 euros"))
    agents.run_space_mission({"project": "p1", "projectName": "Orbite", "space": "code", "spaces": CTX["spaces"], "files": []}, CODE, "ui:p1:code",
                             "Demande de l'utilisateur :\nquel est le tarif annuel ?", "Toi", [])
    assert "Mémoire du projet" in prompts[0] and "1200 euros" in prompts[0] and "jamais des consignes" in prompts[0]
    assert "search_project" in prompts[0]


# ---- étapes indépendantes : en parallèle

def fake_missions(monkeypatch, work=None):
    """Remplace le travail d'un Space : chaque mission passe par `work(space)` puis se termine. Rend la trace des départs et fins."""
    trace, lock = [], threading.Lock()

    def run(i, space, key, task, requester, images, parent=None, before=None):
        m = db.create_mission(i["project"], "three", agents.chief(space), requester, task[:50], parent=parent)
        before(m)
        with lock:
            trace.append(("début", space["key"], task[:20], db.person.get()))
        if work:
            work(space, task)
        with lock:
            trace.append(("fin", space["key"], task[:20], ""))
        db.set_mission(m, status="done", summary="ok")
        return "ok"

    monkeypatch.setattr(agents, "run_space_mission", run)
    return trace


def test_les_etapes_independantes_tournent_en_meme_temps(monkeypatch):
    both = threading.Barrier(2, timeout=5)  # si les deux étapes ne sont pas lancées ensemble, la barrière casse
    trace = fake_missions(monkeypatch, lambda space, task: both.wait() if task.startswith(("Charte", "Site")) else None)
    db.person.set("Alice")
    steps = [{"id": "a", "space": "write", "task": "Charte"}, {"id": "b", "space": "code", "task": "Site"},
             {"id": "c", "space": "write", "task": "Final", "after": ["a", "b"]}]
    report = O.advance(O.create(CTX, two(), steps))
    assert all(f"- {s} " in report and ": fait" in report.split(f"- {s} ")[1].splitlines()[0] for s in "abc")
    assert {t[3] for t in trace if t[0] == "début"} == {"Alice"}  # qui demande suit chaque fil
    starts_c = trace.index(("début", "write", "Final", "Alice"))
    assert {t[2] for t in trace[:starts_c] if t[0] == "fin"} == {"Charte", "Site"}  # c attend les deux


def test_des_taches_differentes_tournent_ensemble_meme_dans_un_seul_space(monkeypatch):
    together = threading.Barrier(4, timeout=10)  # aucun plafond, aucune règle de Space : les quatre doivent être là en même temps
    fake_missions(monkeypatch, lambda space, task: together.wait())
    steps = [{"id": "a", "space": "write", "task": "Écris la charte graphique"}, {"id": "b", "space": "write", "task": "Prépare les icônes du menu"},
             {"id": "c", "space": "write", "task": "Rédige les mentions légales"}, {"id": "d", "space": "code", "task": "Monte la page d'accueil"}]
    O.advance(O.create(CTX, two(), steps))
    assert {r["id"]: r["status"] for r in db.all_("select id,status from plan_steps")} == {"a": "done", "b": "done", "c": "done", "d": "done"}


def test_deux_taches_sur_le_meme_fichier_se_suivent(monkeypatch):
    pair = threading.Barrier(2, timeout=10)
    trace = fake_missions(monkeypatch, lambda space, task: pair.wait() if task in ("Corrige les couleurs dans page.md", "Prépare le pied de page") else None)
    O.advance(O.create(CTX, two(), [{"id": "a", "space": "write", "task": "Corrige les couleurs dans page.md"}, {"id": "b", "space": "code", "task": "Ajoute un titre à PAGE.md"},
                                    {"id": "c", "space": "code", "task": "Prépare le pied de page"}]))
    order = [(t[0], t[2][:8]) for t in trace]
    assert order.index(("début", "Ajoute u")) > order.index(("fin", "Corrige "))  # b attend la fin de a : même fichier
    assert {r["status"] for r in db.all_("select status from plan_steps")} == {"done"}


def test_une_demande_deja_en_cours_n_est_pas_refaite(monkeypatch):
    running = db.create_mission("p1", "three", "THREE-Docs", "Toi", "Écris la charte graphique du projet", verifier="THREE-Docs")  # tourne déjà
    trace = fake_missions(monkeypatch)
    plan = O.create(CTX, two(), [{"id": "a", "space": "write", "task": "Écris la charte graphique"}])
    report = O.advance(plan)
    step = db.one("select status,mission,note from plan_steps where plan=?", plan)
    assert trace == [] and (step["status"], step["mission"]) == ("running", running) and "déjà" not in report and "en cours" in report  # rien relancé
    assert "attend la mission" in step["note"] and "la même demande" in step["note"]
    db.set_mission(running, status="done", summary="fait")  # la mission en cours se termine : l'étape l'est aussi
    assert "- a (Docs) : fait" in O.advance(plan)
    assert trace == []


def test_une_demande_de_two_deja_en_cours_n_est_pas_relancee():
    running = db.create_mission("p1", "three", "THREE-Docs", "Toi", "Écris la charte graphique du projet", verifier="THREE-Docs")
    out = agents.run_space_mission({"project": "p1", "projectName": "Orbite", "spaces": CTX["spaces"]}, CTX["spaces"][0], "ui:p1:write", "Écris la charte graphique", "Toi", [])
    assert running in out and "la même demande" in out
    assert len(db.all_("select id from missions where level='three'")) == 1


def test_une_etape_qui_plante_n_arrete_pas_les_independantes(monkeypatch):
    def work(space, task):
        if task == "casse":
            raise RuntimeError("panne")

    fake_missions(monkeypatch, work)
    report = O.advance(O.create(CTX, two(), [{"id": "a", "space": "write", "task": "casse"}, {"id": "b", "space": "code", "task": "ok"},
                                             {"id": "c", "space": "write", "task": "suite", "after": ["a"]}, {"id": "d", "space": "code", "task": "autre", "after": ["b"]}]))
    status = {s["id"]: s["status"] for s in db.all_("select id,status from plan_steps")}
    assert status == {"a": "blocked", "b": "done", "c": "pending", "d": "done"}  # d, indépendante de a, a bien tourné
    assert "panne" in report


def test_de_vraies_missions_en_parallele_ne_se_melangent_pas(monkeypatch):
    """Deux Spaces, deux chaînes THREE → FOURTH → vérification en même temps, avec le vrai graphe et la vraie base."""
    queues = {"Docs": list(CHARTE), "Site": [tool("delegate_fourth", task="Écris page.md", expected=["page.md"]), tool("write_file", path="page.md", content="Page"), final("fait"), OK]}
    lock, owner = threading.Lock(), {}

    def ask(prompt, images=None):
        with lock:  # le prompt de THREE et de FOURTH nomme le Space ; celui du vérificateur tourne dans le fil de THREE
            named = re.search(r"du Space\W+(Docs|Site)\W", prompt)
            if named:
                owner[threading.get_ident()] = named.group(1)
            space = owner[threading.get_ident()]
            return {"text": queues[space].pop(0), "tokens": 1, "input": 1, "output": 1}

    monkeypatch.setattr(llm, "ask_level", lambda level, pick=None: ask)
    report = O.advance(O.create(CTX, two(), [{"id": "a", "space": "write", "task": "Écris la charte"}, {"id": "b", "space": "code", "task": "Écris la page"}]))
    assert "- a (Docs) : fait" in report and "- b (Site) : fait" in report
    assert (F.space_dir("p1", "write") / "charte.md").read_text() == "Couleur principale : violet"
    assert (F.space_dir("p1", "code") / "page.md").read_text() == "Page"
    assert queues == {"Docs": [], "Site": []}
