"""Le graphe des harnais se déduit de ce que les Spaces ont lu, cité et lié."""
from test_orchestrator import CTX, sandbox, two  # noqa: F401

from acrom import artefacts as A, db, files as F, graph, reactive as R
from acrom import orchestrator as O


def read(consumer, out, source, version=1):
    m = db.create_mission("p1", "three", f"THREE-{consumer}", "Toi", "x")
    R.record_read(source, version, m)
    with A.acting("FOURTH-Producteur", m):
        F.save(F.space_dir("p1", consumer), out, "x")


def brand():
    F.save(F.space_dir("p1", "write"), "charte.md", "violet")
    a = A.find("p1", "write", "charte.md")
    with A.acting("FOURTH-Producteur"):
        A.set_fact(a["id"], "couleur", "violet")
    return a


def test_les_dependances_viennent_des_lectures_des_references_et_des_liens():
    a = brand()
    read("code", "page.md", a)
    F.save(F.space_dir("p1", "legal"), "cgv.md", "Couleur : {{write:charte.md#couleur}}")
    A.link("p1", "code", a["id"], "vivant")
    found = {(e["from"], e["to"]): e for e in graph.edges("p1")}
    assert set(found) == {("write", "code"), ("write", "legal")}
    assert found[("write", "code")]["via"] == ["lecture", "lien"]
    assert found[("write", "legal")]["via"] == ["référence"]


def test_impact_suit_les_dependances_de_proche_en_proche_et_compte_les_a_revoir():
    a = brand()
    read("code", "page.md", a)
    read("legal", "mentions.md", A.find("p1", "code", "page.md"))
    with A.acting(A.HUMAN):
        A.set_fact(a["id"], "couleur", "bleu")
    hit = {h["space"]: h for h in graph.impact("p1", "write")}
    assert hit["code"]["depth"] == 1 and hit["legal"]["depth"] == 2 and hit["legal"]["after"] == "code"
    assert hit["code"]["stale"] == 1
    assert graph.impact("p1", "legal") == []
    assert "write[Docs] -->|lecture (1 à revoir)| code[Site]" in graph.mermaid("p1", {"write": "Docs", "code": "Site"})


def test_two_interroge_le_graphe():
    a = brand()
    read("code", "page.md", a)
    tools = {t.name: t for t in O.tools(CTX, two())}
    assert "Docs → Site : lecture, 1 artefact(s)" in tools["harness_graph"].run({})
    assert "Site (niveau 1" in tools["impact"].run({"space": "Docs"})
    assert "Aucun Space ne dépend" in tools["impact"].run({"space": "Site"})
