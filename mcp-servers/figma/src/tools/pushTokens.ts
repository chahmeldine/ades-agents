/**
 * pushTokens.ts
 * Lit app-manifest/design-tokens.json et crée / met à jour les Variables Figma
 * correspondantes dans le fichier cible.
 *
 * API utilisée : POST /v1/files/:file_key/variables (Figma Variables API beta)
 */

import { readFileSync } from "node:fs";
import { z } from "zod";
import { figmaRequest } from "../client.js";
import { loadFigmaCredentials } from "../secrets.js";

export const pushTokensSchema = z.object({
  /** Chemin vers design-tokens.json. Défaut : app-manifest/design-tokens.json */
  tokensPath: z.string().optional().default("app-manifest/design-tokens.json"),
  /** Si true, crée les collections manquantes. */
  createCollections: z.boolean().optional().default(true),
});

export type PushTokensArgs = z.infer<typeof pushTokensSchema>;

interface TokenValue {
  $value: unknown;
  $type: string;
}

export async function runPushTokens(args: PushTokensArgs): Promise<{
  pushed: number;
  collections: string[];
}> {
  const { fileKey } = loadFigmaCredentials();
  const raw = readFileSync(args.tokensPath, "utf8");
  const tokens: Record<string, unknown> = JSON.parse(raw);

  const variables: Array<{ name: string; resolvedType: string; value: unknown }> = [];
  const collections = new Set<string>();

  function walk(obj: Record<string, unknown>, prefix: string) {
    for (const [key, val] of Object.entries(obj)) {
      const path = prefix ? `${prefix}/${key}` : key;
      if (
        val &&
        typeof val === "object" &&
        "$value" in (val as object)
      ) {
        const t = val as TokenValue;
        const collection = path.split("/")[0] ?? "tokens";
        collections.add(collection);
        variables.push({ name: path, resolvedType: mapType(t.$type), value: t.$value });
      } else if (val && typeof val === "object") {
        walk(val as Record<string, unknown>, path);
      }
    }
  }

  walk(tokens, "");

  if (variables.length === 0) {
    return { pushed: 0, collections: [] };
  }

  await figmaRequest(`/files/${fileKey}/variables`, {
    method: "POST",
    body: JSON.stringify({
      variableCollections: args.createCollections
        ? Array.from(collections).map((name) => ({ action: "CREATE", name }))
        : [],
      variables: variables.map((v) => ({
        action: "CREATE",
        name: v.name,
        resolvedType: v.resolvedType,
        variableCollectionId: v.name.split("/")[0],
      })),
      variableModeValues: variables.map((v) => ({
        variableId: v.name,
        modeId: "default",
        value: v.value,
      })),
    }),
  });

  return { pushed: variables.length, collections: Array.from(collections) };
}

function mapType(dtcgType: string): string {
  const map: Record<string, string> = {
    color: "COLOR",
    number: "FLOAT",
    string: "STRING",
    boolean: "BOOLEAN",
    dimension: "FLOAT",
    fontFamily: "STRING",
    fontWeight: "FLOAT",
    duration: "FLOAT",
  };
  return map[dtcgType] ?? "STRING";
}
