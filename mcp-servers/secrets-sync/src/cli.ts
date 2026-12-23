/**
 * cli.ts — point d'entrée CLI pour secrets-sync, à côté du serveur MCP.
 * Permet d'appeler la même logique que le tool `pushToProvider` depuis un
 * script bash (scripts/deploy.sh) sans passer par le protocole MCP — même
 * source de vérité (tools/pushToProvider.ts), juste un autre point d'entrée.
 *
 * Usage :
 *   node build/cli.js push-to-provider --provider railway --target mon-service [--prefix X] [--dry-run]
 *
 * Utile surtout pour Railway (pas géré par Terraform) : Vercel/Render ont
 * leurs env vars poussées directement par `terraform apply` (resources
 * vercel_project_environment_variable / render_web_service.env_vars).
 */

import { runPushToProvider, type PushToProviderArgs } from "./tools/pushToProvider.js";

type ParsedArgs = Record<string, string | boolean>;

function parseArgs(argv: string[]): ParsedArgs {
  const args: ParsedArgs = {};
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (!arg.startsWith("--")) continue;
    const key = arg.slice(2);
    const next = argv[i + 1];
    if (next !== undefined && !next.startsWith("--")) {
      args[key] = next;
      i++;
    } else {
      args[key] = true;
    }
  }
  return args;
}

const VALID_PROVIDERS = ["vercel", "railway", "supabase", "github", "neon"] as const;

async function runPushToProviderCommand(args: ParsedArgs): Promise<void> {
  const provider = args.provider as string | undefined;
  if (!provider || !(VALID_PROVIDERS as readonly string[]).includes(provider)) {
    console.error(`❌  --provider requis, un de : ${VALID_PROVIDERS.join(", ")}`);
    process.exit(1);
  }

  // --path est un raccourci pour ne pas devoir faire un `export
  // INFISICAL_SECRET_PATH=...` séparé avant chaque appel depuis un script.
  if (args.path) {
    process.env.INFISICAL_SECRET_PATH = args.path as string;
  }

  const pushArgs: PushToProviderArgs = {
    provider: provider as PushToProviderArgs["provider"],
    target: (args.target as string) ?? "",
    prefix: (args.prefix as string) ?? "",
    dryRun: Boolean(args["dry-run"]),
  };

  const result = await runPushToProvider(pushArgs);

  if (result.dryRun) console.log("DRY RUN — aucune modification effectuée.");
  console.log(`✅ Poussés (${result.pushed.length}) : ${result.pushed.join(", ") || "—"}`);
  console.log(`⏭ Ignorés (${result.skipped.length}) : ${result.skipped.join(", ") || "—"}`);
}

async function main() {
  const [command, ...rest] = process.argv.slice(2);
  const args = parseArgs(rest);

  switch (command) {
    case "push-to-provider":
      await runPushToProviderCommand(args);
      break;
    default:
      console.error(`❌  Commande inconnue : "${command ?? ""}". Commandes disponibles : push-to-provider`);
      process.exit(1);
  }
}

main().catch((err) => {
  console.error("Erreur fatale :", (err as Error).message ?? err);
  process.exit(1);
});
