/**
 * bitwardenClient.ts — MCP secrets-sync
 * Enveloppe du CLI officiel `bw`. Centralise TOUS les appels à Bitwarden : les
 * tools n'exécutent jamais de sous-processus eux-mêmes.
 *
 * Règles de sécurité (cf. AGENTS.md "Ne jamais faire imprimer la valeur d'un
 * secret") :
 *  - aucun secret en argument de commande (visible dans la liste des process) :
 *    identifiants et session passent par l'environnement, le contenu de l'entrée
 *    par stdin ;
 *  - dossier de données du CLI isolé et supprimé après chaque appel : pas de
 *    session qui traîne sur le disque, pas d'interférence avec un `bw` perso ;
 *  - environnement du process enfant restreint à une liste blanche : il ne
 *    reçoit PAS les variables Infisical du MCP ;
 *  - la sortie standard de `bw create item` contient l'entrée complète (mot de
 *    passe compris) : on n'en extrait que l'id, jamais le reste.
 */

import { execFile } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { BitwardenConfig, InfisicalConfig } from "./secrets.js";
import { getInfisicalSecretValue } from "./infisicalClient.js";

export interface BitwardenCreds {
  clientId: string;
  clientSecret: string;
  masterPassword: string;
}

export interface LoginItemInput {
  /** Nom affiché dans le coffre (ex: "mon-app/grafana-admin"). */
  name: string;
  username: string;
  password: string;
  /** URI de connexion, utilisée par l'autofill du navigateur. */
  url?: string;
  notes?: string;
}

export interface BitwardenSession {
  /** Crée l'entrée dans l'organisation/collection configurées. Retourne uniquement l'id. */
  createLoginItem(input: LoginItemInput): Promise<{ id: string }>;
  /** Collections de l'organisation (id + nom, aucun secret). */
  listOrgCollections(): Promise<Array<{ id: string; name: string }>>;
}

export interface BwRunOptions {
  env: Record<string, string>;
  input?: string;
}
export type BwRunner = (
  bin: string,
  args: string[],
  opts: BwRunOptions
) => Promise<{ stdout: string; stderr: string }>;

/** Erreur du CLI : le message ne contient que le nom de la commande et son stderr. */
export class BwError extends Error {}

export const defaultBwRunner: BwRunner = (bin, args, opts) =>
  new Promise((resolve, reject) => {
    const child = execFile(
      bin,
      args,
      {
        env: opts.env,
        encoding: "utf8",
        maxBuffer: 10 * 1024 * 1024,
        windowsHide: true,
        timeout: 60_000,
      },
      (err, stdout, stderr) => {
        if (err) {
          const cmd = args.slice(0, 2).join(" ");
          reject(new BwError(`bw ${cmd} a échoué : ${String(stderr).trim().slice(0, 300) || err.message}`));
          return;
        }
        resolve({ stdout, stderr });
      }
    );
    child.stdin?.end(opts.input ?? "");
  });

const ENV_ALLOWLIST = [
  "PATH", "Path", "PATHEXT", "SystemRoot", "SYSTEMROOT", "windir",
  "TEMP", "TMP", "HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA",
  "HTTP_PROXY", "HTTPS_PROXY", "NO_PROXY", "http_proxy", "https_proxy", "no_proxy",
  "NODE_EXTRA_CA_CERTS", "SSL_CERT_FILE",
];

/** Environnement minimal pour le CLI (liste blanche, pas de fuite des variables du MCP). */
export function safeBaseEnv(source: NodeJS.ProcessEnv = process.env): Record<string, string> {
  const env: Record<string, string> = {};
  for (const name of ENV_ALLOWLIST) {
    const value = source[name];
    if (value !== undefined) env[name] = value;
  }
  return env;
}

/**
 * Ouvre une session Bitwarden isolée (login API key + unlock + sync), exécute
 * `fn`, puis se déconnecte et supprime le dossier de données — même en cas d'erreur.
 */
export async function withBitwardenSession<T>(
  cfg: BitwardenConfig,
  creds: BitwardenCreds,
  fn: (session: BitwardenSession) => Promise<T>,
  runner: BwRunner = defaultBwRunner
): Promise<T> {
  const dataDir = mkdtempSync(join(tmpdir(), "bw-agent-"));
  const base: Record<string, string> = {
    ...safeBaseEnv(),
    BITWARDENCLI_APPDATA_DIR: dataDir,
    BW_NOINTERACTION: "true",
  };
  const run = (args: string[], extraEnv: Record<string, string> = {}, input?: string) =>
    runner(cfg.cliPath, args, { env: { ...base, ...extraEnv }, input });

  try {
    await run(["config", "server", cfg.serverUrl]);
    await run(["login", "--apikey"], {
      BW_CLIENTID: creds.clientId,
      BW_CLIENTSECRET: creds.clientSecret,
    });
    const unlocked = await run(["unlock", "--passwordenv", "BW_PASSWORD", "--raw"], {
      BW_PASSWORD: creds.masterPassword,
    });
    const sessionKey = unlocked.stdout.trim();
    if (!sessionKey) throw new BwError("bw unlock n'a renvoyé aucune clé de session.");
    const sessionEnv = { BW_SESSION: sessionKey };

    await run(["sync"], sessionEnv);

    return await fn({
      async createLoginItem(input) {
        const item = {
          organizationId: cfg.organizationId,
          collectionIds: [cfg.collectionId],
          folderId: null,
          type: 1,
          name: input.name,
          notes: input.notes ?? null,
          favorite: false,
          fields: [],
          login: {
            uris: input.url ? [{ match: null, uri: input.url }] : [],
            username: input.username,
            password: input.password,
            totp: null,
          },
          secureNote: null,
          card: null,
          identity: null,
          reprompt: 0,
        };
        // JSON encodé en base64 envoyé par STDIN (jamais en argument).
        const encoded = Buffer.from(JSON.stringify(item), "utf8").toString("base64");
        const created = await run(["create", "item"], sessionEnv, encoded);
        // La sortie contient l'entrée complète (mot de passe compris) : on ne garde que l'id.
        const id = JSON.parse(created.stdout)?.id;
        if (typeof id !== "string") throw new BwError("bw create item n'a pas renvoyé d'id.");
        return { id };
      },

      async listOrgCollections() {
        const listed = await run(
          ["list", "org-collections", "--organizationid", cfg.organizationId],
          sessionEnv
        );
        const parsed = JSON.parse(listed.stdout);
        return (Array.isArray(parsed) ? parsed : []).map((c: any) => ({
          id: String(c.id),
          name: String(c.name),
        }));
      },
    });
  } finally {
    try {
      await run(["logout"]);
    } catch {
      // déjà déconnecté ou échec de login : rien à faire
    }
    rmSync(dataDir, { recursive: true, force: true });
  }
}

/**
 * Lit les identifiants du compte bot dans Infisical (dossier `credsPath`).
 * Les valeurs restent en mémoire du process, jamais renvoyées ni loggées.
 */
export async function loadBitwardenCreds(
  infisical: InfisicalConfig,
  bw: BitwardenConfig
): Promise<BitwardenCreds> {
  const [clientId, clientSecret, masterPassword] = await Promise.all([
    getInfisicalSecretValue(infisical, "BW_CLIENTID", bw.credsPath),
    getInfisicalSecretValue(infisical, "BW_CLIENTSECRET", bw.credsPath),
    getInfisicalSecretValue(infisical, "BW_PASSWORD", bw.credsPath),
  ]);
  return { clientId, clientSecret, masterPassword };
}
