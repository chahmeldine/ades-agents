import { createError } from "h3";
import { query, tool, createSdkMcpServer } from "@anthropic-ai/claude-agent-sdk";
import { join } from "node:path";
import { dataDir } from "./db";
import { serverSecret } from "./vault";
import { allowedPath } from "./paths";
import { LoopHarness } from "./codex";
import { askFor } from "./llm";
import { levelChoice } from "./db";
import { byWeight, LEVEL_WEIGHT } from "./llm";
import type { Harness, HarnessConfig, HarnessEvent, HarnessResult, Level } from "./types";

// La hiérarchie est le poids du modèle. Surchargeable par variable d'environnement.
const MODELS: Record<Level, string> = {
  one: process.env.ACROM_MODEL_ONE || "claude-opus-5-5",
  two: process.env.ACROM_MODEL_TWO || "claude-opus-5-5",
  three: process.env.ACROM_MODEL_THREE || "claude-sonnet-5-5",
  four: process.env.ACROM_MODEL_FOUR || "claude-sonnet-5-5",
};
// Les outils internes (delegate) durent plus d'une minute.
process.env.CLAUDE_CODE_STREAM_CLOSE_TIMEOUT ||= "900000";
const FILE_TOOLS = ["Read", "Write", "Edit", "Glob", "Grep"];

/** Environnement du processus agent : le strict nécessaire, avec la seule clé du modèle. */
async function agentEnv() {
  const env: Record<string, string> = { CLAUDE_CONFIG_DIR: join(dataDir, "claude-config"), CLAUDE_CODE_STREAM_CLOSE_TIMEOUT: "900000" };
  for (const k of ["PATH", "Path", "SystemRoot", "ComSpec", "TEMP", "TMP", "APPDATA", "LOCALAPPDATA", "USERPROFILE", "HOME"]) if (process.env[k]) env[k] = process.env[k]!;
  if (process.env.ACROM_LLM_KEY === "ANTHROPIC_API_KEY") return { ...env, ANTHROPIC_API_KEY: await serverSecret("ANTHROPIC_API_KEY") };
  if (process.env.ACROM_LLM_KEY) return { ...env, ANTHROPIC_BASE_URL: process.env.ACROM_LLM_BASE_URL || "https://openrouter.ai/api", ANTHROPIC_AUTH_TOKEN: await serverSecret(process.env.ACROM_LLM_KEY), ANTHROPIC_API_KEY: "" };
  return { ...env, ANTHROPIC_API_KEY: process.env.ANTHROPIC_API_KEY! };
}

export { allowedPath };

export class ClaudeAgentHarness implements Harness {
  readonly simulated = false;
  async run(cfg: HarnessConfig, input: string, onEvent?: (e: HarnessEvent) => void): Promise<HarnessResult> {
    const server = createSdkMcpServer({
      name: "acrom",
      tools: (cfg.tools ?? []).map((t) => tool(t.name, t.description, t.schema as any, async (a: any) => ({ content: [{ type: "text" as const, text: await t.run(a) }] }))),
    });
    // Aucun Bash : un agent n'a ni shell ni accès à l'environnement du serveur.
    const builtin = cfg.files ? FILE_TOOLS : [];
    const env = await agentEnv();
    const q = query({
      prompt: input,
      options: {
        env,
        model: MODELS[cfg.level],
        systemPrompt: cfg.systemPrompt,
        cwd: cfg.cwd,
        tools: builtin,
        mcpServers: cfg.tools?.length ? { acrom: server } : {},
        allowedTools: (cfg.tools ?? []).map((t) => `mcp__acrom__${t.name}`),
        settingSources: [],
        maxTurns: 30,
        // Le hook passe avant toute autorisation automatique, y compris les lectures.
        hooks: {
          PreToolUse: [{ hooks: [async (i: any) => {
            if (!FILE_TOOLS.includes(i.tool_name)) return {};
            const args = i.tool_input ?? {};
            const ok = cfg.cwd && allowedPath(cfg.cwd, args.file_path ?? args.path ?? ".") && !/\.\.|\.env|env_variables/i.test(`${args.pattern ?? ""} ${args.glob ?? ""}`);
            return ok ? {} : { hookSpecificOutput: { hookEventName: "PreToolUse" as const, permissionDecision: "deny" as const, permissionDecisionReason: "Fichier sensible ou hors du dossier de travail." } };
          }] }],
        },
        canUseTool: async (name: string, args: any) => {
          const target = args.file_path ?? args.path ?? ".";
          if (builtin.includes(name) && cfg.cwd && allowedPath(cfg.cwd, target) && !String(args.pattern ?? "").includes("..")) return { behavior: "allow" as const, updatedInput: args };
          return { behavior: "deny" as const, message: "Accès refusé : hors du dossier de travail ou fichier sensible." };
        },
      },
    });
    for await (const m of q as AsyncIterable<any>) {
      if (m.type === "assistant") for (const c of m.message.content) {
        if (c.type === "text" && c.text.trim()) onEvent?.({ type: "text", text: c.text });
        if (c.type === "tool_use") onEvent?.({ type: "tool", text: c.name.replace("mcp__acrom__", "") });
      }
      if (m.type === "result") {
        if (m.subtype !== "success" || m.is_error) throw createError({ statusCode: 502, message: `${cfg.agentName} : ${m.result ?? m.subtype}` });
        return { summary: m.result, costUsd: m.total_cost_usd ?? 0, tokens: (m.usage?.input_tokens ?? 0) + (m.usage?.output_tokens ?? 0), input: m.usage?.input_tokens ?? 0, output: m.usage?.output_tokens ?? 0, model: MODELS[cfg.level] };
      }
    }
    throw new Error(`Agent ${cfg.agentName} : aucune réponse`);
  }
}

