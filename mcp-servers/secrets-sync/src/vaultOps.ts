/**
 * vaultOps.ts — MCP secrets-sync
 * Façade injectable sur les opérations Infisical / identifiants du bot Bitwarden.
 * Les tools reçoivent un `VaultOps` : en production `defaultVaultOps` (SDK réel),
 * en test un faux en mémoire — sans mocker de modules ESM.
 */

import type { BitwardenConfig, InfisicalConfig } from "./secrets.js";
import {
  createInfisicalSecret,
  deleteInfisicalSecret,
  getInfisicalSecretValue,
  listInfisicalSecretNames,
  updateInfisicalSecret,
} from "./infisicalClient.js";
import { loadBitwardenCreds } from "./bitwardenClient.js";
import type { BitwardenCreds } from "./bitwardenClient.js";

export interface VaultOps {
  listNames(cfg: InfisicalConfig, path: string): Promise<string[]>;
  getValue(cfg: InfisicalConfig, name: string, path: string): Promise<string>;
  create(cfg: InfisicalConfig, name: string, value: string, path: string): Promise<void>;
  update(cfg: InfisicalConfig, name: string, value: string, path: string): Promise<void>;
  remove(cfg: InfisicalConfig, name: string, path: string): Promise<void>;
  loadBotCreds(cfg: InfisicalConfig, bw: BitwardenConfig): Promise<BitwardenCreds>;
}

export const defaultVaultOps: VaultOps = {
  listNames: listInfisicalSecretNames,
  getValue: getInfisicalSecretValue,
  create: createInfisicalSecret,
  update: updateInfisicalSecret,
  remove: deleteInfisicalSecret,
  loadBotCreds: loadBitwardenCreds,
};
