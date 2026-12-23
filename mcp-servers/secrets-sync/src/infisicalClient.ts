/**
 * infisicalClient.ts — MCP secrets-sync
 * Lit les secrets depuis un projet Infisical (cloud aujourd'hui, self-hosted
 * plus tard sur le même code — seul `siteUrl` change). Centralise l'appel au
 * SDK : les tools ne parlent jamais directement à `@infisical/sdk`.
 * Authentification par machine identity (Universal Auth), adaptée à un usage
 * serveur/CI — jamais un token utilisateur interactif.
 */

import { InfisicalSDK } from "@infisical/sdk";
import type { InfisicalConfig } from "./secrets.js";
import type { DecryptedSecrets } from "./client.js";

// Un client par (siteUrl) — évite de ré-authentifier à chaque appel de tool
// tant que le process MCP reste en vie.
const clientCache = new Map<string, InfisicalSDK>();

async function getAuthenticatedClient(cfg: InfisicalConfig): Promise<InfisicalSDK> {
  const cached = clientCache.get(cfg.siteUrl);
  if (cached) return cached;

  const client = new InfisicalSDK({ siteUrl: cfg.siteUrl });
  await client.auth().universalAuth.login({
    clientId: cfg.clientId,
    clientSecret: cfg.clientSecret,
  });

  clientCache.set(cfg.siteUrl, client);
  return client;
}

function normalizeList(response: unknown): any[] {
  // Même normalisation défensive que fetchInfisicalSecrets (le shape du SDK a varié).
  return Array.isArray(response) ? response : (response as any)?.secrets ?? [];
}

/** Noms des secrets d'un dossier. Les valeurs ne sont JAMAIS demandées à l'API. */
export async function listInfisicalSecretNames(
  cfg: InfisicalConfig,
  secretPath: string
): Promise<string[]> {
  const client = await getAuthenticatedClient(cfg);
  const response = await client.secrets().listSecrets({
    projectId: cfg.projectId,
    environment: cfg.environment,
    secretPath,
    viewSecretValue: false,
  });
  return normalizeList(response)
    .map((s) => s.secretKey ?? s.secretName)
    .filter((n): n is string => typeof n === "string");
}

/**
 * Valeur d'UN secret précis. Usage interne uniquement (ex: identifiants du
 * compte bot Bitwarden injectés dans un process enfant) — ne jamais renvoyer
 * cette valeur depuis un tool MCP ni la logguer.
 */
export async function getInfisicalSecretValue(
  cfg: InfisicalConfig,
  name: string,
  secretPath: string
): Promise<string> {
  const client = await getAuthenticatedClient(cfg);
  const secret: any = await client.secrets().getSecret({
    projectId: cfg.projectId,
    environment: cfg.environment,
    secretName: name,
    secretPath,
    viewSecretValue: true,
  });
  const value = secret?.secretValue;
  if (typeof value !== "string" || value === "") {
    throw new Error(`Secret ${name} introuvable ou vide dans ${secretPath}.`);
  }
  return value;
}

export async function createInfisicalSecret(
  cfg: InfisicalConfig,
  name: string,
  value: string,
  secretPath: string
): Promise<void> {
  const client = await getAuthenticatedClient(cfg);
  await client.secrets().createSecret(name, {
    projectId: cfg.projectId,
    environment: cfg.environment,
    secretValue: value,
    secretPath,
  });
}

export async function updateInfisicalSecret(
  cfg: InfisicalConfig,
  name: string,
  value: string,
  secretPath: string
): Promise<void> {
  const client = await getAuthenticatedClient(cfg);
  await client.secrets().updateSecret(name, {
    projectId: cfg.projectId,
    environment: cfg.environment,
    secretValue: value,
    secretPath,
  });
}

export async function deleteInfisicalSecret(
  cfg: InfisicalConfig,
  name: string,
  secretPath: string
): Promise<void> {
  const client = await getAuthenticatedClient(cfg);
  await client.secrets().deleteSecret(name, {
    projectId: cfg.projectId,
    environment: cfg.environment,
    secretPath,
  });
}

/**
 * Récupère tous les secrets du projet/environnement configuré et les retourne
 * sous la même forme que `decryptSecrets()` (SOPS) — clé/valeur — pour rester
 * un remplacement transparent côté tools.
 */
export async function fetchInfisicalSecrets(cfg: InfisicalConfig): Promise<DecryptedSecrets> {
  try {
    const client = await getAuthenticatedClient(cfg);

    const response = await client.secrets().listSecrets({
      projectId: cfg.projectId,
      environment: cfg.environment,
      secretPath: cfg.secretPath,
      viewSecretValue: true,
    });

    // Le SDK a changé de shape entre versions (tableau direct vs { secrets: [...] },
    // secretKey vs secretName) — on normalise défensivement plutôt que de figer un
    // seul format. À ajuster si `npm ls @infisical/sdk` diffère de ce qui est attendu.
    const list: any[] = Array.isArray(response) ? response : (response as any)?.secrets ?? [];

    const result: DecryptedSecrets = {};
    for (const secret of list) {
      const key = secret.secretKey ?? secret.secretName;
      const value = secret.secretValue;
      if (key && value !== undefined) {
        result[key] = value;
      }
    }
    return result;
  } catch (err) {
    throw new Error(
      `Échec lecture Infisical (projet ${cfg.projectId}, env ${cfg.environment}) : ` +
        `${(err as Error).message}\n` +
        `Vérifiez INFISICAL_CLIENT_ID/INFISICAL_CLIENT_SECRET et que la machine identity ` +
        `a bien accès à ce projet/environnement.`
    );
  }
}
