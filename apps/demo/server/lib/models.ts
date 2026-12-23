// Catalogue réel des modèles et moyens de connexion. Les clés restent dans le Vault.
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { all, levelChoices, now, run } from "./db";
import { askFor, type Choice } from "./llm";
import { familyOf, kindOf, publisherName, type Kind } from "./families";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { serverSecret, vault } from "./vault";

export interface Model { id: string; name: string; publisher: string; open: boolean; hf: string; context: number; priceIn: number | null; priceOut: number | null; source: "OpenRouter" | "Hugging Face" | "Jev" | "Mon accès"; kind: Kind; desc?: string; bench?: string[]; rows?: [string, string][] }
export type Method = "abonnement" | "api" | "openrouter" | "huggingface" | "local";

export const API_PROVIDERS: Record<string, { key: string; url: string; headers: (k: string) => Record<string, string> }> = {
  openai: { key: "OPENAI_API_KEY", url: "https://api.openai.com/v1/models", headers: (k) => ({ authorization: `Bearer ${k}` }) },
  anthropic: { key: "ANTHROPIC_API_KEY", url: "https://api.anthropic.com/v1/models", headers: (k) => ({ "x-api-key": k, "anthropic-version": "2023-06-01" }) },
  deepseek: { key: "DEEPSEEK_API_KEY", url: "https://api.deepseek.com/models", headers: (k) => ({ authorization: `Bearer ${k}` }) },
  mistralai: { key: "MISTRAL_API_KEY", url: "https://api.mistral.ai/v1/models", headers: (k) => ({ authorization: `Bearer ${k}` }) },
  "x-ai": { key: "XAI_API_KEY", url: "https://api.x.ai/v1/models", headers: (k) => ({ authorization: `Bearer ${k}` }) },
  google: { key: "GOOGLE_API_KEY", url: "https://generativelanguage.googleapis.com/v1beta/openai/models", headers: (k) => ({ authorization: `Bearer ${k}` }) },
};

let cache: { at: number; models: Model[] } | undefined;
/** Les meilleurs classements publiés (Design Arena, via OpenRouter). Rien n'est calculé ni inventé. */
const topBench = (b: any): string[] => ((b?.design_arena ?? []) as any[]).filter((x) => x.rank).sort((a, c) => a.rank - c.rank).slice(0, 5).map((x) => `${x.category} (${x.arena}) : ${x.rank}e · ${x.elo} Elo`);
async function openrouter(): Promise<Model[]> {
  if (cache && Date.now() - cache.at < 600000) return cache.models;
  const r = await fetch("https://openrouter.ai/api/v1/models?output_modalities=all", { signal: AbortSignal.timeout(20000) });
  if (!r.ok) return cache?.models ?? [];
  const price = (v: string) => (Number(v) >= 0 ? Number(v) * 1e6 : null);
  const models: Model[] = ((await r.json()) as any).data.filter((m: any) => !m.id.startsWith("openrouter/") && !m.id.includes(":batch"))
    .sort((a: any, b: any) => b.created - a.created)
    .map((m: any) => ({ id: m.id, name: m.name.replace(/^[^:]+: /, ""), publisher: m.id.split("/")[0].replace(/^~/, ""), open: !!(m.is_open_weight || m.hugging_face_id), hf: m.hugging_face_id || "", context: m.context_length, priceIn: price(m.pricing.prompt), priceOut: price(m.pricing.completion), source: "OpenRouter", kind: kindOf(m.architecture?.output_modalities), desc: String(m.description ?? "").slice(0, 600), bench: topBench(m.benchmarks) }));
  cache = { at: Date.now(), models };
  return models;
}
async function huggingface(q: string): Promise<Model[]> {
  const r = await fetch(`https://huggingface.co/api/models?${new URLSearchParams({ search: q, pipeline_tag: "text-generation", sort: "downloads", limit: "20" })}`, { signal: AbortSignal.timeout(15000) });
  if (!r.ok) return [];
  return ((await r.json()) as any[]).map((m) => ({ id: m.id, name: m.id.split("/").pop(), publisher: m.id.includes("/") ? m.id.split("/")[0] : "Hugging Face", open: true, hf: m.id, context: 0, priceIn: null, priceOut: null, source: "Hugging Face", kind: "conversation" as Kind }));
}