/** Harnais simulé : répétition sans clé. Tout ce qu'il produit est marqué « simulé ». */
export class FakeHarness implements Harness {
  readonly simulated = true;
  async run(cfg: HarnessConfig, input: string, onEvent?: (e: HarnessEvent) => void): Promise<HarnessResult> {
    const done = (summary: string) => ({ summary, costUsd: 0, tokens: 0 });
    const call = async (name: string, args: any) => { onEvent?.({ type: "tool", text: name }); return cfg.tools!.find((t) => t.name === name)!.run(args); };
    if (cfg.level === "one") return done(input.includes("[QUESTIONS]")
      ? JSON.stringify({ questions: ["Quel est le but du produit ?", "Quel est le public visé ?", "Qui déploie aujourd'hui ?"] })
      : JSON.stringify({ brief: "# Brief (simulé)\n\n## Objectif\nRéseau social Orbite.\n\n## Légal\nDroit français. CGV à vérifier.", spaces: ["coding", "legal"] }));
    if (cfg.level === "two") {
      if (input.includes("[VALIDÉ]")) await call("delegate", { space: "coding", task: "Intégrer la page CGV validée", artifact_ids: [/artefact (\w+)/.exec(input)![1]] });
      else {
        const r = await call("delegate", { space: "legal", task: "Rédiger les CGV", artifact_ids: [] });
        const id = /artefact (\w+)/.exec(r)?.[1];
        if (id) await call("request_validation", { artifact_id: id, message: "Voici le projet de CGV (simulé)." });
      }
      return done("(simulé) C'est fait, regarde la carte ci-dessus.");
    }
    if (cfg.agentName.startsWith("THREE")) return done(JSON.stringify({ ok: true, reason: "(simulé) conforme", hours: 3 }));
    if (cfg.files && cfg.cwd) { const { writeFileSync, mkdirSync } = await import("node:fs"); mkdirSync(`${cfg.cwd}/pages`, { recursive: true }); writeFileSync(`${cfg.cwd}/pages/cgv.vue`, "<template><main><h1>CGV (simulé)</h1></main></template>\n"); return done("(simulé) page pages/cgv.vue ajoutée"); }
    return done("# Conditions générales de vente (simulé)\n\n> Projet de document — à faire valider par un juriste avant publication.\n\n1. Objet\n2. Prix\n3. Droit applicable : droit français.");
  }
}

const fallback = (): Harness => {
  if (process.env.ACROM_PROVIDER === "codex") return new LoopHarness();
  return process.env.ANTHROPIC_API_KEY || process.env.ACROM_LLM_KEY ? new ClaudeAgentHarness() : new FakeHarness();
};

/** Le modèle choisi dans le Store pour le niveau de l'agent ; sinon le réglage par défaut. */
export const useHarness = (): Harness => {
  if (process.env.ACROM_HARNESS === "fake") return new FakeHarness();
  const base = fallback();
  return {
    simulated: base.simulated,
    run: (cfg, input, onEvent) => {
      const choice = levelChoice(cfg.level) ?? byWeight(LEVEL_WEIGHT[cfg.level]!);
      return (choice ? new LoopHarness(askFor(choice)) : base).run(cfg, input, onEvent);
    },
  };
};
