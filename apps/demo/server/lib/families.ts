// Classement des modèles : type, famille, logo. Règles déterministes sur le nom et les sorties déclarées.
import { existsSync } from "node:fs";
import { join } from "node:path";

export type Kind = "conversation" | "image" | "video" | "voix" | "decision" | "embeddings" | "monde";
export const kindOf = (out: string[] = ["text"]): Kind =>
  out.includes("video") ? "video" : out.includes("image") ? "image" : out.some((o) => ["speech", "audio", "transcription"].includes(o)) ? "voix"
    : out.includes("decisions") ? "decision" : out.some((o) => ["embeddings", "rerank"].includes(o)) ? "embeddings" : "conversation";

const PUBLISHERS: Record<string, [name: string, logo: string]> = {
  openai: ["OpenAI", "openai"], anthropic: ["Anthropic", "anthropic"], google: ["Google", "google"], deepseek: ["DeepSeek", "deepseek"], qwen: ["Alibaba", "qwen"], mistralai: ["Mistral", "mistral"],
  meta: ["Meta", "meta"], "meta-llama": ["Meta", "meta"], "x-ai": ["xAI", "xai"], "z-ai": ["Z.ai", "zai"], moonshotai: ["Moonshot", "moonshot"], minimax: ["MiniMax", "minimax"], nvidia: ["NVIDIA", "nvidia"],
  microsoft: ["Microsoft", "microsoft"], amazon: ["Amazon", "aws"], "black-forest-labs": ["Black Forest Labs", "bfl"], cohere: ["Cohere", "cohere"], perplexity: ["Perplexity", "perplexity"],
  "bytedance-seed": ["ByteDance", "bytedance"], bytedance: ["ByteDance", "bytedance"], tencent: ["Tencent", "tencent"], elevenlabs: ["ElevenLabs", "elevenlabs"], stabilityai: ["Stability AI", "stability"], runway: ["Runway", "runway"], kwaivgi: ["Kling", "kling"], jev: ["Jev", ""],
};
export const publisherName = (p: string) => PUBLISHERS[p]?.[0] ?? p;

const FAMILIES: [RegExp, name: string, logo: string][] = [
  [/nano.?banana/i, "Nano Banana", "nanobanana"], [/gpt.*(image)|dall.?e/i, "GPT Image", "openai"], [/sora/i, "Sora", "sora"], [/whisper/i, "Whisper", "openai"], [/\bgpt.?oss/i, "GPT-OSS", "openai"],
  [/\bgpt|chatgpt|codex/i, "GPT", "openai"], [/^o\d/i, "OpenAI o", "openai"], [/claude|fable|mythos|opus|sonnet|haiku/i, "Claude", "claude"], [/gemma/i, "Gemma", "gemma"], [/imagen/i, "Imagen", "google"], [/\bveo/i, "Veo", "google"],
  [/lyria/i, "Lyria", "google"], [/gemini/i, "Gemini", "gemini"], [/deepseek/i, "DeepSeek", "deepseek"], [/qwen/i, "Qwen", "qwen"], [/\bwan\b/i, "Wan", "qwen"], [/llama/i, "Llama", "meta"], [/muse/i, "Muse", "meta"],
  [/mistral|mixtral|ministral|codestral|devstral|magistral|voxtral|pixtral/i, "Mistral", "mistral"], [/grok/i, "Grok", "grok"], [/glm/i, "GLM", "chatglm"], [/kimi/i, "Kimi", "kimi"], [/minimax|hailuo/i, "MiniMax", "minimax"],
  [/nemotron/i, "Nemotron", "nvidia"], [/flux/i, "FLUX", "flux"], [/seedream/i, "Seedream", "bytedance"], [/seedance/i, "Seedance", "bytedance"], [/kling/i, "Kling", "kling"], [/hunyuan|\bhy\d/i, "Hunyuan", "hunyuan"], [/\bjev/i, "Jev", ""],
];
export function familyOf(publisher: string, name: string): { family: string; logo: string } {
  const hit = FAMILIES.find(([re]) => re.test(name));
  const family = hit?.[1] ?? (name.split(/[\s:/_-]+/)[0] || name).replace(/\d+(\.\d+)*$/, "") ?? name;
  const logo = hit?.[2] || PUBLISHERS[publisher]?.[1] || "";
  return { family: family || name, logo: logo && existsSync(join(process.cwd(), "public", "logos", `${logo}.svg`)) ? `/logos/${logo}.svg` : "" };
}
