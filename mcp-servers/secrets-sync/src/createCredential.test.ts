import { test } from "node:test";
import assert from "node:assert/strict";

import type { SecretsSyncConfig, InfisicalConfig } from "./secrets.js";
import type { BwRunner } from "./bitwardenClient.js";
import type { VaultOps } from "./vaultOps.js";
import {
  createCredentialSchema,
  envPrefix,
  generatePassword,
  runCreateCredential,
} from "./tools/createCredential.js";
import { runCheckVaultAccess } from "./tools/checkVaultAccess.js";

const PASSWORD = "Fixed-Test-Password-9x!";
const BOT = { clientId: "cid-sentinel", clientSecret: "csecret-sentinel", masterPassword: "master-sentinel" };

const infisical: InfisicalConfig = {
  clientId: "i-id", clientSecret: "i-secret", projectId: "proj", environment: "dev",
  siteUrl: "https://app.infisical.com", secretPath: "/mon-app",
};
const config: SecretsSyncConfig = {
  backend: "infisical", ageKeyPath: "", encryptedSecretsPath: "", infisical,
  bitwarden: {
    serverUrl: "https://vault.bitwarden.com", organizationId: "org-1", collectionId: "col-1",
    credsPath: "/_bitwarden-bot", cliPath: "bw",
  },
};

function fakeOps(initial: Record<string, Record<string, string>> = {}) {
  const store = new Map<string, Map<string, string>>();
  for (const [path, entries] of Object.entries(initial)) store.set(path, new Map(Object.entries(entries)));
  const at = (path: string) => store.get(path) ?? store.set(path, new Map()).get(path)!;
  const ops: VaultOps = {
    async listNames(_c, path) { return [...at(path).keys()]; },
    async getValue(_c, name, path) {
      const v = at(path).get(name);
      if (v === undefined) throw new Error("absent");
      return v;
    },
    async create(_c, name, value, path) {
      if (at(path).has(name)) throw new Error("existe");
      at(path).set(name, value);
    },
    async update(_c, name, value, path) { at(path).set(name, value); },
    async remove(_c, name, path) { at(path).delete(name); },
    async loadBotCreds() { return BOT; },
  };
  return { ops, at };
}

interface Call { args: string[]; env: Record<string, string>; input?: string }
function fakeRunner(opts: { failOn?: string; failStderr?: string } = {}) {
  const calls: Call[] = [];
  const runner: BwRunner = async (_bin, args, o) => {
    calls.push({ args, env: o.env, input: o.input });
    const cmd = args.slice(0, 2).join(" ");
    if (opts.failOn && cmd.startsWith(opts.failOn)) {
      throw new Error(opts.failStderr ?? `bw ${cmd} a échoué`);
    }
    if (args[0] === "unlock") return { stdout: "SESSION-KEY\n", stderr: "" };
    if (cmd === "create item") {
      const item = JSON.parse(Buffer.from(o.input ?? "", "base64").toString("utf8"));
      // le vrai CLI renvoie l'entrée complète, mot de passe compris
      return { stdout: JSON.stringify({ id: "item-1", login: item.login }), stderr: "" };
    }
    if (cmd === "list org-collections") {
      return { stdout: JSON.stringify([{ id: "col-1", name: "agent-credentials" }]), stderr: "" };
    }
    return { stdout: "", stderr: "" };
  };
  return { runner, calls };
}

const baseArgs = createCredentialSchema.parse({ service: "grafana-admin", username: "admin", url: "https://g.example.com/login" });
const deps = (ops: VaultOps, bwRunner?: BwRunner) => ({ config, ops, bwRunner, generatePassword: () => PASSWORD });

test("succès : écrit Infisical + Bitwarden, le mot de passe ne fuit nulle part", async () => {
  process.env.INFISICAL_CLIENT_SECRET = "env-sentinel-should-not-leak";
  const { ops, at } = fakeOps();
  const { runner, calls } = fakeRunner();

  const result = await runCreateCredential(baseArgs, deps(ops, runner));

  assert.deepEqual(result.keys, ["GRAFANA_ADMIN_USERNAME", "GRAFANA_ADMIN_PASSWORD"]);
  assert.equal(result.bitwardenItemId, "item-1");
  assert.equal(result.bitwardenCollection, "agent-credentials");
  assert.equal(result.bitwardenItemName, "mon-app/grafana-admin");
  assert.equal(at("/mon-app").get("GRAFANA_ADMIN_PASSWORD"), PASSWORD);
  assert.equal(at("/mon-app").get("GRAFANA_ADMIN_USERNAME"), "admin");

  assert.ok(!JSON.stringify(result).includes(PASSWORD), "mot de passe dans le résultat");
  for (const c of calls) {
    assert.ok(!c.args.join(" ").includes(PASSWORD), "mot de passe en argv");
    assert.ok(!JSON.stringify(c.env).includes(PASSWORD), "mot de passe dans l'env");
    assert.ok(!JSON.stringify(c.env).includes("env-sentinel-should-not-leak"), "env du MCP hérité");
    for (const s of [BOT.clientId, BOT.clientSecret, BOT.masterPassword]) {
      assert.ok(!c.args.join(" ").includes(s), "identifiant du bot en argv");
      assert.ok(!(c.input ?? "").includes(s), "identifiant du bot en stdin");
    }
  }
  const create = calls.find((c) => c.args[0] === "create")!;
  const sent = Buffer.from(create.input!, "base64").toString("utf8");
  assert.ok(sent.includes(PASSWORD), "le mot de passe doit être dans le stdin");
  assert.equal(create.env.BW_SESSION, "SESSION-KEY");
  assert.ok(calls.some((c) => c.args[0] === "logout"), "logout appelé");
  delete process.env.INFISICAL_CLIENT_SECRET;
});

