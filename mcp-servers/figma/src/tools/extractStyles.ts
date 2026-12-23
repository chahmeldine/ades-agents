/**
 * extractStyles.ts
 * Lit un fichier Figma via l'API REST et extrait les styles (couleurs, typo,
 * effets, grilles) pour les convertir en design-tokens.json compatible W3C DTCG.
 */

import { z } from "zod";
import { figmaRequest } from "../client.js";
import { loadFigmaCredentials } from "../secrets.js";
import { writeFileSync } from "node:fs";

export const extractStylesSchema = z.object({
  /** Si fourni, écrase le fileKey configuré dans l'env. */
  fileKey: z.string().optional(),
  /** Si true, écrit le résultat dans app-manifest/design-tokens.json */
  writeTokens: z.boolean().optional().default(false),
  /** Chemin de sortie si writeTokens est true. */
  outputPath: z.string().optional().default("app-manifest/design-tokens.json"),
});

export type ExtractStylesArgs = z.infer<typeof extractStylesSchema>;

// ── Types Figma API ────────────────────────────────────────────────────────

interface FigmaColor { r: number; g: number; b: number; a: number }
interface FigmaTypeStyle {
  fontFamily: string;
  fontSize: number;
  fontWeight: number;
  lineHeightPx: number;
  letterSpacing: number;
}
interface FigmaEffect {
  type: string;
  radius: number;
  color: FigmaColor;
  offset: { x: number; y: number };
  visible: boolean;
}
interface FigmaStyle {
  name: string;
  styleType: "FILL" | "TEXT" | "EFFECT" | "GRID";
  description: string;
}
interface FigmaNode {
  id: string;
  name: string;
  type: string;
  fills?: Array<{ type: string; color?: FigmaColor }>;
  style?: FigmaTypeStyle;
  effects?: FigmaEffect[];
  cornerRadius?: number;
  children?: FigmaNode[];
  styles?: Record<string, string>;
}
interface FigmaFile {
  name: string;
  styles: Record<string, FigmaStyle>;
  document: FigmaNode;
}

// ── Helpers ────────────────────────────────────────────────────────────────

function toHex(c: FigmaColor): string {
  const r = Math.round(c.r * 255).toString(16).padStart(2, "0");
  const g = Math.round(c.g * 255).toString(16).padStart(2, "0");
  const b = Math.round(c.b * 255).toString(16).padStart(2, "0");
  const a = c.a < 1 ? Math.round(c.a * 255).toString(16).padStart(2, "0") : "";
  return `#${r}${g}${b}${a}`;
}

function toCamel(name: string): string {
  return name
    .replace(/[^a-zA-Z0-9]+(.)/g, (_, c) => c.toUpperCase())
    .replace(/^./, (c) => c.toLowerCase());
}

/** Parcourt récursivement les nœuds pour trouver ceux qui ont un style Figma lié. */
function collectStyledNodes(
  node: FigmaNode,
  styleMap: Record<string, FigmaStyle>,
  result: { fills: FigmaNode[]; texts: FigmaNode[]; effects: FigmaNode[] }
) {
  if (node.styles) {
    if (node.styles["fill"] && styleMap[node.styles["fill"]]) result.fills.push(node);
    if (node.styles["text"] && styleMap[node.styles["text"]]) result.texts.push(node);
    if (node.styles["effect"] && styleMap[node.styles["effect"]]) result.effects.push(node);
  }
  if (node.children) {
    for (const child of node.children) {
      collectStyledNodes(child, styleMap, result);
    }
  }
}

// ── Main ───────────────────────────────────────────────────────────────────

export async function runExtractStyles(args: ExtractStylesArgs): Promise<{
  tokens: Record<string, unknown>;
  summary: { colors: number; textStyles: number; effects: number };
}> {
  const { fileKey: envKey } = loadFigmaCredentials();
  const fileKey = args.fileKey ?? envKey;

  const file = await figmaRequest<FigmaFile>(`/files/${fileKey}?depth=3`);
  const styleMap = file.styles;

  // Récupérer les nœuds porteurs de styles
  const styled = { fills: [] as FigmaNode[], texts: [] as FigmaNode[], effects: [] as FigmaNode[] };
  collectStyledNodes(file.document, styleMap, styled);

  // ── Primitifs couleur ────────────────────────────────────────────────
  const primitiveColors: Record<string, unknown> = {};
  for (const node of styled.fills) {
    const styleId = node.styles?.["fill"] ?? "";
    const styleName = styleMap[styleId]?.name ?? node.name;
    const fill = node.fills?.find((f) => f.type === "SOLID" && f.color);
    if (fill?.color) {
      primitiveColors[toCamel(styleName)] = {
        $value: toHex(fill.color),
        $type: "color",
        $description: styleMap[styleId]?.description ?? "",
      };
    }
  }

  // ── Typographie ──────────────────────────────────────────────────────
  const typography: Record<string, unknown> = {};
  for (const node of styled.texts) {
    const styleId = node.styles?.["text"] ?? "";
    const styleName = styleMap[styleId]?.name ?? node.name;
    if (node.style) {
      typography[toCamel(styleName)] = {
        fontFamily: { $value: node.style.fontFamily, $type: "fontFamily" },
        fontSize: { $value: node.style.fontSize, $type: "dimension" },
        fontWeight: { $value: node.style.fontWeight, $type: "number" },
        lineHeight: { $value: Math.round(node.style.lineHeightPx), $type: "dimension" },
        letterSpacing: { $value: node.style.letterSpacing, $type: "dimension" },
      };
    }
  }

  // ── Effets (ombres) ──────────────────────────────────────────────────
  const shadows: Record<string, unknown> = {};
  for (const node of styled.effects) {
    const styleId = node.styles?.["effect"] ?? "";
    const styleName = styleMap[styleId]?.name ?? node.name;
    const shadow = node.effects?.find((e) => e.type === "DROP_SHADOW" && e.visible);
    if (shadow) {
      shadows[toCamel(styleName)] = {
        $value: `${shadow.offset.x}px ${shadow.offset.y}px ${shadow.radius}px ${toHex(shadow.color)}`,
        $type: "shadow",
      };
    }
  }

  // ── Structure tokens W3C DTCG ────────────────────────────────────────
  const tokens = {
    primitive: { color: primitiveColors },
    semantic: {
      color: {
        primary: { $value: "{primitive.color.primary}", $type: "color" },
        surface: { $value: "{primitive.color.surface}", $type: "color" },
        textPrimary: { $value: "{primitive.color.textPrimary}", $type: "color" },
      },
      typography,
      shadow: shadows,
    },
    component: {
      button: {
        radius: { $value: 9999, $type: "dimension" },
        background: { $value: "{semantic.color.primary}", $type: "color" },
      },
      card: {
        radius: { $value: 24, $type: "dimension" },
        shadow: { $value: "{semantic.shadow.md}", $type: "shadow" },
      },
    },
  };

  if (args.writeTokens) {
    writeFileSync(args.outputPath, JSON.stringify(tokens, null, 2), "utf8");
  }

  return {
    tokens,
    summary: {
      colors: Object.keys(primitiveColors).length,
      textStyles: Object.keys(typography).length,
      effects: Object.keys(shadows).length,
    },
  };
}
