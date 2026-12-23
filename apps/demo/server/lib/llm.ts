// Un seul contrat pour tous les fournisseurs : du texte entre, du texte sort. La boucle d'outils est dans codex.ts.
import { readFileSync } from "node:fs";
import { createError } from "h3";
import { codexAsk } from "./codex";
import { serverSecret } from "./vault";
import type { Ask } from "./types";

export interface Choice { id: string; name: string; publisher: string; hf: string; priceIn: number | null; priceOut: number | null; method: "abonnement" | "api" | "openrouter" | "huggingface" | "local" }

const API: Record<string, [url: string, key: string]> = {
  openai: ["https://api.openai.com/v1", "OPENAI_API_KEY"], anthropic: ["https://api.anthropic.com/v1", "ANTHROPIC_API_KEY"], deepseek: ["https://api.deepseek.com", "DEEPSEEK_API_KEY"],
  mistralai: ["https://api.mistral.ai/v1", "MISTRAL_API_KEY"], "x-ai": ["https://api.x.ai/v1", "XAI_API_KEY"], google: ["https://generativelanguage.googleapis.com/v1beta/openai", "GOOGLE_API_KEY"],
};

export function endpoint(c: Choice): { url: string; key: string | null; model: string } {
  const bare = c.id.split("/").slice(1).join("/");
  if (c.method === "openrouter") return { url: "https://openrouter.ai/api/v1", key: "OPENROUTER_API_KEY", model: c.id };
  if (c.method === "huggingface") return { url: "https://router.huggingface.co/v1", key: "HF_TOKEN", model: c.hf || c.id };
  if (c.method === "local") return { url: `${process.env.ACROM_OLLAMA_URL || "http://127.0.0.1:11434"}/v1`, key: null, model: `hf.co/${c.hf || c.id}` };
  const api = API[c.publisher];
  if (!api) throw createError({ statusCode: 400, message: `Pas encore d'appel direct pour ${c.publisher} : passe par OpenRouter.` });
  return { url: api[0], key: api[1], model: c.publisher === "anthropic" ? bare.replace(/\./g, "-") : bare };
}

export function askFor(c: Choice): Ask {
  if (c.method === "abonnement") return codexAsk(c.id.split("/")[1]);
  const e = endpoint(c);
  return async (prompt, images = []) => {
    const content = images.length ? [{ type: "text", text: prompt }, ...images.map((f) => ({ type: "image_url", image_url: { url: `data:image/${f.split(".").pop()!.toLowerCase().replace("jpg", "jpeg")};base64,${readFileSync(f).toString("base64")}` } }))] : prompt;
    const key = e.key ? await serverSecret(e.key) : "";
    const r = await fetch(`${e.url}/chat/completions`, {
      method: "POST", signal: AbortSignal.timeout(300000),
      headers: { "content-type": "application/json", ...(key ? { authorization: `Bearer ${key}` } : {}) },
      body: JSON.stringify({ model: e.model, messages: [{ role: "user", content }] }),
    });
    const j: any = await r.json().catch(() => ({}));
    const text = j.choices?.[0]?.message?.content;
    if (!r.ok || !text) throw createError({ statusCode: 502, message: `${c.name} : ${j.error?.message ?? j.message ?? `erreur ${r.status}`}`.slice(0, 200) });
    const input = j.usage?.prompt_tokens ?? 0, output = j.usage?.completion_tokens ?? 0;
    return { text, tokens: input + output, input, output, model: c.id.split("/")[1] ?? c.id, costUsd: (input * (c.priceIn ?? 0) + output * (c.priceOut ?? 0)) / 1e6 };
  };
}

/** Modèle choisi à la main dans la discussion : l'abonnement ChatGPT pour OpenAI, sinon la clé du fournisseur (via le broker). */
export const MODEL_ID = /^[a-z0-9-]+\/[A-Za-z0-9._:-]{1,100}$/;
export function picked(id?: string, name?: string): Choice | undefined {
  if (!id || !MODEL_ID.test(id)) return undefined;
  const publisher = id.split("/")[0]!;
  return { id, name: name || id, publisher, hf: "", priceIn: null, priceOut: null, method: publisher === "openai" ? "abonnement" : "api" };
}

// La hiérarchie est le poids du modèle : un modèle par poids, du plus lourd au plus léger (classés par prix).
export type Weight = "MAX" | "XL" | "L" | "M" | "S";
const BY_WEIGHT: Record<Weight, [string, string]> = {
  MAX: ["openai/gpt-6-astra", "GPT-6 Astra"], XL: ["openai/gpt-6.2-astra", "GPT-6.2 Astra"], L: ["openai/gpt-6.2-sol", "GPT-6.2 Sol"],
  M: ["openai/gpt-6.1-terra", "GPT-6.1 Terra"], S: ["openai/gpt-6-luna", "GPT-6 Luna"],
};
export const LEVEL_WEIGHT: Record<string, Weight> = { one: "MAX", two: "XL", three: "L", four: "M" };
/** Le modèle par défaut d'un poids, avec l'abonnement ChatGPT ; sinon le réglage du fournisseur s'applique. */
export function byWeight(w: Weight): Choice | undefined {
  if (process.env.ACROM_PROVIDER !== "codex" || process.env.ACROM_HARNESS === "fake") return undefined;
  const [id, name] = BY_WEIGHT[w];
  return picked(id, name);
}
