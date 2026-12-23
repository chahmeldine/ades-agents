"""Sentry, premier fournisseur du référentiel : des erreurs deviennent des triggers. Les réponses de Sentry sont simulées."""
import json

import httpx
import pytest

from test_orchestrator import prompts, sandbox  # noqa: F401

from acrom import db, lookout, providers


def issue(n, count=1, level="error", substatus="ongoing", title="TypeError: x is undefined"):
    return {"id": str(n), "shortId": f"WEB-{n}", "title": title, "level": level, "count": str(count), "userCount": 2,
            "substatus": substatus, "permalink": f"https://acme.sentry.io/issues/{n}/"}


@pytest.fixture
def sentry(sandbox, monkeypatch):
    replies, calls = [], []

    def get(url, **kw):
        calls.append((url, kw["headers"]["authorization"]))
        reply = replies.pop(0)
        status, body = reply if isinstance(reply, tuple) else (200, reply)
        return httpx.Response(status, content=json.dumps(body).encode())

    monkeypatch.setattr(providers.httpx, "get", get)
    monkeypatch.setattr(providers, "server_secret", lambda key: "cle-secrete")
    lookout.watch("p1", "sentry", "Sentry acme/web", providers.sentry_url("acme", "web"), "p1::")

    def read(*results):
        replies.extend(results)
        for _ in results:
            lookout.run_checks()

    return read, calls


def causes():
    return sorted(t["cause"] for t in lookout.triggers("p1"))


def test_la_premiere_lecture_note_sans_alerter_puis_une_nouvelle_erreur_remonte(sentry):
    read, calls = sentry
    read([issue(1)])
    assert causes() == []
    read([issue(1), issue(2)])
    read([issue(1), issue(2)])
    assert causes() == ["erreur:2"] and "WEB-2" in lookout.triggers("p1")[0]["summary"]
    url, auth = calls[0]
    assert url.startswith("https://sentry.io/api/0/organizations/acme/issues/?project=web&") and auth == "Bearer cle-secrete"
    assert "cle-secrete" not in json.dumps(lookout.journal("p1"))


def test_une_erreur_qui_monte_ou_revient_remonte_mais_pas_un_avertissement(sentry):
    read, _ = sentry
    read([issue(1, 5), issue(2, 1, substatus="")])
    read([issue(1, 9), issue(2, 1, substatus=""), issue(3, level="warning")])
    assert causes() == []
    read([issue(1, 15), issue(2, 1, substatus="regressed")])
    assert causes() == ["erreur:1", "erreur:2"]


def test_une_erreur_resolue_ferme_son_trigger(sentry):
    read, _ = sentry
    read([], [issue(7)])
    assert causes() == ["erreur:7"]
    read([])
    assert causes() == []


def test_une_cle_refusee_ne_fait_pas_croire_que_tout_va_bien(sentry):
    read, _ = sentry
    read((401, {"detail": "Invalid token"}), (401, {}), (401, {}))
    assert causes() == ["lecture"] and lookout.status("p1")[0]["state"] == "en échec"
    read([])
    assert causes() == [] and lookout.status("p1")[0]["state"] == "lu"


def test_sans_cle_dans_le_vault_aucun_appel(sandbox, monkeypatch):
    def missing(key):
        raise RuntimeError(f"Accès absent du Vault : {key}")

    monkeypatch.setattr(providers, "server_secret", missing)
    monkeypatch.setattr(providers.httpx, "get", lambda *a, **k: pytest.fail("appel sans clé"))
    lookout.watch("p1", "sentry", "Sentry acme/web", providers.sentry_url("acme", "web"), "p1::")
    lookout.run_checks()
    assert "SENTRY_AUTH_TOKEN" in lookout.journal("p1")[0]["note"]


@pytest.mark.parametrize("args", [("acme/../x", "web"), ("acme", "web&limit=1"), ("acme", "web", "evil.example")])
def test_la_cle_ne_part_que_chez_sentry(args):
    with pytest.raises(ValueError):
        providers.sentry_url(*args)


def test_two_branche_et_debranche_depuis_la_discussion(sandbox):
    tools = {t.name: t for t in lookout.watch_tools("p1", "p1::")}
    assert "SENTRY_AUTH_TOKEN" in tools["lookout_sources"].run({})
    tools["watch_sentry"].run({"organization": "acme", "project": "web", "region": "de"})
    assert lookout.status("p1")[0]["url"].startswith("https://de.sentry.io/")
    tools["watch_sentry"].run({"organization": "acme", "project": "web", "region": "de", "stop": "oui"})
    assert lookout.status("p1") == [] and db.one("select count(*) n from lookout_targets")["n"] == 0
