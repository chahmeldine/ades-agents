import { z } from "zod";
import { getSecrets } from "../client.js";

export const decryptSecretsSchema = z.object({
  /**
   * Si true (défaut), liste uniquement les clés — jamais les valeurs.
   * Ne passer `false` que si un tool/flux en aval a explicitement besoin des
   * valeurs en mémoire (ex: pushToProvider les utilise en interne sans jamais
   * les faire remonter dans le contexte de l'IA) : cf. CLAUDE.md « secrets =
   * références », les valeurs ne doivent normalement jamais transiter ici.
   */
  listKeysOnly: z.boolean().optional().default(true),
});

export type DecryptSecretsArgs = z.infer<typeof decryptSecretsSchema>;

export async function runDecryptSecrets(args: DecryptSecretsArgs): Promise<{
  keys: string[];
  count: number;
  secrets?: Record<string, string>;
}> {
  const secrets = await getSecrets();
  const keys = Object.keys(secrets);

  if (args.listKeysOnly) {
    return { keys, count: keys.length };
  }

  return { keys, count: keys.length, secrets };
}
