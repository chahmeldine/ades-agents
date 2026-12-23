import { z } from "zod";
import { readFileSync } from "node:fs";
import { supabaseRequest } from "../client.js";
import { loadSupabaseCredentials } from "../secrets.js";

export const runMigrationSchema = z.object({
  /** Chemin vers le fichier SQL de migration. */
  sqlFilePath: z.string(),
  /** Nom de la migration (pour l'historique). */
  name: z.string(),
});

export type RunMigrationArgs = z.infer<typeof runMigrationSchema>;

export async function runRunMigration(args: RunMigrationArgs): Promise<{ applied: boolean }> {
  const { projectRef } = loadSupabaseCredentials();
  const sql = readFileSync(args.sqlFilePath, "utf8");

  await supabaseRequest(`/projects/${projectRef}/database/migrations`, {
    method: "POST",
    body: JSON.stringify({ name: args.name, statements: [sql] }),
  });

  return { applied: true };
}
