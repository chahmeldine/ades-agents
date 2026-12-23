"""Charon : un plan coupé par un arrêt repart au démarrage, sans refaire ce qui était fait."""
import time

from test_orchestrator import CHARTE, CTX, PAGE, PLAN, prompts, sandbox, two  # noqa: F401

from acrom import agents, db, llm, orchestrator as O


class Stop(BaseException):
    """L'arrêt du processus : rien ne l'attrape."""


def until(check):
    for _ in range(200):
        if check():
            return True
        time.sleep(0.05)
    return False


def status(plan):
    return [s["status"] for s in O._steps(plan)]


def test_un_plan_coupe_au_milieu_reprend_sans_doublon(prompts, monkeypatch):
    ask = llm.ask_level("three")
    left = [len(CHARTE) + 1]  # la première étape, puis THREE délègue la seconde

    def dying(prompt, images=None):
        if not left[0]:
            raise Stop()
        left[0] -= 1
        return ask(prompt, images)

    monkeypatch.setattr(llm, "ask_level", lambda level, pick=None: dying)
    prompts.queue.extend([*CHARTE, *PAGE])
    plan = O.create(CTX, two(), PLAN)
    try:
        O.advance(plan)
    except Stop:
        pass
    assert status(plan) == ["done", "running"]

    monkeypatch.setattr(llm, "ask_level", lambda level, pick=None: ask)
    monkeypatch.setattr(O, "_spawn", lambda work: work())
    agents.resume_interrupted()
    O.resume_plans()
    assert until(lambda: db.one("select status from plans where id=?", plan)["status"] == "done")
    assert not prompts.queue
    assert db.one("select count(*) n from missions where level='three'")["n"] == 2


def test_un_plan_coupe_entre_deux_etapes_repart(prompts):
    plan = O.create(CTX, two(), PLAN)  # enregistré, puis le processus s'arrête avant la première étape
    prompts.queue.extend([*CHARTE, *PAGE])
    O.resume_plans(spawn=lambda work: work())
    assert status(plan) == ["done", "done"]
