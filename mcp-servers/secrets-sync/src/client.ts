/**
 * client.ts — MCP secrets-sync
 * Exécute sops pour déchiffrer secrets.enc.yaml et retourne les paires clé/valeur.
 * Centralise tous les appels à sops : les tools ne lancent jamais de sous-processus.
 *
 * `getSecrets()` est le point d'entrée commun utilisé par les tools : il choisit
 * le backend (SOPS+age ou Infisical) selon SECRETS_BACKEND, pour que
 * decryptSecrets/pushToProvider n'aient jamais à connaître la source réelle.
 */

import { execFileSync } from "node:child_process";
import { loadConfig } from "./secrets.js";
import { fetchInfisicalSecrets } from "./infisicalClient.js";

export interface DecryptedSecrets {
  [key: string]: string;
}

/**
 * Retourne les secrets depuis le backend configuré (SECRETS_BACKEND).
 * Point d'entrée unique à utiliser par les tools — ne pas appeler
 * decryptSecrets()/fetchInfisicalSecrets() directement en dehors d'ici.
 */
export async function getSecrets(): Promise<DecryptedSecrets> {
  const config = loadConfig();

  if (config.backend === "infisical") {
    if (!config.infisical) {
      throw new Error("Config Infisical manquante alors que SECRETS_BACKEND=infisical.");
    }
    return fetchInfisicalSecrets(config.infisical);
  }

  return decryptSecrets();
}

/**
 * Déchiffre secrets.enc.yaml via SOPS et retourne un objet clé/valeur.
 * Les valeurs ne sont jamais loggées.
 */
export function decryptSecrets(): DecryptedSecrets {
  const { ageKeyPath, encryptedSecretsPath } = loadConfig();

  try {
    const output = execFileSync(
      "sops",
      ["--decrypt", "--output-type", "dotenv", encryptedSecretsPath],
      {
        env: { ...process.env, SOPS_AGE_KEY_FILE: ageKeyPath },
        encoding: "utf8",
      }
    );

    const secrets: DecryptedSecrets = {};
    for (const line of output.split("\n")) {
      const trimmed = line.trim();
      if (!trimmed || trimmed.startsWith("#")) continue;
      const eqIdx = trimmed.indexOf("=");
      if (eqIdx === -1) continue;
      const key = trimmed.slice(0, eqIdx);
      const value = trimmed.slice(eqIdx + 1).replace(/^["']|["']$/g, "");
      secrets[key] = value;
    }
    return secrets;
  } catch (err) {
    throw new Error(
      `Échec déchiffrement SOPS : ${(err as Error).message}\n` +
        `Vérifiez que 'sops' est installé et que AGE_KEY_FILE pointe vers votre clé.`
    );
  }
}
