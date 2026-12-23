import { z } from "zod";
import { getOctokit, getRepo } from "../client.js";
import sodium from "libsodium-wrappers";

export const setSecretSchema = z.object({
  /** Nom de la variable secrète GitHub Actions. */
  secretName: z.string(),
  /** Valeur à chiffrer (en clair côté serveur MCP, jamais dans le contexte IA). */
  secretValue: z.string(),
});

export type SetSecretArgs = z.infer<typeof setSecretSchema>;

export async function runSetSecret(args: SetSecretArgs): Promise<{ updated: boolean }> {
  const octokit = getOctokit();
  const { owner, repo } = getRepo();

  // Récupérer la clé publique du repo pour chiffrer le secret
  const { data: pubKey } = await octokit.actions.getRepoPublicKey({ owner, repo });

  await sodium.ready;
  const keyBytes = sodium.from_base64(pubKey.key, sodium.base64_variants.ORIGINAL);
  const secretBytes = sodium.from_string(args.secretValue);
  const encrypted = sodium.crypto_box_seal(secretBytes, keyBytes);
  const encryptedBase64 = sodium.to_base64(encrypted, sodium.base64_variants.ORIGINAL);

  await octokit.actions.createOrUpdateRepoSecret({
    owner,
    repo,
    secret_name: args.secretName,
    encrypted_value: encryptedBase64,
    key_id: pubKey.key_id,
  });

  return { updated: true };
}
