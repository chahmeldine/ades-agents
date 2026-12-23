import { test } from "node:test";
import assert from "node:assert/strict";
import { createCpanelProvider, runDelete, runList, runUpsert, validateName, validateRecord } from "./lib.mjs";

const TOKEN = "tok-sentinel-xyz";

function fakeCpanel(records = []) {
  const calls = [];
  const zone = records.map((r, i) => ({ ...r, line: i + 1 }));
  const fetchImpl = async (url, init) => {
    const u = new URL(url);
    const p = Object.fromEntries(u.searchParams);
    calls.push({ url: String(url), headers: init?.headers, params: p });
    const func = p.cpanel_jsonapi_func;
    let data = [];
    if (func === "fetchzone_records") {
      data = zone.map((r) => ({
        Line: r.line, name: `${r.name}.`, type: r.type, ttl: r.ttl,
        ...(r.type === "CNAME" ? { cname: r.value } : r.type === "TXT" ? { txtdata: r.value } : { address: r.value }),
      }));
    } else if (func === "add_zone_record") {
      zone.push({ line: zone.length + 1, name: `${p.name}.${p.domain}`, type: p.type, ttl: Number(p.ttl),
        value: p.cname ?? p.address ?? p.txtdata });
      data = [{ result: { status: 1 } }];
    } else if (func === "edit_zone_record") {
      const r = zone.find((x) => x.line === Number(p.line));
      r.value = p.cname ?? p.address ?? p.txtdata; r.ttl = Number(p.ttl);
      data = [{ result: { status: 1 } }];
    } else if (func === "remove_zone_record") {
      zone.splice(zone.findIndex((x) => x.line === Number(p.line)), 1);
      data = [{ result: { status: 1 } }];
    }
    return { ok: true, status: 200, json: async () => ({ cpanelresult: { data } }) };
  };
  return { provider: createCpanelProvider({ host: "https://h:2083", user: "u", token: TOKEN, fetchImpl }), calls, zone };
}

const D = "exemple.com";
const root = [
  { name: "exemple.com", type: "A", value: "1.2.3.4", ttl: 14400 },
  { name: "exemple.com", type: "MX", value: "mail.exemple.com", ttl: 14400 },
  { name: "www.exemple.com", type: "CNAME", value: "exemple.com", ttl: 14400 },
];

test("garde-fous : racine, wildcard, noms protégés, types", () => {
  for (const bad of ["@", "", "exemple.com", "*", "www", "mail", "_dmarc", "default._domainkey", "x.mail"]) {
    assert.throws(() => validateName(D, bad), undefined, bad);
  }
  assert.equal(validateName(D, "App.exemple.com."), "app");
  assert.throws(() => validateRecord({ domain: D, type: "MX", name: "app", value: "x" }), /Type non autorisé/);
  assert.throws(() => validateRecord({ domain: D, type: "A", name: "app", value: "1.1.1.1", ttl: 5 }), /ttl/);
});

test("upsert : simulation par défaut, rien d'écrit", async () => {
  const { provider, calls } = fakeCpanel(root);
  const out = await runUpsert(provider, { domain: D, type: "CNAME", name: "app", value: "cname.vercel-dns.com" }, { apply: false });
  assert.match(out, /simulation/);
  assert.ok(calls.every((c) => c.params.cpanel_jsonapi_func === "fetchzone_records"));
});

test("upsert --apply : crée puis noop puis met à jour", async () => {
  const { provider, zone } = fakeCpanel(root);
  const rec = { domain: D, type: "CNAME", name: "app", value: "cname.vercel-dns.com" };
  assert.match(await runUpsert(provider, rec, { apply: true }), /Créer/);
  assert.equal(zone.length, 4);
  assert.match(await runUpsert(provider, rec, { apply: true }), /Déjà à jour/);
  assert.match(await runUpsert(provider, { ...rec, value: "autre.example.net" }, { apply: true }), /Modifier/);
  assert.equal(zone.at(-1).value, "autre.example.net");
});

test("upsert : conflit de type refusé", async () => {
  const { provider } = fakeCpanel([...root, { name: "app.exemple.com", type: "A", value: "9.9.9.9", ttl: 300 }]);
  await assert.rejects(
    () => runUpsert(provider, { domain: D, type: "CNAME", name: "app", value: "x.example.net" }, { apply: true }),
    /Conflit/
  );
});

test("delete : simulation puis suppression, racine intacte", async () => {
  const { provider, zone } = fakeCpanel([...root, { name: "app.exemple.com", type: "CNAME", value: "x.example.net", ttl: 300 }]);
  const rec = { domain: D, type: "CNAME", name: "app" };
  assert.match(await runDelete(provider, rec, { apply: false }), /simulation/);
  assert.equal(zone.length, 4);
  assert.match(await runDelete(provider, rec, { apply: true }), /Supprimé/);
  assert.equal(zone.length, 3);
  await assert.rejects(() => runDelete(provider, { domain: D, type: "CNAME", name: "www" }, { apply: true }), /protégé/);
});

test("list affiche sans SOA/NS ; le jeton reste dans l'en-tête, jamais dans l'URL ni la sortie", async () => {
  const { provider, calls } = fakeCpanel(root);
  const out = await runList(provider, D);
  assert.match(out, /MX/);
  assert.ok(!out.includes(TOKEN));
  for (const c of calls) {
    assert.ok(!c.url.includes(TOKEN));
    assert.equal(c.headers.Authorization, `cpanel u:${TOKEN}`);
  }
});

test("erreur HTTP : message sans le jeton", async () => {
  const provider = createCpanelProvider({
    host: "https://h:2083", user: "u", token: TOKEN,
    fetchImpl: async () => ({ ok: false, status: 403, json: async () => ({}) }),
  });
  await assert.rejects(() => provider.list(D), (e) => !e.message.includes(TOKEN) && /403/.test(e.message));
});
