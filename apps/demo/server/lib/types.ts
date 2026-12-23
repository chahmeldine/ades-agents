// Interfaces remplaçables (PROMPT_DEMO_19H §2). Claude Agent SDK = premier adaptateur seulement.
export type Level = "one" | "two" | "three" | "four";

export interface ToolDef {
  name: string;
  description: string;
  schema: Record<string, unknown>; // zod raw shape
  run(args: any): Promise<string>;
}
export interface HarnessConfig {
  level: Level;
  agentName: string;
  systemPrompt: string;
  cwd?: string;
  files?: boolean; // outils de fichiers (Read/Write/Edit/Glob/Grep), confinés à cwd
  tools?: ToolDef[];
}
export type Ask = (prompt: string, images?: string[]) => Promise<{ text: string; tokens: number; costUsd?: number; input?: number; output?: number; model?: string }>;
export type HarnessEvent = { type: "text" | "tool"; text: string };
/** Ce qu'un agent a consommé : jetons lus (input) et écrits (output), modèle utilisé, outils appelés. */
export interface HarnessResult { summary: string; costUsd: number; tokens: number; input?: number; output?: number; model?: string; tools?: Record<string, number> }
export interface Harness {
  readonly simulated: boolean;
  run(cfg: HarnessConfig, input: string, onEvent?: (e: HarnessEvent) => void): Promise<HarnessResult>;
}

export type Scope = { kind: "global" } | { kind: "account"; provider: string; label: string } | { kind: "project"; projectId: string };
export const scopePath = (s: Scope) =>
  s.kind === "global" ? "/global" : s.kind === "account" ? `/accounts/${s.provider}/${s.label}` : `/projects/${s.projectId}`;
export interface VaultProvider {
  listKeys(scope: Scope): Promise<string[]>; // NOMS uniquement
  put(scope: Scope, key: string, value: string): Promise<void>; // côté serveur, jamais par un agent
  runWith(scopes: Scope[], keys: string[], program: string, args: string[], cwd: string): Promise<{ output: string; code: number }>;
}