async function worlds(): Promise<Model[]> {
  const r = await fetch("https://huggingface.co/api/models?filter=world-model&sort=downloads&limit=30", { signal: AbortSignal.timeout(15000) }).catch(() => null);
  if (!r?.ok) return [];
  return ((await r.json()) as any[]).map((m) => ({ id: m.id, name: m.id.split("/").pop(), publisher: m.id.split("/")[0], open: true, hf: m.id, context: 0, priceIn: null, priceOut: null, source: "Hugging Face", kind: "monde" }));
}

const bare = (publisher: string, slug: string): Model => ({ id: `${publisher}/${slug}`, name: slug.split("-").map((w) => (w === "gpt" ? "GPT" : w.charAt(0).toUpperCase() + w.slice(1))).join(" ").replace("GPT ", "GPT-").replace("Deepseek", "DeepSeek"), publisher, open: false, hf: "", context: 0, priceIn: null, priceOut: null, source: "Mon accès", kind: "conversation" });
const codexSlugs = (): string[] => { try { return JSON.parse(readFileSync(join(homedir(), ".codex", "models_cache.json"), "utf8")).models.filter((m: any) => m.visibility !== "hide").map((m: any) => m.slug); } catch { return []; } };

let mine: { at: number; list: (Model & { via: string })[] } | undefined;
/** Ce à quoi l'utilisateur a réellement accès : abonnement, puis clés présentes dans le Vault. */
async function accessible(catalogue: Model[]): Promise<(Model & { via: string })[]> {
  if (mine && Date.now() - mine.at < 300000) return mine.list;
  const keys = await vault.listKeys({ kind: "global" }).catch(() => [] as string[]);
  const pick = (publisher: string, slug: string, via: string) => ({ ...(catalogue.find((m) => m.id === `${publisher}/${slug}`) ?? bare(publisher, slug)), via });
  const list: (Model & { via: string })[] = codexReady() ? codexSlugs().map((s) => pick("openai", s, "Ton abonnement ChatGPT")) : [];
  for (const [publisher, p] of Object.entries(API_PROVIDERS)) {
    if (!keys.includes(p.key)) continue;
    try {
      const key = await serverSecret(p.key);
      const r = await fetch(p.url, { headers: p.headers(key), signal: AbortSignal.timeout(15000) });
      if (!r.ok) continue;
      let via = `Ta clé ${publisherName(publisher)}`;
      if (publisher === "deepseek") { const bal: any = await (await fetch("https://api.deepseek.com/user/balance", { headers: p.headers(key) })).json(); if (bal.is_available === false) via += " · solde à 0 $"; }
      for (const m of ((await r.json()) as any).data) list.push(pick(publisher, String(m.id).replace(/^models\//, ""), via));
    } catch { /* fournisseur injoignable : on ne l'affiche pas */ }
  }
  if (keys.includes("JEV_API_KEY")) list.push({ id: "jev/jev", name: "Jev", publisher: "jev", open: false, hf: "", context: 0, priceIn: null, priceOut: null, source: "Jev", kind: "decision", via: "Ta clé Jev · non vérifiée" });
  mine = { at: Date.now(), list };
  return list;
}

const SHEET_ONLY = "Fiche ajoutée · pas encore connecté";
export async function catalog(q: string, openness: "all" | "open" | "proprietary", kinds: Kind[], view: "mine" | "catalog") {
  const wants = (k: Kind) => !kinds.length || kinds.includes(k);
  const catalogue = await openrouter();
  const access = await accessible(catalogue);
  const needle = q.trim().toLowerCase();
  const added = all<{ id: string; method: Method }>("select * from models");
  const owned: (Model & { via?: string })[] = [...access, ...added.filter((a) => !access.some((x) => x.id === a.id)).flatMap((a) => { const found = catalogue.find((c) => c.id === a.id); return found ? [{ ...found, via: a.method === "openrouter" ? "Via OpenRouter" : "Ajouté" }] : []; })];
  const custom = all<{ data: string }>("select data from custom_models").map((r) => JSON.parse(r.data) as Model);
  for (const c of custom) { const i = owned.findIndex((x) => x.id === c.id); if (i < 0) owned.push({ ...c, via: SHEET_ONLY }); }
  let list: (Model & { via?: string })[] = view === "mine" ? owned : [...custom, ...catalogue, ...(kinds.includes("monde") ? await worlds() : [])];
  if (view === "catalog" && needle.length >= 3 && openness !== "proprietary" && wants("conversation")) {
    const known = new Set(list.map((m) => m.hf.toLowerCase()));
    list = [...list, ...(await huggingface(needle).catch(() => [])).filter((m) => !known.has(m.hf.toLowerCase()))];
  }
  list = list.filter((m) => wants(m.kind));
  if (view === "catalog" && openness !== "all") list = list.filter((m) => m.open === (openness === "open"));
  if (needle) list = list.filter((m) => `${m.name} ${m.id} ${familyOf(m.publisher, m.name).family} ${publisherName(m.publisher)}`.toLowerCase().includes(needle));
  const active = all<{ id: string; method: Method }>("select * from models");
  const via = new Map(owned.map((m) => [m.id, m.via]));
  const families = new Map<string, any>();
  for (const m of list) {
    const { family, logo } = familyOf(m.publisher, m.name);
    const key = `${m.publisher}|${family}|${m.kind}`;
    if (!families.has(key)) families.set(key, { key, family, logo, publisher: publisherName(m.publisher), kind: m.kind, via: "", models: [] });
    const f = families.get(key);
    const access1 = via.get(m.id) ?? "";
    f.via ||= access1;
    f.models.push({ ...m, via: access1, active: active.find((a) => a.id === m.id)?.method ?? null });
  }
  return { levels: levelChoices(), owned: owned.filter((m) => m.kind === "conversation" && m.via !== SHEET_ONLY).map((m) => ({ ...m, desc: "", bench: [] })), total: list.length, families: [...families.values()].sort((a, b) => Number(!!b.via) - Number(!!a.via) || b.models.length - a.models.length).slice(0, 60) };
}

const codexReady = () => { const r = spawnSync(process.execPath, [join(process.cwd(), "node_modules", "@openai", "codex", "bin", "codex.js"), "login", "status"], { encoding: "utf8", timeout: 20000 }); return /ChatGPT/.test(`${r.stdout}${r.stderr}`); };
const ollama = async () => { try { return ((await (await fetch(`${process.env.ACROM_OLLAMA_URL || "http://127.0.0.1:11434"}/api/tags`, { signal: AbortSignal.timeout(2000) })).json()) as any).models.map((m: any) => m.name as string); } catch { return null; } };
const secretFor = (m: { publisher: string }, method: Method) => (method === "openrouter" ? "OPENROUTER_API_KEY" : method === "huggingface" ? "HF_TOKEN" : method === "api" ? (API_PROVIDERS[m.publisher]?.key ?? `${m.publisher.toUpperCase().replace(/[^A-Z0-9]/g, "_")}_API_KEY`) : null);

/** Ce qu'on peut proposer pour ce modèle, avec l'état réel de chaque moyen. */
export async function options(m: Model) {
  const keys = await vault.listKeys({ kind: "global" });
  const opt = (method: Method, label: string, ready: boolean, note: string) => ({ method, label, ready, note, secret: secretFor(m, method), hasSecret: keys.includes(secretFor(m, method) ?? "") });
  const out = [];
  // Un éditeur qui a sa propre API la propose aussi pour ses modèles ouverts (DeepSeek, Mistral…).
  if (!m.open || API_PROVIDERS[m.publisher]) out.push(opt("api", "Clé API de l'éditeur", true, "La clé est rangée dans le Vault."));
  if (!m.open) {
    if (m.publisher === "openai") { const ok = codexReady(); out.push(opt("abonnement", "Abonnement ChatGPT", ok, ok ? "Connecté sur cette machine (Codex). L'accès au modèle dépend de ton offre." : "Aucune session ChatGPT trouvée.")); }
    if (m.publisher === "anthropic") out.push(opt("abonnement", "Abonnement Claude", false, "La connexion par abonnement Claude n'est pas encore branchée."));
  } else {
    const local = await ollama();
    out.push(opt("local", "Installer sur ma machine", !!local, local ? "Ollama détecté." : "Ollama n'est pas installé sur cette machine."));
    if (m.source === "Hugging Face" || m.hf) out.push(opt("huggingface", "API Hugging Face", true, "Passe par un jeton Hugging Face."));
  }
  if (m.source === "OpenRouter") out.push(opt("openrouter", "Via OpenRouter", true, "Service tiers."));
  return out;
}

/** Active un modèle seulement après un contrôle réel de la connexion. Renvoie une phrase pour l'écran. */
export async function activate(m: Model, method: Method): Promise<string> {
  const option = (await options(m)).find((o) => o.method === method);
  if (!option?.ready) throw new Error(option?.note ?? "Moyen indisponible");
  let note = "";
  if (method === "local") {
    const name = m.id.split("/").pop()!.toLowerCase();
    if (!(await ollama())?.some((n: string) => n.toLowerCase().startsWith(name))) throw new Error(`Modèle pas encore téléchargé. Lance : ollama pull hf.co/${m.hf || m.id}`);
  }
  if (option.secret) {
    if (!option.hasSecret) throw new Error(`Ajoute d'abord la clé ${option.secret}`);
    const key = await serverSecret(option.secret);
    const check = method === "openrouter" ? { url: "https://openrouter.ai/api/v1/credits", headers: { authorization: `Bearer ${key}` } }
      : method === "huggingface" ? { url: "https://huggingface.co/api/whoami-v2", headers: { authorization: `Bearer ${key}` } }
      : API_PROVIDERS[m.publisher] ? { url: API_PROVIDERS[m.publisher]!.url, headers: API_PROVIDERS[m.publisher]!.headers(key) } : null;
    if (!check) note = " Clé présente, mais ce fournisseur n'est pas encore vérifié automatiquement.";
    else {
      const r = await fetch(check.url, { headers: check.headers, signal: AbortSignal.timeout(15000) });
      if (!r.ok) throw new Error(`Le fournisseur refuse la clé ${option.secret} (${r.status})`);
      if (method === "openrouter") { const d: any = (await r.json() as any).data; if (d.total_usage >= d.total_credits) throw new Error("Solde OpenRouter épuisé : recharge-le avant d'activer."); }
    }
  }
  run("insert or replace into models values(?,?,?)", m.id, method, now());
  return `${m.name} activé.${note}`;
}
export function deactivate(id: string) {
  run("delete from models where id=?", id);
  for (const [level, c] of Object.entries(levelChoices() as Record<string, Choice>)) if (c.id === id) run("delete from levels where level=?", level);
}

/** Confie un niveau à un modèle activé, seulement après qu'il a réellement répondu. */
export async function assign(level: string, m: Model | null) {
  if (!m) { run("delete from levels where level=?", level); return "Retour au modèle par défaut."; }
  let row = all<{ method: Method }>("select method from models where id=?", m.id)[0];
  if (!row) {
    const via = (await accessible(await openrouter())).find((x) => x.id === m.id)?.via;
    if (!via) throw new Error("Ajoute d'abord ce modèle");
    row = { method: via.startsWith("Ton abonnement") ? "abonnement" : "api" };
  }
  const choice: Choice = { id: m.id, name: m.name, publisher: m.publisher, hf: m.hf, priceIn: m.priceIn, priceOut: m.priceOut, method: row.method };
  await askFor(choice)("Réponds seulement : OK");
  run("insert or replace into levels values(?,?)", level, JSON.stringify(choice));
  return `${m.name} a répondu : il est maintenant utilisé par ${level.toUpperCase()}.`;
}

/** Ajoute une famille entière : la connexion est contrôlée une fois, puis chaque version est enregistrée. */
export async function addFamily(models: Model[], method: Method) {
  await activate(models[0]!, method);
  for (const m of models) run("insert or replace into models values(?,?,?)", m.id, method, now());
  return `${models.length} version${models.length > 1 ? "s ajoutées" : " ajoutée"} à Mes modèles.`;
}
