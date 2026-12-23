"""Réactivité : une source change, ce qui en dépend est signalé, puis remis à jour."""
import json

from test_orchestrator import CHARTE, CTX, OK, PAGE, PLAN, prompts, sandbox, two  # noqa: F401  (fixtures)

from acrom import artefacts as A, db, files as F, memory, reactive as R
from acrom import orchestrator as O

COLOR = json.dumps({"tool": "set_fact", "args": {"path": "charte.md", "name": "couleur", "value": "violet"}})
CHARTE_FACT = [CHARTE[0], CHARTE[1], COLOR, CHARTE[2], OK]


def made(space, path, text, read=(), fact=None):
    """Une mission a lu ces artefacts, puis a produit `path` dans `space`."""
    m = db.create_mission("p1", "three", f"THREE-{space}", "Toi", f"produire {path}")
    for a, v in read:
        R.record_read(a, v, m)
    with A.acting("FOURTH-Producteur", m):
        F.save(F.space_dir("p1", space), path, text)
    return m


def source():
    F.save(F.space_dir("p1", "write"), "charte.md", "Couleur principale : violet")
    a = A.find("p1", "write", "charte.md")
    with A.acting("FOURTH-Producteur"):
        A.set_fact(a["id"], "couleur", "violet")
    return a


def change(a, value):
    with A.acting(A.HUMAN):
        A.set_fact(a["id"], "couleur", value)


def test_un_fact_modifie_signale_les_artefacts_qui_l_ont_lu():
    a = source()
    made("code", "page.md", "Page violette", read=[(a, 1)])
    made("code", "autre.md", "Sans rapport")
    change(a, "bleu")
    rows = R.listing("p1")
    assert [(r["path"], r["direct"]) for r in rows] == [("page.md", True)]
    assert "couleur" in rows[0]["why"] and "violet" in rows[0]["why"] and "bleu" in rows[0]["why"]


def test_ce_qui_en_depend_a_son_tour_est_signale_apres_le_direct():
    a = source()
    made("code", "page.md", "Page violette", read=[(a, 1)])
    made("write", "site.md", "Le site reprend la page", read=[(A.find("p1", "code", "page.md"), 1)])
    change(a, "bleu")
    rows = R.listing("p1")
    assert [(r["path"], r["direct"]) for r in rows] == [("page.md", True), ("site.md", False)]
    assert "est lui-même à revoir" in rows[1]["why"]


def test_celui_qui_a_lu_apres_le_changement_n_est_pas_touche():
    a = source()
    change(a, "bleu")
    made("code", "page.md", "Page bleue", read=[(a, 1)])
    change(a, "rouge")
    assert [r["path"] for r in R.listing("p1")] == ["page.md"]  # il avait lu « bleu » : rouge le touche
    made("code", "neuf.md", "Page rouge", read=[(a, 1)])
    change(a, "rouge")  # même valeur : rien ne bouge
    assert [r["path"] for r in R.listing("p1")] == ["page.md"]


def test_une_nouvelle_version_stable_de_la_source_signale_ceux_qui_ont_lu_l_ancienne():
    a = source()
    made("code", "page.md", "Page", read=[(a, 1)])
    F.save(F.space_dir("p1", "write"), "charte.md", "Couleur principale : bleu")
    assert R.listing("p1") == []  # un brouillon ne touche personne : seule la source validée compte
    A.promote(a["id"], "THREE-Docs")
    rows = R.listing("p1")
    assert [r["path"] for r in rows] == ["page.md"] and "nouvelle version stable" in rows[0]["why"]


def test_reecrire_l_artefact_le_remet_a_jour_et_l_ancienne_version_reste():
    a = source()
    made("code", "page.md", "Page violette", read=[(a, 1)])
    change(a, "bleu")
    assert R.listing("p1")
    page = A.find("p1", "code", "page.md")
    made("code", "page.md", "Page bleue", read=[(a, 1)])
    assert R.listing("p1") == []
    assert len(A.versions(page["id"])) == 2 and A.content_of(page["id"], 1) == b"Page violette"


def test_un_lien_fige_ne_declenche_rien():
    a = source()
    m = db.create_mission("p1", "three", "THREE-Site", "Toi", "page")
    with A.acting("FOURTH-Producteur", m):
        from acrom import tools as T
        T.read_published("p1", "write", "charte.md", pinned=1)  # lecture d'une version choisie
        F.save(F.space_dir("p1", "code"), "page.md", "Page")
    change(a, "bleu")
    assert R.listing("p1") == []


def test_le_paquet_de_memoire_et_la_liste_des_artefacts_disent_a_revoir():
    a = source()
    made("code", "page.md", "Page violette sur fond clair", read=[(a, 1)])
    change(a, "bleu")
    assert "à revoir" in memory.context_pack("p1", CTX["spaces"], "two", "page violette")
    listed = json.loads(next(t for t in __import__("acrom.tools", fromlist=["x"]).artefact_tools("p1", CTX["spaces"][1], CTX["spaces"], False) if t.name == "list_artefacts").run({}))
    assert any(x["path"] == "page.md" and x["à_revoir"] for x in listed["artefacts"])


def test_two_voit_ce_qui_est_a_revoir_et_le_fait_remettre_a_jour(prompts):
    prompts.queue.extend([*CHARTE_FACT, *PAGE])
    parent = two()
    O.advance(O.create(CTX, parent, PLAN))
    charte = A.find("p1", "write", "charte.md")
    assert R.listing("p1") == []
    change(charte, "bleu")
    tools = {t.name: t for t in O.tools(CTX, parent)}
    assert "page.md" in tools["stale_artifacts"].run({}) and "bleu" in tools["stale_artifacts"].run({})
    prompts.queue.extend(PAGE)
    out = tools["refresh_stale"].run({})
    assert "- maj1 (Site) : fait" in out
    update = next(p for p in prompts if "Mets à jour « page.md »" in p)
    assert "bleu" in update and "Informations venues d'autres Spaces" in update
    assert R.listing("p1") == []
    assert tools["stale_artifacts"].run({}).startswith("Rien à revoir")


def test_un_space_protege_est_laisse_a_la_personne():
    F.save(F.space_dir("p1", "legal"), "cgv.md", "Conditions")
    a = source()
    m = db.create_mission("p1", "three", "THREE-Légal", "Toi", "cgv")
    R.record_read(a, 1, m)
    with A.acting("FOURTH-Producteur", m):
        F.save(F.space_dir("p1", "legal"), "cgv.md", "Conditions violettes")
    change(a, "bleu")
    steps, skipped = O.refresh_steps(CTX)
    assert steps == [] and "cgv.md" in skipped[0]
