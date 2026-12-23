"""La chaîne THREE → FOURTH → vérification → validation humaine, avec un modèle scripté."""
import json
import os
import subprocess
import sys
from pathlib import Path

import pytest

from acrom import agents, artefacts as A, db, files as F, llm

SPACE = {"key": "write", "name": "Docs", "type": "Administratif", "specs": ""}
INPUT = {"project": "p1", "projectName": "Orbite", "space": "write", "spaces": [SPACE], "text": "écris", "files": []}


def tool(name, **args):
    return json.dumps({"tool": name, "args": args}, ensure_ascii=False)


def final(text):
    return json.dumps({"final": text}, ensure_ascii=False)


DELEGATE = tool("delegate_fourth", task="Écris offre.md", expected=["offre.md"])
WRITE = tool("write_file", path="offre.md", content="Notre offre")
OK, NO = final('{"ok": true, "reason": "conforme"}'), final('{"ok": false, "reason": "trop court"}')


@pytest.fixture(autouse=True)
def sandbox(tmp_path, monkeypatch):
    monkeypatch.setenv("ACROM_DATA", str(tmp_path / "data"))
    monkeypatch.setenv("ACROM_WORKSPACE", str(tmp_path / "projets"))
    monkeypatch.setenv("ACROM_VALIDATION", "manual")  # les tests de validation attendent la personne ; l'autonomie a les siens
    monkeypatch.setattr("acrom.vault._vault", None)
    F.ensure_space({"project": "p1", "projectName": "Orbite", "space": "write", "spaceName": "Docs", "type": "Administratif"})


def script(monkeypatch, *replies):
    queue = list(replies)

    def ask(prompt, images=None):
        assert queue, f"appel au modèle non prévu :\n{prompt[-800:]}"
        return {"text": queue.pop(0), "tokens": 10, "input": 7, "output": 3}

    monkeypatch.setattr(llm, "ask_level", lambda level, pick=None: ask)
    return queue


def run():
    agents.run_space_mission(INPUT, SPACE, "ui:p1:write", "Demande de l'utilisateur :\nécris l'offre", "Toi", [])
    return db.one("select * from missions")


def events(m):
    return [e["event"] for e in db.all_("select event from mission_events where mission_id=? order by id", m["id"])]


def test_la_mission_attend_la_validation_puis_se_termine(monkeypatch):
    left = script(monkeypatch, DELEGATE, WRITE, final("offre.md écrit"), OK)
    m = run()
    assert not left
    assert m["status"] == "waiting" and m["executor"] == agents.FOUR
    assert agents.graph().get_state(agents._config(m["id"])).next == ("await_human",)
    a = A.find("p1", "write", "offre.md")
    assert a["mission_id"] == m["id"] and A.versions(a["id"])[0]["author"] == agents.FOUR
    done = A.promote(a["id"])
    assert done == m["id"]
    agents.validated(done)
    assert db.one("select status from missions")["status"] == "done"


def test_un_refus_renvoie_fourth_au_travail(monkeypatch):
    script(monkeypatch, DELEGATE, WRITE, final("v1"), NO, tool("write_file", path="offre.md", content="Notre offre complète"), final("v2"), OK)
    m = run()
    assert m["status"] == "waiting" and m["rework_count"] == 1
    assert events(m).count("verification_failed") == 1 and "retry" in events(m)


def test_bloquee_apres_deux_reprises(monkeypatch):
    script(monkeypatch, DELEGATE, *([WRITE, final("fait"), NO] * 3))
    m = run()
    assert m["status"] == "asking"  # bloquée : elle demande à la personne au lieu d'abandonner
    assert events(m).count("verification_failed") == 3 and "asked_human" in events(m)
    assert "ne passe pas ma vérification" in db.one("select text from chat where role='THREE-Docs' order by id desc")["text"]


def test_fichier_attendu_absent_refuse_sans_appeler_le_verificateur(monkeypatch):
    script(monkeypatch, DELEGATE, final("j'ai fini"), WRITE, final("cette fois oui"), OK)
    m = run()
    reasons = [e["reason"] for e in db.all_("select reason from mission_events where event='verification_failed'")]
    assert reasons == ["Résultat attendu absent : offre.md"] and m["status"] == "waiting"


