import { randomInt } from "node:crypto";
import { z } from "zod";

import { loadConfig } from "../secrets.js";
import type { SecretsSyncConfig } from "../secrets.js";
import { withBitwardenSession } from "../bitwardenClient.js";
import type { BwRunner } from "../bitwardenClient.js";
import { defaultVaultOps } from "../vaultOps.js";
import type { VaultOps } from "../vaultOps.js";

export const createCredentialSchema = z.object({
  /** Nom du service, ex: "grafana-admin" → clés GRAFANA_ADMIN_USERNAME / GRAFANA_ADMIN_PASSWORD. */
  service: z
    .string()
    .regex(/^[a-zA-Z0-9][a-zA-Z0-9-]{0,40}$/, "lettres, chiffres et tirets uniquement (41 max)"),
  username: z.string().min(1).max(200),
  /** URL de la page de login : sert à l'autofill du navigateur. */
  url: z.string().url().optional(),
  passwordLength: z.number().int().min(16).max(128).optional().default(32),
  /** Mettre false pour les services qui refusent les caractères spéciaux. */
  symbols: z.boolean().optional().default(true),
  /** Remplace des clés Infisical existantes (sinon refus). L'ancienne entrée Bitwarden n'est PAS supprimée. */
  overwrite: z.boolean().optional().default(false),
  /** Vérifie la configuration et les doublons sans rien écrire. */
  dryRun: z.boolean().optional().default(false),
});

export type CreateCredentialArgs = z.infer<typeof createCredentialSchema>;

export interface CreateCredentialResult {
  dryRun: boolean;
  keys: string[];
  bitwardenItemName: string;
  bitwardenItemId?: string;
  bitwardenCollection?: string;
  overwrote: boolean;
}

export interface CreateCredentialDeps {
  config: SecretsSyncConfig;
  generatePassword: (length: number, symbols: boolean) => string;
  ops: VaultOps;
  bwRunner?: BwRunner;
}

const LOWER = "abcdefghijkmnopqrstuvwxyz"; // sans l
const UPPER = "ABCDEFGHJKLMNPQRSTUVWXYZ"; // sans I et O
const DIGITS = "23456789"; // sans 0 et 1
const SYMBOLS = "!@#$%^&*-_=+";

/** Mot de passe aléatoire (CSPRNG), au moins un caractère de chaque classe. */
export function generatePassword(length: number, symbols: boolean): string {
  const classes = symbols ? [LOWER, UPPER, DIGITS, SYMBOLS] : [LOWER, UPPER, DIGITS];
  const all = classes.join("");
  const chars = classes.map((set) => set[randomInt(set.length)]);
  while (chars.length < length) chars.push(all[randomInt(all.length)]);
  // Fisher-Yates : les caractères "garantis" ne restent pas en tête.
  for (let i = chars.length - 1; i > 0; i--) {
    const j = randomInt(i + 1);
    [chars[i], chars[j]] = [chars[j], chars[i]];
  }
  return chars.join("");
}

export function envPrefix(service: string): string {
  return service.toUpperCase().replace(/[^A-Z0-9]/g, "_");
}

function projectLabel(secretPath: string): string {
  const label = secretPath.replace(/^\/+|\/+$/g, "");
  return label || "repo";
}

export async function runCreateCredential(
  args: CreateCredentialArgs,
  deps: CreateCredentialDeps = { config: loadConfig(), generatePassword, ops: defaultVaultOps }
): Promise<CreateCredentialResult> {
  const { config, ops } = deps;
  const infisical = config.infisical;
  const bw = config.bitwarden;

  if (!infisical) {
    throw new Error("createCredential requiert SECRETS_BACKEND=infisical.");
  }
  if (!bw) {
    throw new Error(
      "Bitwarden n'est pas configuré : définir BITWARDEN_ORGANIZATION_ID et " +
        "BITWARDEN_COLLECTION_ID dans .mcp.json (voir docs/bitwarden-setup.md)."
    );
  }

  const prefix = envPrefix(args.service);
  const userKey = `${prefix}_USERNAME`;
  const passKey = `${prefix}_PASSWORD`;
  const secretPath = infisical.secretPath;
  const itemName = `${projectLabel(secretPath)}/${args.service}`;

  const existing = new Set(await ops.listNames(infisical, secretPath));
  const clashes = [userKey, passKey].filter((k) => existing.has(k));
  if (clashes.length > 0 && !args.overwrite) {
    throw new Error(
      `Clés déjà présentes dans ${secretPath} : ${clashes.join(", ")}. ` +
        "Rien n'a été modifié. Utiliser overwrite: true pour les remplacer."
    );
  }

  const base: CreateCredentialResult = {
    dryRun: args.dryRun,
    keys: [userKey, passKey],
    bitwardenItemName: itemName,
    overwrote: clashes.length > 0,
  };
  if (args.dryRun) return base;

  const password = deps.generatePassword(args.passwordLength, args.symbols);
  const redact = (text: string) => text.split(password).join("***");

  // État précédent des clés remplacées, gardé en mémoire pour pouvoir restaurer.
  const previous = new Map<string, string>();
  for (const key of clashes) {
    previous.set(key, await ops.getValue(infisical, key, secretPath));
  }

  const written: string[] = [];
  const upsert = async (key: string, value: string) => {
    if (previous.has(key)) await ops.update(infisical, key, value, secretPath);
    else await ops.create(infisical, key, value, secretPath);
    written.push(key);
  };
  const rollback = async () => {
    for (const key of written.reverse()) {
      try {
        if (previous.has(key)) {
          await ops.update(infisical, key, previous.get(key)!, secretPath);
        } else {
          await ops.remove(infisical, key, secretPath);
        }
      } catch {
        // on continue : le rapport d'erreur liste ce qui a pu rester
      }
    }
  };

  try {
    await upsert(userKey, args.username);
    await upsert(passKey, password);
  } catch (err) {
    await rollback();
    throw new Error(`Écriture Infisical échouée, retour arrière effectué : ${redact((err as Error).message)}`);
  }

  try {
    const creds = await ops.loadBotCreds(infisical, bw);
    const { id, collectionName } = await withBitwardenSession(
      bw,
      creds,
      async (session) => {
        const created = await session.createLoginItem({
          name: itemName,
          username: args.username,
          password,
          url: args.url,
          notes: "Créé par l'agent (createCredential). Valeur de référence : Infisical.",
        });
        const collections = await session.listOrgCollections();
        return {
          id: created.id,
          collectionName: collections.find((c) => c.id === bw.collectionId)?.name ?? bw.collectionId,
        };
      },
      deps.bwRunner
    );
    return { ...base, bitwardenItemId: id, bitwardenCollection: collectionName };
  } catch (err) {
    await rollback();
    throw new Error(
      "Bitwarden a échoué, les clés Infisical de cet appel ont été annulées : " +
        redact((err as Error).message)
    );
  }
}
