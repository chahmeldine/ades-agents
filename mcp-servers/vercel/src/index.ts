/**
 * index.ts — MCP vercel
 * Consulte les déploiements et gère les variables d'environnement Vercel.
 */

import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";

import { runGetDeployments, getDeploymentsSchema } from "./tools/getDeployments.js";
import { runSetEnvVar, setEnvVarSchema } from "./tools/setEnvVar.js";

const server = new McpServer({ name: "vercel-mcp", version: "1.0.0" });

server.tool(
  "getDeployments",
  "Liste les derniers déploiements Vercel du projet configuré.",
  getDeploymentsSchema,
  async (args) => {
    try {
      const deployments = await runGetDeployments(args);
      const lines = deployments.map(
        (d) => `${d.state.padEnd(10)} ${d.url}  (${new Date(d.created).toISOString()})`
      );
      return {
        content: [{ type: "text", text: lines.join("\n") || "Aucun déploiement trouvé." }],
      };
    } catch (err) {
      return {
        isError: true,
        content: [{ type: "text", text: `Échec getDeployments : ${(err as Error).message}` }],
      };
    }
  }
);

server.tool(
  "setEnvVar",
  "Crée ou met à jour une variable d'environnement Vercel (chiffrée par défaut).",
  setEnvVarSchema,
  async (args) => {
    try {
      const result = await runSetEnvVar(args);
      return {
        content: [
          {
            type: "text",
            text: `Variable '${args.key}' créée/mise à jour. ID: ${result.id}`,
          },
        ],
      };
    } catch (err) {
      return {
        isError: true,
        content: [{ type: "text", text: `Échec setEnvVar : ${(err as Error).message}` }],
      };
    }
  }
);

async function main() {
  const transport = new StdioServerTransport();
  await server.connect(transport);
  console.error("vercel-mcp démarré (stdio)");
}

main().catch((err) => {
  console.error("Erreur fatale vercel-mcp :", err);
  process.exit(1);
});