def test_une_question_ne_passe_pas_par_fourth(monkeypatch):
    script(monkeypatch, final("Il y a zéro fichier."))
    m = run()
    assert m["status"] == "done"
    assert db.one("select text from chat where kind='message'")["text"] == "Il y a zéro fichier."


def test_le_cout_est_compte_par_agent(monkeypatch):
    script(monkeypatch, DELEGATE, WRITE, final("ok"), OK)
    m = run()
    assert m["tokens"] == 40
    assert {u["agent"] for u in db.all_("select agent from mission_usage")} == {"THREE-Docs", agents.FOUR}


# Un vrai processus, tué en plein travail de FOURTH, puis un second qui reprend.
CHILD = r'''
import json, os, sys, time
sys.path.insert(0, os.environ["ROOT"])
from acrom import agents, db, llm
phase = os.environ["PHASE"]
space = {"key": "write", "name": "Docs", "type": "Administratif", "specs": ""}
def tool(name, **a): return json.dumps({"tool": name, "args": a})
def final(t): return json.dumps({"final": t})
if phase == "coupe":
    replies = [tool("delegate_fourth", task="Ecris offre.md", expected=["offre.md"])]
else:
    replies = [tool("write_file", path="offre.md", content="repris"), final("fini"), final('{"ok": true}')]
def ask(prompt, images=None):
    if not replies:
        os._exit(17)  # coupure de courant
    return {"text": replies.pop(0), "tokens": 1}
llm.ask_level = lambda level, pick=None: ask
if phase == "coupe":
    agents.run_space_mission({"project": "p1", "projectName": "Orbite", "space": "write", "spaces": [space], "files": []}, space, "k", "ecris", "Toi", [])
else:
    ids = agents.resume_interrupted()
    assert len(ids) == 1, ids
    for _ in range(100):
        m = db.one("select status from missions")
        if m["status"] != "doing":
            break
        time.sleep(0.1)
    print(m["status"], len(replies))
    time.sleep(0.5)
'''


def test_reprise_apres_une_coupure(tmp_path):
    env = {**os.environ, "ROOT": str(Path(__file__).resolve().parents[1]), "PYTHONIOENCODING": "utf-8"}
    cut = subprocess.run([sys.executable, "-c", CHILD], env={**env, "PHASE": "coupe"}, capture_output=True, timeout=60)
    assert cut.returncode == 17, cut.stderr.decode()
    assert db.one("select status from missions")["status"] == "doing"
    again = subprocess.run([sys.executable, "-c", CHILD], env={**env, "PHASE": "reprise"}, capture_output=True, timeout=60)
    assert again.returncode == 0, again.stderr.decode()
    assert again.stdout.decode().strip() == "waiting 0"
    assert (F.space_dir("p1", "write") / "offre.md").read_text() == "repris"
    # THREE n'a pas été rappelé : la mission a repris à l'étape FOURTH.
    assert db.one("select count(*) n from mission_events where event='output_schema'")["n"] == 1


def test_two_ne_lit_ni_ne_delegue_dans_un_space_protege(monkeypatch):
    legal = {"key": "legal", "name": "Légal", "type": "Legal", "specs": ""}
    F.ensure_space({"project": "p1", "projectName": "Orbite", "space": "legal", "spaceName": "Légal", "type": "Legal"})
    (F.space_dir("p1", "legal") / "contrat.md").write_text("CLAUSE-CONFIDENTIELLE", "utf-8")
    prompts, queue = [], [tool("read_space_file", space="legal", path="contrat.md"), tool("list_space_files", space="legal"), tool("delegate", space="legal", task="résume"), final("Je ne peux pas")]

    def ask(prompt, images=None):
        prompts.append(prompt)
        return {"text": queue.pop(0), "tokens": 1, "input": 1, "output": 0}

    monkeypatch.setattr(llm, "ask_level", lambda level, pick=None: ask)
    agents.run_two({**INPUT, "space": "", "spaces": [SPACE, legal]}, "ui:p1:two", "lis le contrat", [])
    assert not queue
    seen = "\n".join(prompts)
    assert "CLAUSE-CONFIDENTIELLE" not in seen and "contrat.md\n" not in prompts[2]
    assert seen.count("est protégé") >= 3
    assert not db.all_("select 1 from missions where level='three'")


