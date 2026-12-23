/**
 * secrets.ts — MCP secrets-sync
 * Charge la config du coffre-fort. Deux backends possibles (SECRETS_BACKEND) :
 *   - "sops"      (défaut) : secrets.enc.yaml + age.key, déchiffrés localement.
 *   - "infisical" : projet Infisical (cloud gratuit, ou self-hosted plus tard
 *                   via INFISICAL_SITE_URL) — lecture via l'API/SDK.
 * Aucune valeur de secret n'est jamais codée en dur ici : uniquement les
 * chemins/identifiants nécessaires pour aller les chercher.
 */

export type SecretsBackend = "sops" | "infisical";

export interface InfisicalConfig {
  /** Client ID de la machine identity (Universal Auth). */
  clientId: string;
  /** Client secret de la machine identity (Universal Auth). */
  clientSecret: string;
  /** ID du projet Infisical. */
  projectId: string;
  /** Environnement Infisical (dev/staging/prod ou slug custom). */
  environment: string;
  /** URL de l'instance — cloud par défaut, VPS self-hosted plus tard sans changer le code. */
  siteUrl: string;
  /**
   * Dossier Infisical à lire (ex: "/mon-app"). Un seul projet Infisical peut
   * être partagé entre plusieurs apps — chaque app a son dossier, créé par
   * `infisical_secret_folder` dans terraform/environments/<app>. Défaut "/"
   * (racine, comportement historique — tokens de compte partagés).
   */
  secretPath: string;
}

/**
 * Config Bitwarden — OPTIONNELLE. Sert uniquement à l'outil createCredential
 * (écrire un identifiant/mot de passe dans le coffre côté humain). Aucun
 * secret ici : les identifiants du compte "bot" (BW_CLIENTID, BW_CLIENTSECRET,
 * BW_PASSWORD) sont lus à l'exécution dans Infisical, dossier `credsPath`.
 */
export interface BitwardenConfig {
  /** Serveur Bitwarden (cloud US par défaut, EU ou Vaultwarden auto-hébergé sinon). */
  serverUrl: string;
  /** ID de l'organisation qui contient la collection (un UUID, pas un secret). */
  organizationId: string;
  /** ID de la collection où le bot écrit (un UUID, pas un secret). */
  collectionId: string;
  /** Dossier Infisical contenant BW_CLIENTID / BW_CLIENTSECRET / BW_PASSWORD du bot. */
  credsPath: string;
  /** Binaire du CLI Bitwarden ("bw" par défaut, surchargeable). */
  cliPath: string;
}

export interface SecretsSyncConfig {
  backend: SecretsBackend;
  /** Chemin vers le fichier age.key (clé de déchiffrement SOPS). */
  ageKeyPath: string;
  /** Chemin vers secrets.enc.yaml dans le repo. */
  encryptedSecretsPath: string;
  /** Renseigné uniquement si backend === "infisical". */
  infisical: InfisicalConfig | null;
  /** Renseigné uniquement si BITWARDEN_ORGANIZATION_ID et BITWARDEN_COLLECTION_ID sont définis. */
  bitwarden: BitwardenConfig | null;
}

export function loadConfig(): SecretsSyncConfig {
  const backend = (process.env.SECRETS_BACKEND ?? "sops") as SecretsBackend;

  const ageKeyPath =
    process.env.SOPS_AGE_KEY_FILE ?? `${process.env.HOME ?? ""}/.config/sops/age/keys.txt`;
  const encryptedSecretsPath =
    process.env.SECRETS_ENC_PATH ?? "secrets/secrets.enc.yaml";

  let infisical: InfisicalConfig | null = null;

  if (backend === "infisical") {
    const clientId = process.env.INFISICAL_CLIENT_ID;
    const clientSecret = process.env.INFISICAL_CLIENT_SECRET;
    const projectId = process.env.INFISICAL_PROJECT_ID;

    if (!clientId || !clientSecret || !projectId) {
      throw new Error(
        "SECRETS_BACKEND=infisical requiert INFISICAL_CLIENT_ID, INFISICAL_CLIENT_SECRET " +
          "et INFISICAL_PROJECT_ID dans l'environnement (machine identity Universal Auth). " +
          "Ces identifiants ne doivent jamais être codés en dur — à fournir via votre " +
          "gestionnaire de secrets local (1Password, `infisical run`, secret CI...)."
      );
    }

    infisical = {
      clientId,
      clientSecret,
      projectId,
      environment: process.env.INFISICAL_ENV ?? "dev",
      // Défaut = cloud Infisical (app.infisical.com). Pointera vers le VPS
      // self-hosted (ex: https://secrets.tondomaine.com) une fois la
      // migration faite — voir docs/secrets-migration.md. Aucun autre
      // changement de code nécessaire. Si ton compte est spécifiquement sur
      // la région EU (eu.infisical.com), surcharge via INFISICAL_SITE_URL.
      siteUrl: process.env.INFISICAL_SITE_URL ?? "https://app.infisical.com",
      secretPath: process.env.INFISICAL_SECRET_PATH ?? "/",
    };
  }

  // Bitwarden : totalement optionnel, ne change rien au comportement existant
  // tant que les deux identifiants de collection ne sont pas fournis.
  let bitwarden: BitwardenConfig | null = null;
  const bwOrgId = process.env.BITWARDEN_ORGANIZATION_ID;
  const bwCollectionId = process.env.BITWARDEN_COLLECTION_ID;
  if (bwOrgId && bwCollectionId) {
    bitwarden = {
      serverUrl: process.env.BITWARDEN_SERVER_URL ?? "https://vault.bitwarden.com",
      organizationId: bwOrgId,
      collectionId: bwCollectionId,
      credsPath: process.env.BITWARDEN_CREDS_PATH ?? "/_bitwarden-bot",
      cliPath: process.env.BITWARDEN_CLI_PATH ?? "bw",
    };
  }

  return { backend, ageKeyPath, encryptedSecretsPath, infisical, bitwarden };
}
