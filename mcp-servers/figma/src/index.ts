import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";

import { runPushTokens, pushTokensSchema } from "./tools/pushTokens.js";
import { runGetFileInfo } from "./tools/getFileInfo.js";
import { runExtractStyles, extractStylesSchema } from "./tools/extractStyles.js";

const server = new McpServer({ name: "figma-mcp", version: "1.0.0" });

server.tool(
  "pushTokens",
  "Lit app-manifest/design-tokens.json et crée/met à jour les Variables Figma correspondantes.",
  pushTokensSchema.shape,
  async (args) => {
    try {
      const result = await runPushTokens(args as any);
      return {
        content: [{
          type: "text",
          text: `${result.pushed} token(s) poussé(s).\nCollections : ${result.collections.join(", ") || "—"}`,
        }],
      };
    } catch (err) {
      return { isError: true, content: [{ type: "text", text: `Échec pushTokens : ${(err as Error).message}` }] };
    }
  }
);

server.tool(
  "getFileInfo",
  "Retourne le nom, la date de modification et la version du fichier Figma configuré.",
  {},
  async () => {
    try {
      const info = await runGetFileInfo();
      return {
        content: [{ type: "text", text: `Fichier : ${info.name}\nVersion : ${info.version}\nModifié : ${info.lastModified}` }],
      };
    } catch (err) {
      return { isError: true, content: [{ type: "text", text: `Échec getFileInfo : ${(err as Error).message}` }] };
    }
  }
);

server.tool(
  "extractStyles",
  "Lit un fichier Figma et extrait couleurs, typographies et effets pour générer design-tokens.json.",
  extractStylesSchema.shape,
  async (args) => {
    try {
      const { tokens, summary } = await runExtractStyles(args as any);
      return {
        content: [
          { type: "text", text: `Extraction Figma : ${summary.colors} couleurs · ${summary.textStyles} styles typo · ${summary.effects} ombres` },
          { type: "text", text: JSON.stringify(tokens, null, 2) },
        ],
      };
    } catch (err) {
      return { isError: true, content: [{ type: "text", text: `Échec extractStyles : ${(err as Error).message}` }] };
    }
  }
);

async function main() {
  const transport = new StdioServerTransport();
  await server.connect(transport);
  console.error("figma-mcp démarré (stdio)");
}

main().catch((err) => {
  console.error("Erreur fatale figma-mcp :", err);
  process.exit(1);
});