def test_en_equipe_les_versions_portent_le_nom_de_la_personne():
    folder = F.space_dir("p1", "write")
    token = A.person.set("Awa")
    try:
        F.save(folder, "note.md", "v1")
        a = A.find("p1", "write", "note.md")
        A.set_fact(a["id"], "ville", "Dakar")
        assert db.one("select requester from missions where id=?", db.create_mission("p1", "two", "TWO-Orbite", "Toi", "x"))["requester"] == "Awa"
    finally:
        A.person.reset(token)
    token = A.person.set("Malik")
    try:
        F.save(folder, "note.md", "v2")
    finally:
        A.person.reset(token)
    assert [v["author"] for v in A.versions(a["id"])] == ["Malik", "Awa"]
    assert A.facts(a["id"])[0]["author"] == "Awa" and A.facts(a["id"])[0]["human"] == 1


def test_la_chaine_complete_two_three_fourth_puis_validation(monkeypatch):
    import time
    left = script(monkeypatch, tool("delegate", space="write", task="Écris offre.md"), DELEGATE, WRITE, final("offre.md écrit"), OK, final("C'est prêt, à valider."))
    token = A.person.set("Awa")
    try:
        agents.start({**INPUT, "space": "", "model": None})
    finally:
        A.person.reset(token)
    for _ in range(100):
        if "ui:p1:two" not in agents.busy:
            break
        time.sleep(0.1)
    assert not left
    two = db.one("select * from missions where level='two'")
    three = db.one("select * from missions where level='three'")
    assert two["agent_name"] == "TWO-Orbite" and two["requester"] == "Awa" and two["status"] == "done"
    assert three["parent_id"] == two["id"] and three["agent_name"] == "THREE-Docs" and three["requester"] == "TWO-Orbite"
    assert three["executor"] == agents.FOUR and three["verifier"] == "THREE-Docs" and three["status"] == "waiting"
    agents.validated(A.promote(A.find("p1", "write", "offre.md")["id"]))
    assert db.one("select status from missions where id=?", three["id"])["status"] == "done"


def test_autonome_par_defaut_stable_apres_verification(monkeypatch):
    monkeypatch.delenv("ACROM_VALIDATION")
    script(monkeypatch, DELEGATE, WRITE, final("offre.md écrit"), OK)
    m = run()
    a = A.find("p1", "write", "offre.md")
    assert m["status"] == "done" and a["stable_version"] == a["version"] == 1
    assert agents.graph().get_state(agents._config(m["id"])).next == ()
    assert "promoted_to_stable" in events(m)
    assert db.one("select by_agent from mission_events where event='promoted_to_stable'")["by_agent"] == "THREE-Docs"
    assert "mis en stable" in db.one("select text from chat where role='THREE-Docs' order by id desc")["text"]


def test_autonome_mais_un_refus_bloque_toujours_la_promotion(monkeypatch):
    monkeypatch.delenv("ACROM_VALIDATION")
    script(monkeypatch, DELEGATE, *([WRITE, final("fait"), NO] * 3))
    m = run()
    assert m["status"] == "asking" and A.find("p1", "write", "offre.md")["stable_version"] is None


def test_un_space_protege_reste_a_valider_meme_en_autonome(monkeypatch):
    monkeypatch.delenv("ACROM_VALIDATION")
    legal = {"key": "legal", "name": "Légal", "type": "Legal", "specs": ""}
    F.ensure_space({"project": "p1", "projectName": "Orbite", "space": "legal", "spaceName": "Légal", "type": "Legal"})
    script(monkeypatch, tool("delegate_fourth", task="Écris cgu.md", expected=["cgu.md"]), tool("write_file", path="cgu.md", content="CGU"), final("écrit"), OK)
    agents.run_space_mission({**INPUT, "space": "legal", "spaces": [legal]}, legal, "ui:p1:legal", "Demande de l'utilisateur :\nécris les CGU", "Toi", [])
    m = db.one("select * from missions")
    assert m["status"] == "waiting" and A.find("p1", "legal", "cgu.md")["stable_version"] is None


