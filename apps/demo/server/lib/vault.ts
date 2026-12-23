import { spawn } from "node:child_process";
import { createCipheriv, createDecipheriv, randomBytes } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { dataDir } from "./db";
import { InfisicalClient, infisicalConfig } from "./infisical";
import { scopePath, type Scope, type VaultProvider } from "./types";

// Repli prévu par le plan (§9 étape 2) : fichier chiffré local tant qu'Infisical n'est pas lancé.
// AES-256-GCM de Node ; la clé reste sur la machine, hors git.
abstract class BaseVault {
  protected abstract values(scope: Scope): Promise<Record<string, string>> | Record<string, string>;
  /** `keys` : « NOM » ou « VARIABLE=NOM ». La valeur n'existe que dans l'environnement du processus lancé. */
  async runWith(scopes: Scope[], keys: string[], program: string, args: string[], cwd: string) {
    const found = await Promise.all(scopes.map((s) => this.values(s))), env: Record<string, string> = {};
    for (const k of keys) {
      const [name, key = name] = k.split("=") as [string, string?];
      const v = found.map((f) => f[key]).find((x) => x !== undefined); // le plus précis d'abord
      if (v === undefined) throw new Error(`Accès absent du Vault : ${key}`);
      env[name] = v;
    }
    return execWith(env, program, args, cwd);
  }
}

export class LocalVault extends BaseVault implements VaultProvider {
  constructor(private readonly dir = dataDir) { super(); }
  protected values(s: Scope) { return this.load()[scopePath(s)] ?? {}; }
  private key(): Buffer {
    const f = join(this.dir, "vault.key");
    if (!existsSync(f)) { mkdirSync(this.dir, { recursive: true }); writeFileSync(f, randomBytes(32), { mode: 0o600 }); }
    return readFileSync(f);
  }
  private load(): Record<string, Record<string, string>> {
    const f = join(this.dir, "vault.enc");
    if (!existsSync(f)) return {};
    const b = readFileSync(f);
    const d = createDecipheriv("aes-256-gcm", this.key(), b.subarray(0, 12));
    d.setAuthTag(b.subarray(12, 28));
    return JSON.parse(Buffer.concat([d.update(b.subarray(28)), d.final()]).toString("utf8"));
  }
  /** Secret du compte, pour le serveur uniquement (voir serverSecret). */
  secret(key: string) { return this.load()[scopePath({ kind: "global" })]?.[key]; }
  async listKeys(scope: Scope) { return Object.keys(this.load()[scopePath(scope)] ?? {}).sort(); }
  async put(scope: Scope, key: string, value: string) {
    const all = this.load();
    (all[scopePath(scope)] ??= {})[key] = value;
    const iv = randomBytes(12), c = createCipheriv("aes-256-gcm", this.key(), iv);
    const enc = Buffer.concat([c.update(JSON.stringify(all), "utf8"), c.final()]);
    writeFileSync(join(this.dir, "vault.enc"), Buffer.concat([iv, c.getAuthTag(), enc]), { mode: 0o600 });
  }
}

async function execWith(env: Record<string, string>, program: string, args: string[], cwd: string) {
    const base = Object.fromEntries(["PATH", "Path", "SystemRoot", "ComSpec", "TEMP", "TMP", "APPDATA", "LOCALAPPDATA", "USERPROFILE", "HOME"]
      .flatMap((k) => (process.env[k] ? [[k, process.env[k]!]] : [])));
    const res = await new Promise<{ output: string; code: number }>((resolve) => {
      // `shell` seulement pour les .cmd Windows ; program/args sont fixés par le serveur, jamais par un agent.
      const p = spawn(program, args, { cwd, env: { ...base, ...env }, shell: process.platform === "win32" });
      let out = "";
      p.stdout.on("data", (d) => (out += d));
      p.stderr.on("data", (d) => (out += d));
      p.on("error", (e) => resolve({ output: e.message, code: 1 }));
      p.on("close", (code) => resolve({ output: out, code: code ?? 1 }));
    });
    return { code: res.code, output: mask(res.output, env) };
}

export class InfisicalVault extends BaseVault implements VaultProvider {
  constructor(private readonly client: InfisicalClient) { super(); }
  // Global = racine Infisical ; projet = /acrom/<id>.
  private folder(s: Scope) { return s.kind === "global" ? "/" : s.kind === "project" ? `/acrom/${s.projectId}` : `/acrom/accounts/${s.provider}-${s.label}`; }
  protected values(s: Scope) { return this.client.read(this.folder(s)); }
  async listKeys(s: Scope) { return Object.keys(await this.values(s)).sort(); }
  async put(s: Scope, key: string, value: string) { await this.client.write(this.folder(s), key, value); }
}
export function mask(text: string, secrets: Record<string, string>) {
  return Object.entries(secrets).reduce((t, [k, v]) => (v ? t.split(v).join(`***${k}***`) : t), text);
}
const config = infisicalConfig();
const client = config ? new InfisicalClient(config) : null;
export const vaultName = client ? "Infisical" : "coffre local chiffré";
export const vault: VaultProvider = client ? new InfisicalVault(client) : new LocalVault();

/** Réservé au serveur (clé du fournisseur de modèles) : jamais exposé par une route ni par un outil d'agent. */
export async function serverSecret(key: string) {
  const v = client ? (await client.read("/"))[key] : new LocalVault().secret(key);
  if (!v) throw new Error(`Accès absent du Vault : ${key}`);
  return v;
}
