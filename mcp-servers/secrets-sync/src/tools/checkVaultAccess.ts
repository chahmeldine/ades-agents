import { z } from "zod";

import { loadConfig } from "../secrets.js";
import type { SecretsSyncConfig } from "../secrets.js";
import { withBitwardenSession } from "../bitwardenClient.js";
import type { BwRunner } from "../bitwardenClient.js";
import { defaultVaultOps } from "../vaultOps.js";
import type { VaultOps } from "../vaultOps.js";

export const checkVaultAccessSchema = z.object({});

export interface VaultAccessReport {
  infisicalBackend: boolean;
  infisicalListOk: boolean;
  infisicalWriteOk: boolean;
  bitwardenConfigured: boolean;
  botCredsPresent: boolean;
  bitwardenLoginOk: boolean;
  collectionReachable: boolean;
}

const PROBE_KEY = "ZZ_ACCESS_CHECK_PROBE";
const BOT_KEYS = ["BW_CLIENTID", "BW_CLIENTSECRET", "BW_PASSWORD"];

/** Lecture seule côté humain : uniquement des booléens, aucune valeur, aucun message d'erreur brut. */
export async function runCheckVaultAccess(
  config: SecretsSyncConfig = loadConfig(),
  ops: VaultOps = defaultVaultOps,
  bwRunner?: BwRunner
): Promise<VaultAccessReport> {
  const report: VaultAccessReport = {
    infisicalBackend: config.infisical !== null,
    infisicalListOk: false,
    infisicalWriteOk: false,
    bitwardenConfigured: config.bitwarden !== null,
    botCredsPresent: false,
    bitwardenLoginOk: false,
    collectionReachable: false,
  };
  const { infisical, bitwarden } = config;
  if (!infisical) return report;

  try {
    await ops.listNames(infisical, infisical.secretPath);
    report.infisicalListOk = true;
  } catch {
    return report;
  }

  try {
    await ops.create(infisical, PROBE_KEY, "probe", infisical.secretPath);
    await ops.remove(infisical, PROBE_KEY, infisical.secretPath);
    report.infisicalWriteOk = true;
  } catch {
    // sonde peut-être restée : on tente un nettoyage silencieux
    try {
      await ops.remove(infisical, PROBE_KEY, infisical.secretPath);
    } catch {
      /* rien à nettoyer */
    }
  }

  if (!bitwarden) return report;

  try {
    const names = await ops.listNames(infisical, bitwarden.credsPath);
    report.botCredsPresent = BOT_KEYS.every((k) => names.includes(k));
  } catch {
    return report;
  }
  if (!report.botCredsPresent) return report;

  try {
    const creds = await ops.loadBotCreds(infisical, bitwarden);
    await withBitwardenSession(
      bitwarden,
      creds,
      async (session) => {
        report.bitwardenLoginOk = true;
        const collections = await session.listOrgCollections();
        report.collectionReachable = collections.some((c) => c.id === bitwarden.collectionId);
      },
      bwRunner
    );
  } catch {
    // les booléens déjà renseignés disent jusqu'où on est allé
  }
  return report;
}