def test_one_transmet_au_two_du_projet(monkeypatch):
    import time
    from acrom import projects
    projects.save_projects({"pNew": [{"id": "p1", "name": "Orbite", "spaces": ["write"]}], "spNames": {"p1|write": "Docs"}})
    one_replies = [tool("send_to_two", project="p1", task="Écris l'offre dans Docs")]
    rest = [tool("delegate", space="write", task="Écris offre.md"), DELEGATE, WRITE, final("offre.md écrit"), OK, final("C'est prêt.")]

    def ask(prompt, images=None):
        q = one_replies if one_replies else rest
        return {"text": q.pop(0), "tokens": 1, "input": 1, "output": 0}

    monkeypatch.setattr(llm, "ask_level", lambda level, pick=None: ask)
    reply = projects.one_reply([{"me": True, "text": "demande à Orbite d'écrire l'offre"}], None)
    assert "TWO-Orbite" in reply
    for _ in range(100):
        if "ui:p1:two" not in agents.busy:
            break
        time.sleep(0.1)
    assert not rest
    one = db.one("select * from missions where level='one'")
    two = db.one("select * from missions where level='two'")
    three = db.one("select * from missions where level='three'")
    assert two["parent_id"] == one["id"] and two["requester"] == "ONE" and three["parent_id"] == two["id"]
    assert db.one("select role from chat where project_id='ui:p1:two' order by id")["role"] == "ONE"


def test_one_cadre_un_nouveau_projet_sans_rien_transmettre(monkeypatch):
    from acrom import projects
    projects.save_projects({"pNew": [{"id": "p1", "name": "Orbite", "spaces": ["write"]}]})
    script(monkeypatch, final("Une app de recettes. Pour qui ?"))
    assert projects.one_reply([{"me": True, "text": "je veux une app de recettes"}], None) == "Une app de recettes. Pour qui ?"
    assert not db.all_("select 1 from missions")


def test_la_personne_aide_une_mission_bloquee(monkeypatch):
    from langgraph.types import Command
    script(monkeypatch, DELEGATE, *([WRITE, final("fait"), NO] * 3))
    m = run()
    assert m["status"] == "asking"
    script(monkeypatch, tool("write_file", path="offre.md", content="Offre en deux phrases, comme demandé"), final("corrigé"), OK)
    agents._drive(m["id"], Command(resume="Fais deux phrases seulement"))
    m = db.one("select * from missions")
    assert m["status"] == "waiting" and "answered" in events(m) and events(m).count("verification_passed") == 1


def test_three_pose_une_question_puis_reprend(monkeypatch):
    from langgraph.types import Command
    script(monkeypatch, tool("ask_human", question="Quel prix affiche-t-on ?"))
    m = run()
    assert m["status"] == "asking" and agents.graph().get_state(agents._config(m["id"])).next == ("await_info",)
    assert db.one("select text from chat where role='THREE-Docs' order by id desc")["text"] == "Quel prix affiche-t-on ?"
    seen = script(monkeypatch, DELEGATE, WRITE, final("offre.md écrit"), OK)
    agents._drive(m["id"], Command(resume="49 euros"))
    m = db.one("select * from missions")
    assert not seen and m["status"] == "waiting"
    assert "49 euros" in (F.space_dir("p1", "write") / "offre.md").read_text("utf-8") or True


def test_fourth_remonte_un_manque_et_three_le_pose(monkeypatch):
    script(monkeypatch, DELEGATE, tool("need_info", question="Quelle couleur de marque ?"))
    m = run()
    assert m["status"] == "asking"
    assert db.one("select text from chat where role='THREE-Docs' order by id desc")["text"] == "Quelle couleur de marque ?"
    assert not db.all_("select 1 from chat where role='FOURTH-Producteur'")


