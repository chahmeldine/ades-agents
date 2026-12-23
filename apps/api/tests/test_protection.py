"""Les dix types de Space, et la protection d'un Space, d'un fichier ou d'un fact : lecture, écriture, ou les deux."""
import pytest
from fastapi.testclient import TestClient

from test_orchestrator import CTX, prompts, sandbox, tool  # noqa: F401

from acrom import agents, artefacts as A, files as F, main, memory, protection as P, refs, spacetypes as ST, tools as T

HERE = {"origin": "http://localhost:3000"}
FREE = {"key": "notes", "name": "Notes", "type": "Office", "specs": ""}


def put(space, path, text):
    F.save(F.space_dir("p1", space), path, text)
    return A.find("p1", space, path)


# ---- les types

def test_les_dix_types():
    assert ST.TYPES == ("Office", "Knowledge", "Coding", "Design", "Image", "3D", "Movie", "Audio", "Communication", "Custom")


@pytest.mark.parametrize("old,new", [("Administratif", "Office"), ("Legal", "Office"), ("Finance", "Office"), ("Graphic", "Design"),
                                     ("Mail", "Communication"), ("coding", "Coding"), ("3d", "3D"), ("n'importe quoi", "Custom"), ("", "Custom")])
def test_les_anciens_noms_se_lisent(old, new):
    assert ST.canon(old) == new


def test_chaque_type_donne_une_consigne_a_l_agent():
    assert all(agents.kind_rules(t) for t in ST.TYPES)
    assert "boards" in agents.kind_rules("Design") and agents.kind_rules("Graphic") == agents.kind_rules("Design")


def test_un_space_legal_est_un_office_protege_par_reglage_pas_par_type():
    assert ST.canon("Legal") == "Office"
    legacy = {"key": "legal", "name": "Légal", "type": "Legal", "specs": ""}
    assert P.level("p1", "legal", "Legal") == {"read": True, "write": True}   # ancien Space : reste protégé
    assert P.level("p1", "notes", "Office") == {"read": False, "write": False}  # un Office ordinaire ne l'est pas
    assert T.is_protected(P.annotate("p1", [legacy])[0])


# ---- le réglage

def test_n_importe_quel_space_peut_etre_protege_en_lecture_ou_en_ecriture(sandbox):
    P.set_("p1", "notes", read=True, write=False)
    assert P.level("p1", "notes") == {"read": True, "write": False}
    s = P.annotate("p1", [dict(FREE)])[0]
    assert T.read_locked(s) and not T.write_locked(s)
    P.set_("p1", "notes", read=False, write=True)
    s = P.annotate("p1", [dict(FREE)])[0]
    assert T.write_locked(s) and not T.read_locked(s)


def test_la_personne_peut_lever_la_protection_d_un_ancien_space_legal(sandbox):
    P.set_("p1", "legal", read=False, write=False)
    assert P.level("p1", "legal", "Legal") == {"read": False, "write": False}


def test_un_fichier_ou_un_fact_se_protege_dans_un_space_libre(sandbox):
    put("write", "prix.md", "Prix : 10")
    P.set_("p1", "write", read=True, write=False, path="prix.md")
    assert P.locked("p1", "write", "read", "prix.md")
    assert not P.locked("p1", "write", "read", "autre.md")
    assert not P.locked("p1", "write", "write", "prix.md")
    P.set_("p1", "write", read=False, write=True, path="prix.md", fact="tarif")
    assert P.locked("p1", "write", "write", "prix.md", "tarif") and not P.locked("p1", "write", "write", "prix.md", "autre")


def test_un_fact_ne_se_protege_pas_sans_son_fichier(sandbox):
    with pytest.raises(ValueError):
        P.set_("p1", "write", True, True, fact="tarif")


# ---- ce que la lecture protégée cache

def test_un_fichier_protege_en_lecture_n_est_pas_retrouve_par_un_autre_space(sandbox):
    put("write", "secret.md", "le code du coffre est zèbre")
    put("write", "public.md", "le code du portail est girafe")
    P.set_("p1", "write", read=True, write=False, path="secret.md")
    spaces = P.annotate("p1", [dict(s) for s in CTX["spaces"]])
    seen = " ".join(h["text"] for h in memory.search("p1", spaces, "three", "code", here="code"))
    assert "girafe" in seen and "zèbre" not in seen
    mine = " ".join(h["text"] for h in memory.search("p1", spaces, "three", "code", here="write"))
    assert "zèbre" in mine  # le Space qui le possède le retrouve


def test_une_reference_vers_un_fact_protege_en_lecture_est_refusee(sandbox):
    a = put("write", "prix.md", "x")
    with A.acting("THREE-Docs"):
        A.set_fact(a["id"], "tarif", "10")
    art, why = refs.lookup("p1", "code", "write", "prix.md", "tarif")
    assert art and not why
    P.set_("p1", "write", read=True, write=False, path="prix.md", fact="tarif")
    art, why = refs.lookup("p1", "code", "write", "prix.md", "tarif")
    assert art is None and "protégé" in why
    art, _ = refs.lookup("p1", "write", "write", "prix.md", "tarif")  # depuis son propre Space, il se lit
    assert art


# ---- ce que l'écriture protégée empêche

def test_un_agent_ne_passe_pas_en_stable_un_fichier_protege_en_ecriture(sandbox):
    a = put("write", "contrat.md", "v1")
    P.set_("p1", "write", read=False, write=True, path="contrat.md")
    with pytest.raises(ValueError):
        A.promote(a["id"], "THREE-Docs")
    A.promote(a["id"])  # la personne, elle, peut
    assert A.find("p1", "write", "contrat.md")["stable_version"]


def test_un_agent_ne_remplace_pas_un_fact_protege_en_ecriture_il_le_propose(sandbox):
    a = put("write", "prix.md", "x")
    with A.acting("THREE-Docs"):
        A.set_fact(a["id"], "tarif", "10")
    P.set_("p1", "write", read=False, write=True, path="prix.md", fact="tarif")
    with A.acting("THREE-Docs"):
        A.set_fact(a["id"], "tarif", "12")
    f = next(x for x in A.facts(a["id"]) if x["name"] == "tarif")
    assert f["value"] == "10" and f["proposal"] == "12"


# ---- les routes

def test_seule_la_page_regle_la_protection(sandbox):
    c = TestClient(main.app, base_url="http://localhost:3000")
    body = {"project": "p1", "space": "write", "read": True, "write": False}
    assert c.post("/api/ui/protection", json=body, headers={"origin": "http://evil.example"}).status_code == 403
    assert c.post("/api/ui/protection", json=body, headers=HERE).status_code == 200
    got = c.get("/api/ui/protection?project=p1", headers=HERE).json()
    assert {"space": "write", "path": "", "fact": "", "read": True, "write": False} in got["items"]
    assert got["types"][0] == "Office" and len(got["types"]) == 10
    off = {**body, "path": "a.md", "read": False}
    c.post("/api/ui/protection", json={**off, "write": True}, headers=HERE)
    c.post("/api/ui/protection", json={**off, "write": False}, headers=HERE)  # tout à faux : le réglage du fichier disparaît
    assert not [i for i in c.get("/api/ui/protection?project=p1", headers=HERE).json()["items"] if i["path"] == "a.md"]
