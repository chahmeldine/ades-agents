"""Cerberus, capacité Access : un contenu protégé en lecture ne sort de son Space par aucun chemin."""
import pytest

from test_orchestrator import CTX, sandbox  # noqa: F401

from acrom import artefacts as A, files as F, ingest, knowledge, memory, orchestrator as O, protection as P, reactive, refs, tools as T

SECRET = "zebre-4821"


@pytest.fixture
def secret():
    F.save(F.space_dir("p1", "write"), "dossier/secret.md", f"code : {SECRET}")
    a = A.find("p1", "write", "dossier/secret.md")
    with A.acting("THREE-Docs"):
        A.set_fact(a["id"], "coffre", SECRET)
    return a


def lock(path="dossier/secret.md", fact=""):
    P.set_("p1", "write", read=True, write=False, path=path, fact=fact)


def others():
    return [s for s in P.annotate("p1", [dict(s) for s in CTX["spaces"]]) if s["key"] == "write"]


def call(tools, name, **args):
    try:
        return next(t for t in tools if t.name == name).run(args)
    except ValueError as e:
        return str(e)


@pytest.mark.parametrize("cited", ["dossier/secret.md", "secret.md"])
def test_une_reference_protegee_est_refusee_par_chemin_et_par_nom(secret, cited):
    lock()
    text = refs.render("p1", "code", f"{{{{write:{cited}#coffre}}}} {{{{write:{cited}}}}}")[0]
    assert SECRET not in text


@pytest.mark.parametrize("path", ["dossier/secret.md", "./dossier/secret.md", "dossier/../dossier/secret.md"])
def test_l_outil_d_un_autre_space_refuse_la_lecture(secret, path):
    lock()
    assert SECRET not in call(T.project_tools("p1", others()), "read_space_file", space="write", path=path)
    assert "secret" not in call(T.project_tools("p1", others()), "list_space", space="write")


def test_un_lien_pose_avant_la_protection_ne_se_lit_plus(secret):
    A.link("p1", "code", secret["id"], "vivant")
    lid = A.links_from("p1", "code")[0]["id"]
    tools = T.artefact_tools("p1", CTX["spaces"][1], others(), write=True)
    assert SECRET in call(tools, "read_link", id=lid)
    lock()
    assert SECRET not in call(tools, "read_link", id=lid)
    assert "secret.md" not in call(tools, "list_artefacts")


def test_le_handoff_ne_transmet_ni_fichier_ni_fact_protege(secret):
    lock()
    assert O.resolve("p1", "write", "secret.md", reader="code") is None
    assert O.resolve("p1", "write", "coffre", reader="code") is None
    assert O.resolve("p1", "write", "secret.md", reader="write")


def test_un_fact_protege_dans_un_fichier_libre_ne_sort_pas(secret):
    F.save(F.space_dir("p1", "write"), "libre.md", "rien")
    a = A.find("p1", "write", "libre.md")
    with A.acting("THREE-Docs"):
        A.set_fact(a["id"], "cle", "girafe-77")
    lock("libre.md", "cle")
    assert "girafe-77" not in T.read_published("p1", "write", "libre.md")
    spaces = P.annotate("p1", [dict(s) for s in CTX["spaces"]])
    assert "girafe-77" not in str(memory.search("p1", spaces, "three", "cle girafe", here="code"))


def test_les_listes_de_facts_des_agents_taisent_le_contenu_protege(secret):
    F.save(F.space_dir("p1", "code"), "autre.md", "x")
    b = A.find("p1", "code", "autre.md")
    with A.acting("THREE-Site"):
        A.set_fact(b["id"], "coffre", "autre-valeur")
    lock()
    assert SECRET not in str(ingest.conflicts("p1", reader=""))
    assert SECRET in str(ingest.conflicts("p1"))  # la personne, elle, voit tout


def test_la_raison_a_revoir_tait_une_valeur_protegee(secret):
    lock()
    row = {"cause": secret["id"], "fact": "coffre", "old": SECRET, "new": SECRET + "-neuf", "direct": 1}
    assert SECRET not in reactive.reason(row, reader="code")
    assert SECRET in reactive.reason(row, reader="write")


def test_la_page_publiee_ne_reprend_pas_un_fact_protege(secret):
    lock()
    folder = F.space_dir("p1", "code")
    (folder / "page.md").write_text("Code : {{write:secret.md#coffre}}", "utf-8")
    assert SECRET not in str(knowledge.pages("p1", "code"))


def test_un_fichier_renomme_garde_sa_protection(secret):
    lock()
    A.record_move("p1", "write", "dossier", "archive")
    assert P.locked("p1", "write", "read", "archive/secret.md")
