/**
 * index.ts
 * Point d'entrée du serveur MCP "drive".
 * Enregistre les tools et démarre l'écoute sur stdio (standard MCP).
 *
 * Compatible Claude Code, Codex, Antigravity, Claude Desktop, Cursor, VS Code.
 */

import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";

import { uploadAPK, uploadAPKSchema } from "./tools/uploadAPK.js";
import { getLatestLink, getLatestLinkSchema } from "./tools/getLatestLink.js";

const server = new McpServer({
  name: "drive-mcp",
  version: "1.0.0",
});

// ── Tool 1 : uploadAPK ───────────────────────────────────────────────
server.tool(
  "uploadAPK",
  "Upload un fichier .apk Android dans le dossier Drive dédié et renvoie le lien de partage.",
  uploadAPKSchema,
  async (args) => {
    try {
      const result = await uploadAPK(args);
      return {
        content: [
          {
            type: "text",
            text:
              `APK uploadée : ${result.name}\n` +
              `Lien : ${result.link}\n` +
              `(fileId: ${result.fileId})`,
          },
        ],
      };
    } catch (err) {
      return {
        isError: true,
        content: [
          { type: "text", text: `Échec upload APK : ${(err as Error).message}` },
        ],
      };
    }
  }
);

// ── Tool 2 : getLatestLink ───────────────────────────────────────────
server.tool(
  "getLatestLink",
  "Renvoie le lien de la dernière APK uploadée dans le dossier Drive.",
  getLatestLinkSchema,
  async () => {
    try {
      const latest = await getLatestLink();
      if (!latest) {
        return {
          content: [{ type: "text", text: "Aucune APK trouvée dans le dossier." }],
        };
      }
      return {
        content: [
          {
            type: "text",
            text:
              `Dernière APK : ${latest.name}` +
              (latest.version ? ` (v${latest.version})` : "") +
              `\nLien : ${latest.link}`,
          },
        ],
      };
    } catch (err) {
      return {
        isError: true,
        content: [
          { type: "text", text: `Échec getLatestLink : ${(err as Error).message}` },
        ],
      };
    }
  }
);

// ── Démarrage ────────────────────────────────────────────────────────
async function main() {
  const transport = new StdioServerTransport();
  await server.connect(transport);
  // Log sur stderr (stdout est réservé au protocole MCP)
  console.error("drive-mcp démarré (stdio)");
}

main().catch((err) => {
  console.error("Erreur fatale drive-mcp :", err);
  process.exit(1);
});