test("échec Bitwarden : retour arrière Infisical, erreur expurgée", async () => {
  const { ops, at } = fakeOps();
  const { runner } = fakeRunner({ failOn: "create item", failStderr: `boom ${PASSWORD} boom` });

  await assert.rejects(
    () => runCreateCredential(baseArgs, deps(ops, runner)),
    (err: Error) => {
      assert.ok(!err.message.includes(PASSWORD), "mot de passe dans l'erreur");
      assert.ok(err.message.includes("***"));
      return true;
    }
  );
  assert.equal(at("/mon-app").size, 0, "les clés Infisical doivent être supprimées");
});

test("doublon sans overwrite : refus, rien n'est écrit", async () => {
  const { ops, at } = fakeOps({ "/mon-app": { GRAFANA_ADMIN_PASSWORD: "ancien" } });
  const { runner, calls } = fakeRunner();

  await assert.rejects(() => runCreateCredential(baseArgs, deps(ops, runner)), /déjà présentes/);
  assert.equal(at("/mon-app").get("GRAFANA_ADMIN_PASSWORD"), "ancien");
  assert.equal(calls.length, 0);
});

test("overwrite + échec Bitwarden : l'ancienne valeur est restaurée", async () => {
  const { ops, at } = fakeOps({ "/mon-app": { GRAFANA_ADMIN_USERNAME: "old-user", GRAFANA_ADMIN_PASSWORD: "old-pass" } });
  const { runner } = fakeRunner({ failOn: "create item" });

  await assert.rejects(() => runCreateCredential({ ...baseArgs, overwrite: true }, deps(ops, runner)));
  assert.equal(at("/mon-app").get("GRAFANA_ADMIN_USERNAME"), "old-user");
  assert.equal(at("/mon-app").get("GRAFANA_ADMIN_PASSWORD"), "old-pass");
});

test("dryRun : aucune écriture, aucun appel bw", async () => {
  const { ops, at } = fakeOps();
  const { runner, calls } = fakeRunner();

  const result = await runCreateCredential({ ...baseArgs, dryRun: true }, deps(ops, runner));
  assert.equal(result.dryRun, true);
  assert.equal(at("/mon-app").size, 0);
  assert.equal(calls.length, 0);
});

test("Bitwarden non configuré : erreur explicite", async () => {
  const { ops } = fakeOps();
  await assert.rejects(
    () => runCreateCredential(baseArgs, { ...deps(ops), config: { ...config, bitwarden: null } }),
    /Bitwarden n'est pas configuré/
  );
});

test("générateur : longueur, jeu de caractères, une classe de chaque", () => {
  for (let i = 0; i < 50; i++) {
    const p = generatePassword(32, true);
    assert.equal(p.length, 32);
    assert.match(p, /[a-z]/);
    assert.match(p, /[A-Z]/);
    assert.match(p, /[0-9]/);
    assert.match(p, /[!@#$%^&*\-_=+]/);
    assert.match(p, /^[a-zA-Z0-9!@#$%^&*\-_=+]+$/);
    assert.doesNotMatch(p, /[lIO01]/);
  }
  assert.match(generatePassword(24, false), /^[a-zA-Z0-9]{24}$/);
  assert.notEqual(generatePassword(32, true), generatePassword(32, true));
});

test("envPrefix et validation du nom de service", () => {
  assert.equal(envPrefix("grafana-admin"), "GRAFANA_ADMIN");
  assert.throws(() => createCredentialSchema.parse({ service: "a b", username: "u" }));
  assert.throws(() => createCredentialSchema.parse({ service: "ok", username: "u", passwordLength: 8 }));
});

test("checkVaultAccess : tout vrai quand tout est branché", async () => {
  const { ops } = fakeOps({ "/_bitwarden-bot": { BW_CLIENTID: "x", BW_CLIENTSECRET: "x", BW_PASSWORD: "x" } });
  const { runner } = fakeRunner();
  const report = await runCheckVaultAccess(config, ops, runner);
  assert.deepEqual(Object.values(report), Array(Object.keys(report).length).fill(true));
});

test("checkVaultAccess : identifiants du bot absents → s'arrête là", async () => {
  const { ops, at } = fakeOps();
  const { runner, calls } = fakeRunner();
  const report = await runCheckVaultAccess(config, ops, runner);
  assert.equal(report.infisicalWriteOk, true);
  assert.equal(report.botCredsPresent, false);
  assert.equal(report.bitwardenLoginOk, false);
  assert.equal(calls.length, 0);
  assert.equal(at("/mon-app").size, 0, "la sonde doit être nettoyée");
});
