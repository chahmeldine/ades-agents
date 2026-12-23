/**
 * index.ts — MCP secrets-sync
 * Lit les secrets (backend SOPS+age ou Infisical, selon SECRETS_BACKEND) et les
 * pousse vers les providers. Les valeurs ne transitent jamais par le contexte
 * de l'IA (cf. decryptSecretsSchema.listKeysOnly, true par défaut).
 */

import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";

import { runDecryptSecrets, decryptSecretsSchema } from "./tools/decryptSecrets.js";
import { runPushToProvider, pushToProviderSchema } from "./tools/pushToProvider.js";
import { runCreateCredential, createCredentialSchema } from "./tools/createCredential.js";
import { runCheckVaultAccess, checkVaultAccessSchema } from "./tools/checkVaultAccess.js";

const server = new McpServer({
  name: "secrets-sync-mcp",
  version: "1.0.0",
});

// ── Tool 1 : decryptSecrets ──────────────────────────────────────────
server.tool(
  "decryptSecrets",
  "Lit les secrets depuis le coffre-fort configuré (SOPS+age ou Infisical, cf. SECRETS_BACKEND). Par défaut liste les clés uniquement (jamais les valeurs).",
  decryptSecretsSchema.shape,
  async (args) => {
    try {
      const result = await runDecryptSecrets(args);
      const lines = [
        `${result.count} secret(s) trouvé(s).`,
        `Clés : ${result.keys.join(", ")}`,
      ];
      if (result.secrets && !args.listKeysOnly) {
        lines.push("(valeurs disponibles en interne — non affichées ici)");
      }
      return { content: [{ type: "text", text: lines.join("\n") }] };
    } catch (err) {
      return {
        isError: true,
        content: [{ type: "text", text: `Échec : ${(err as Error).message}` }],
      };
    }
  }
);

// ── Tool 2 : pushToProvider ──────────────────────────────────────────
server.tool(
  "pushToProvider",
  "Pousse les secrets du coffre-fort vers un provider (vercel, railway ; supabase/github/neon non applicables aujourd'hui). Supporte le dry run.",
  pushToProviderSchema.shape,
  async (args) => {
    try {
      const result = await runPushToProvider(args);
      const lines = [
        result.dryRun ? "DRY RUN — aucune modification effectuée." : "",
        `✅ Poussés (${result.pushed.length}) : ${result.pushed.join(", ") || "—"}`,
        `⏭ Ignorés (${result.skipped.length}) : ${result.skipped.join(", ") || "—"}`,
      ].filter(Boolean);
      return { content: [{ type: "text", text: lines.join("\n") }] };
    } catch (err) {
      return {
        isError: true,
        content: [{ type: "text", text: `Échec : ${(err as Error).message}` }],
      };
    }
  }
);

// ── Tool 3 : createCredential ────────────────────────────────────────
server.tool(
  "createCredential",
  "Génère un identifiant + mot de passe pour un service, les écrit dans Infisical (<SERVICE>_USERNAME / <SERVICE>_PASSWORD) ET dans Bitwarden (autofill pour l'humain). Ne renvoie jamais le mot de passe : l'utiliser ensuite via `infisical run --path=/<projet> -- <commande>`.",
  createCredentialSchema.shape,
  async (args) => {
    try {
      const r = await runCreateCredential(createCredentialSchema.parse(args));
      const lines = [
        r.dryRun ? "DRY RUN — rien n'a été écrit." : "✅ Identifiants créés.",
        `Clés Infisical : ${r.keys.join(", ")}${r.overwrote ? " (remplacées)" : ""}`,
        `Entrée Bitwarden : ${r.bitwardenItemName}`,
      ];
      if (r.bitwardenItemId) {
        lines.push(`ID : ${r.bitwardenItemId} — collection « ${r.bitwardenCollection} »`);
      }
      if (r.overwrote && !r.dryRun) {
        lines.push("⚠ L'ancienne entrée Bitwarden (s'il y en avait une) reste à supprimer à la main.");
      }
      return { content: [{ type: "text", text: lines.join("\n") }] };
    } catch (err) {
      return {
        isError: true,
        content: [{ type: "text", text: `Échec : ${(err as Error).message}` }],
      };
    }
  }
);

// ── Tool 4 : checkVaultAccess ────────────────────────────────────────
server.tool(
  "checkVaultAccess",
  "Vérifie l'accès aux coffres (Infisical lecture/écriture, compte bot Bitwarden, collection). Renvoie uniquement des booléens, jamais de valeur.",
  checkVaultAccessSchema.shape,
  async () => {
    try {
      const report = await runCheckVaultAccess();
      const lines = Object.entries(report).map(([k, v]) => `${v ? "✅" : "❌"} ${k}`);
      return { content: [{ type: "text", text: lines.join("\n") }] };
    } catch (err) {
      return {
        isError: true,
        content: [{ type: "text", text: `Échec : ${(err as Error).message}` }],
      };
    }
  }
);

async function main() {
  const transport = new StdioServerTransport();
  await server.connect(transport);
  console.error("secrets-sync-mcp démarré (stdio)");
}

main().catch((err) => {
  console.error("Erreur fatale secrets-sync-mcp :", err);
  process.exit(1);
});
