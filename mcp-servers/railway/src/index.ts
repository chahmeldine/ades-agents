/**
 * index.ts — MCP railway
 * Gère les services Railway : info projet et redéploiement.
 */

import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";

import { runGetProjectInfo, getProjectInfoSchema } from "./tools/getProjectInfo.js";
import { runDeployService, deployServiceSchema } from "./tools/deployService.js";

const server = new McpServer({ name: "railway-mcp", version: "1.0.0" });

server.tool(
  "getProjectInfo",
  "Retourne les informations du projet Railway et la liste des services.",
  getProjectInfoSchema,
  async () => {
    try {
      const project = await runGetProjectInfo();
      const services = project.services.edges.map((e) => `  - ${e.node.name} (${e.node.id})`);
      return {
        content: [
          {
            type: "text",
            text:
              `Projet : ${project.name} (${project.id})\n` +
              `Description : ${project.description || "—"}\n` +
              `Services :\n${services.join("\n") || "  (aucun)"}`,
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
  "deployService",
  "Redéploie un service Railway sur l'environnement choisi.",
  deployServiceSchema,
  async (args) => {
    try {
      const { deploymentId } = await runDeployService(args);
      return {
        content: [{ type: "text", text: `Déploiement déclenché. ID : ${deploymentId}` }],
      };
    } catch (err) {
      return {
        isError: true,
        content: [{ type: "text", text: `Échec deployService : ${(err as Error).message}` }],
      };
    }
  }
);

async function main() {
  const transport = new StdioServerTransport();
  await server.connect(transport);
  console.error("railway-mcp démarré (stdio)");
}

main().catch((err) => {
  console.error("Erreur fatale railway-mcp :", err);
  process.exit(1);
});
