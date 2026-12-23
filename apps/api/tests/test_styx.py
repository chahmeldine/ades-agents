"""Styx : des événements typés, dans l'ordre, remis aux seuls Spaces autorisés, sans effet doublé."""
import sqlite3

import pytest

from test_orchestrator import CHARTE, PAGE, PLAN, CTX, prompts, sandbox, two  # noqa: F401

from acrom import artefacts as A, db, files as F, orchestrator as O, protection as P, styx


@pytest.fixture
def doc(sandbox):
    F.save(F.space_dir("p1", "write"), "a.md", "x")
    return A.find("p1", "write", "a.md")


def send(doc, to=("code",), key=None):
    return styx.publish("p1", "handoff", "write", list(to), [styx.ref(doc)], sender="TWO-Orbite", key=key)


def test_un_evenement_type_arrive_au_destinataire_et_a_lui_seul(doc):
    send(doc)
    [e] = styx.inbox("p1", "code")
    assert (e["type"], e["space"], e["recipients"], e["refs"][0]["path"]) == ("handoff", "write", ["code"], "a.md")
    assert styx.inbox("p1", "legal") == []


def test_un_type_inconnu_ou_un_contenu_protege_est_refuse(doc):
    with pytest.raises(ValueError):
        styx.publish("p1", "n'importe", "write", ["code"], [], sender="x")
    P.set_("p1", "write", read=True, write=False, path="a.md")
    with pytest.raises(ValueError):
        send(doc)


def test_une_protection_posee_apres_coup_masque_l_evenement(doc):
    send(doc, to=("write", "code"))
    P.set_("p1", "write", read=True, write=False, path="a.md")
    assert styx.inbox("p1", "code") == []
    assert styx.inbox("p1", "write")  # son propre Space le voit


def test_une_nouvelle_livraison_ne_double_ni_l_evenement_ni_l_effet(doc):
    assert send(doc, key="k") == send(doc, key="k")
    seen = []
    for _ in range(3):
        styx.consume("p1", "code", "compteur", seen.append)
    assert len(seen) == 1


def test_un_traitement_en_echec_est_relivre_dans_l_ordre(doc):
    send(doc, key="1")
    send(doc, key="2")
    seen = []

    def fails(e):
        raise RuntimeError("panne")

    with pytest.raises(RuntimeError):
        styx.consume("p1", "code", "c", fails)
    styx.consume("p1", "code", "c", lambda e: seen.append(e["seq"]))
    assert seen == sorted(seen) and len(seen) == 2


def test_un_evenement_ne_se_reecrit_pas(doc):
    send(doc)
    with pytest.raises(sqlite3.IntegrityError):
        db.run("update styx_events set type='review.verdict'")


def test_le_plan_publie_la_remise_le_verdict_et_la_version_validee(prompts):
    prompts.queue.extend([*CHARTE, *PAGE])
    O.advance(O.create(CTX, two(), PLAN))
    types = [e["type"] for e in styx.inbox("p1", "code")]
    assert "handoff" in types and "review.verdict" in types
    assert "artefact.stable" in [e["type"] for e in styx.inbox("p1", "write")]
