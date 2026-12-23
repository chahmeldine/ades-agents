import { z } from "zod";
import { execFileSync } from "node:child_process";
import { getSecrets } from "../client.js";

export const pushToProviderSchema = z.object({
  /** Provider cible : "vercel" | "railway" | "supabase" | "github" | "neon" */
  provider: z.enum(["vercel", "railway", "supabase", "github", "neon"]),
  /** Préfixe des variables à pousser (ex: "VERCEL_", "SUPABASE_"). Vide = toutes. */
  prefix: z.string().optional().default(""),
  /** Identifiant du projet/repo cible (ex: team/project-name). */
  target: z.string(),
  /** Si true, simule sans modifier (dry run). */
  dryRun: z.boolean().optional().default(false),
});

export type PushToProviderArgs = z.infer<typeof pushToProviderSchema>;

export async function runPushToProvider(args: PushToProviderArgs): Promise<{
  pushed: string[];
  skipped: string[];
  dryRun: boolean;
}> {
  const secrets = await getSecrets();
  const toSync = Object.entries(secrets).filter(
    ([key]) => !args.prefix || key.startsWith(args.prefix)
  );

  const pushed: string[] = [];
  const skipped: string[] = [];

  for (const [key, value] of toSync) {
    if (args.dryRun) {
      pushed.push(key);
      continue;
    }

    try {
      switch (args.provider) {
        case "vercel":
          execFileSync("vercel", ["env", "add", key, "production"], {
            input: value,
            encoding: "utf8",
          });
          break;
        case "railway":
          execFileSync("railway", ["variables", "set", `${key}=${value}`, "--service", args.target], {
            encoding: "utf8",
          });
          break;
        // "neon" et "supabase" n'ont pas de notion d'"env var applicative" à pousser :
        // leurs secrets (connection string, service key...) sont générés côté
        // Terraform/console puis écrits dans Infisical, et c'est ce même tool avec
        // provider="vercel"/"railway" qui les propage ensuite vers l'app. Rien à
        // faire ici tant qu'aucune action native n'est nécessaire.
        default:
          skipped.push(key);
          continue;
      }
      pushed.push(key);
    } catch {
      skipped.push(key);
    }
  }

  return { pushed, skipped, dryRun: args.dryRun };
}
