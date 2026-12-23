/**
 * index.ts — MCP github
 * Déclenche des workflows GitHub Actions et gère les secrets de repo.
 */

import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";

import { runTriggerWorkflow, triggerWorkflowSchema } from "./tools/triggerWorkflow.js";
import { runSetSecret, setSecretSchema } from "./tools/setSecret.js";

const server = new McpServer({ name: "github-mcp", version: "1.0.0" });

server.tool(
  "triggerWorkflow",
  "Déclenche un workflow GitHub Actions (workflow_dispatch) sur la branche choisie.",
  triggerWorkflowSchema,
  async (args) => {
    try {
      const { status } = await runTriggerWorkflow(args);
      return {
        content: [
          {
            type: "text",
            text: `Workflow '${args.workflowId}' déclenché sur '${args.ref}'. HTTP ${status}.`,
          },
        ],
      };
    } catch (err) {
      return {
        isError: true,
        content: [{ type: "text", text: `Échec triggerWorkflow : ${(err as Error).message}` }],
      };
    }
  }
);

server.tool(
  "setSecret",
  "Chiffre et pousse un secret dans les GitHub Actions Secrets du repo.",
  setSecretSchema,
  async (args) => {
    try {
      await runSetSecret(args);
      return {
        content: [{ type: "text", text: `Secret '${args.secretName}' mis à jour.` }],
      };
    } catch (err) {
      return {
        isError: true,
        content: [{ type: "text", text: `Échec setSecret : ${(err as Error).message}` }],
      };
    }
  }
);

async function main() {
  const transport = new StdioServerTransport();
  await server.connect(transport);
  console.error("github-mcp démarré (stdio)");
}

main().catch((err) => {
  console.error("Erreur fatale github-mcp :", err);
  process.exit(1);
});