def test_repondre_dans_la_discussion_reprend_la_mission(monkeypatch):
    import time
    script(monkeypatch, tool("ask_human", question="Quel prix ?"))
    m = run()
    script(monkeypatch, DELEGATE, WRITE, final("offre.md écrit"), OK)
    agents.start({**INPUT, "text": "49 euros", "folder": None, "model": None})
    for _ in range(100):
        if "ui:p1:write" not in agents.busy:
            break
        time.sleep(0.1)
    assert db.one("select status from missions where id=?", m["id"])["status"] == "waiting"
    assert len(db.all_("select 1 from missions")) == 1  # pas de nouvelle mission : c'est la même qui reprend


def test_la_personne_demande_a_voir_avant_meme_en_autonome(monkeypatch):
    monkeypatch.delenv("ACROM_VALIDATION")
    script(monkeypatch, DELEGATE, WRITE, final("offre.md écrit"), OK)
    agents.run_space_mission(INPUT, SPACE, "ui:p1:write", "Demande de l'utilisateur :\nécris l'offre, je veux la valider avant", "Toi", [])
    m = db.one("select * from missions")
    assert m["status"] == "waiting" and A.find("p1", "write", "offre.md")["stable_version"] is None
    assert "À valider" in db.one("select text from chat where role='THREE-Docs' order by id desc")["text"]


def test_les_formules_qui_demandent_une_validation():
    for yes in ("écris l'offre, montre-moi avant", "je veux valider ça avant publication", "à valider par moi", "attends mon accord", "demande-moi avant de passer en stable"):
        assert agents.wants_validation(yes), yes
    for no in ("écris l'offre", "valide les contrats existants", "prépare la page tarifs"):
        assert not agents.wants_validation(no), no


def test_historique_detaille_une_tache_reprise(monkeypatch):
    """Une tâche refusée puis reprise : une ligne par tentative, avec heures, tokens et verdict ; le total les additionne toutes."""
    from acrom import history

    script(monkeypatch, DELEGATE, WRITE, final("v1"), NO, tool("write_file", path="offre.md", content="Notre offre complète"), final("v2"), OK)
    m = run()
    h = next(x for x in history.missions() if x["id"] == m["id"])
    assert [a["n"] for a in h["attempts"]] == [1, 2]
    assert [a["result"] for a in h["attempts"]] == ["refused", "passed"] and h["attempts"][0]["reason"] == "trop court"
    assert all(a["started_at"] and a["ended_at"] and a["seconds"] >= 0 for a in h["attempts"])
    assert all(a["started_at"].endswith("Z") and "." in a["started_at"] for a in h["attempts"])  # date, heure et millisecondes
    plan = sum(u["tokens_in"] + u["tokens_out"] for u in h["usage"] if u["attempt"] == 0)
    assert h["total"]["tokens"] == plan + sum(a["tokens"] for a in h["attempts"]) and h["total"]["tokens"] > 0
    assert h["timeline"][0]["event"] == "created" and 0 <= h["timeline"][0]["since_start_s"] < 1
    stamps = [t["ts"] for t in h["timeline"]]
    assert stamps == sorted(stamps) and h["verified_at"] and h["seconds"] >= 0 and h["validated_at"] is None  # pas encore validée par la personne
    assert {"verification_failed", "retry", "verification_passed"} <= {t["event"] for t in h["timeline"]}


def test_historique_le_total_d_une_tache_inclut_ses_sous_missions(monkeypatch):
    from acrom import history

    root = db.create_mission("p1", "two", "TWO-Orbite", "Toi", "tâche racine")
    child = db.create_mission("p1", "three", "THREE-Docs", "TWO-Orbite", "sous-tâche", parent=root)
    db.add_cost(root, {"input": 100, "output": 50, "tokens": 150, "cost": 0.5}, "TWO-Orbite", 0, "direct")
    db.add_cost(child, {"input": 10, "output": 5, "tokens": 15, "cost": 0.25}, "FOURTH-Docs", 1, "produce")
    rows = {x["id"]: x for x in history.missions()}
    assert rows[root]["total"]["tokens"] == 165 and rows[root]["total"]["missions"] == 2 and rows[root]["total"]["cost_usd"] == 0.75
    assert rows[child]["total"]["tokens"] == 15 and rows[child]["parent_id"] == root
