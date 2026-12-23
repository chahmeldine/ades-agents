/**
 * index.ts — MCP supabase
 * Gère les projets Supabase : infos, migrations.
 */

import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";

import { runGetProjectInfo, getProjectInfoSchema } from "./tools/getProjectInfo.js";
import { runRunMigration, runMigrationSchema } from "./tools/runMigration.js";

const server = new McpServer({ name: "supabase-mcp", version: "1.0.0" });

server.tool(
  "getProjectInfo",
  "Retourne les informations du projet Supabase configuré (nom, région, statut).",
  getProjectInfoSchema,
  async () => {
    try {
      const info = await runGetProjectInfo();
      return {
        content: [
          {
            type: "text",
            text:
              `Projet : ${info.name} (${info.id})\n` +
              `Région : ${info.region} | Statut : ${info.status}\n` +
              `Créé le : ${info.created_at}`,
          },
        ],
      };
    } catch (err) {
      return {
        isError: true,
        content: [{ type: "text", text: `Échec getProjectInfo : ${(err as Error).message}` }],
      };
    }
  }
);

server.tool(
  "runMigration",
  "Applique un fichier SQL de migration sur la base de données Supabase.",
  runMigrationSchema,
  async (args) => {
    try {
      await runRunMigration(args);
      return {
        content: [{ type: "text", text: `Migration '${args.name}' appliquée avec succès.` }],
      };
    } catch (err) {
      return {
        isError: true,
        content: [{ type: "text", text: `Échec runMigration : ${(err as Error).message}` }],
      };
    }
  }
);

async function main() {
  const transport = new StdioServerTransport();
  await server.connect(transport);
  console.error("supabase-mcp démarré (stdio)");
}

main().catch((err) => {
  console.error("Erreur fatale supabase-mcp :", err);
  process.exit(1);
});
