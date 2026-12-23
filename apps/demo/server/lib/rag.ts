// Mémoire / RAG (architecture, chapitre 7) : le périmètre d'abord, puis recherche par le sens (Qdrant)
// et par les mots (Meilisearch), fusion, et un Context Pack court. L'index est dérivé : il se reconstruit depuis les fichiers.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { all, run, useDb } from "./db";
import { adopt, published } from "./artefacts";
import { extractText, IMAGE, inside, list, spaceDir } from "./files";

const cfg = () => ({
  embed: process.env.ACROM_AGENTS_URL ?? "",
  meili: process.env.ACROM_MEILI_URL ?? "", meiliKey: process.env.ACROM_MEILI_KEY ?? "",
  qdrant: process.env.ACROM_QDRANT_URL ?? "", qdrantKey: process.env.ACROM_QDRANT_KEY ?? "",
  index: process.env.ACROM_RAG_INDEX || "acrom",
});
export const enabled = () => { const c = cfg(); return !!(c.embed && c.meili && c.qdrant); };

async function call(url: string, method: string, body: unknown, headers: Record<string, string> = {}) {
  const r = await fetch(url, { method, headers: { "content-type": "application/json", ...headers }, body: body === undefined ? undefined : JSON.stringify(body), signal: AbortSignal.timeout(120_000) });
  if (!r.ok) throw new Error(`${new URL(url).host} ${r.status} : ${(await r.text()).slice(0, 300)}`);
  return r.json() as Promise<any>;
}
async function meili(path: string, method: string, body?: unknown) {
  const auth = { authorization: `Bearer ${cfg().meiliKey}` };
  const r = await call(`${cfg().meili}/indexes/${cfg().index}${path}`, method, body, auth);
  // Les écritures de Meilisearch sont asynchrones : on attend qu'elles soient cherchables.
  for (let n = 0; r.taskUid !== undefined && n < 240; n++) {
    const t = await call(`${cfg().meili}/tasks/${r.taskUid}`, "GET", undefined, auth);
    if (t.status === "succeeded") break;
    if (t.status === "failed" || t.status === "canceled") throw new Error(`Meilisearch : ${t.error?.message ?? t.status}`);
    await new Promise((ok) => setTimeout(ok, 250));
  }
  return r;
}
const qdrant = (kind: "text" | "image", path: string, method: string, body?: unknown) => call(`${cfg().qdrant}/collections/${cfg().index}-${kind}${path}`, method, body, { "api-key": cfg().qdrantKey });
const embed = async (kind: "text" | "clip-text" | "clip-image", inputs: string[]): Promise<number[][]> => (await call(`${cfg().embed}/embed`, "POST", { kind, inputs })).vectors;

/** Découpe en morceaux d'environ 1 200 caractères, aux sauts de paragraphe quand il y en a. */
export function chunks(text: string, size = 1200): string[] {
  const out: string[] = [];
  let current = "";
  for (const para of text.split(/\n{2,}/)) {
    for (let i = 0; i < para.length || i === 0; i += size) {
      const piece = para.slice(i, i + size);
      if (current && current.length + piece.length > size) { out.push(current.trim()); current = ""; }
      current += `${piece}\n\n`;
    }
    if (out.length >= 200) break;
  }
  if (current.trim()) out.push(current.trim());
  return out;
}
const idFor = (...parts: (string | number)[]) => {
  const h = createHash("sha256").update(parts.join("\u0000")).digest("hex");
  return `${h.slice(0, 8)}-${h.slice(8, 12)}-${h.slice(12, 16)}-${h.slice(16, 20)}-${h.slice(20, 32)}`; // Qdrant veut un UUID
};
const scopeOf = (project: string, space: string) => `${project}/${space}`;

let ready = false, configured = false;
function db() {
  if (!ready) { useDb().exec("create table if not exists rag_files(project text, space text, path text, at real, primary key(project, space, path))"); ready = true; }
}
async function forget(project: string, space: string, path: string) {
  const file = idFor(project, space, path);
  await meili("/documents/delete", "POST", { filter: `file = "${file}"` });
  const filter = { must: [{ key: "file", match: { value: file } }] };
  await qdrant("text", "/points/delete", "POST", { filter });
  await qdrant("image", "/points/delete", "POST", { filter });
  run("delete from rag_files where project=? and space=? and path=?", project, space, path);
}
async function add(project: string, space: string, path: string, at: number) {
  const full = inside(spaceDir(project, space), path), file = idFor(project, space, path);
  const base = { file, project, scope: scopeOf(project, space), space, path };
  if (IMAGE.test(path)) {
    const [vector] = await embed("clip-image", [readFileSync(full).toString("base64")]);
    await qdrant("image", "/points?wait=true", "PUT", { points: [{ id: file, vector, payload: { ...base, text: "(image)" } }] });
  } else {
    let text = "";
    if (!/\.acrom$/i.test(path)) { try { text = (await extractText(full)).slice(0, 240_000); } catch { /* illisible : indexé par son nom */ } }
    const parts = chunks(`${path}\n\n${text}`), ids = parts.map((_, i) => idFor(file, i));
    for (let i = 0; i < parts.length; i += 32) {
      const batch = parts.slice(i, i + 32), vectors = await embed("text", batch);
      await qdrant("text", "/points?wait=true", "PUT", { points: batch.map((t, k) => ({ id: ids[i + k], vector: vectors[k], payload: { ...base, text: t } })) });
    }
    await meili("/documents?primaryKey=id", "POST", parts.map((t, i) => ({ id: ids[i], ...base, text: t })));
  }
  run("insert into rag_files values(?,?,?,?) on conflict(project,space,path) do update set at=excluded.at", project, space, path, at);
}

/** Met l'index à jour pour un Space : seuls les fichiers nouveaux, modifiés ou disparus sont traités. */
export async function sync(project: string, space: string) {
  db();
  if (!configured) {
    await meili("/settings", "PATCH", { filterableAttributes: ["file", "scope"], searchableAttributes: ["path", "text"] });
    configured = true;
  }
  const known = new Map(all<{ path: string; at: number }>("select path,at from rag_files where project=? and space=?", project, space).map((r) => [r.path, r.at]));
  const files = list(spaceDir(project, space)).filter((e) => !e.folder && e.path !== "SPACE.md" && e.size < 25_000_000).slice(0, 1500);
  for (const e of files) {
    if (known.get(e.path) === e.at) { known.delete(e.path); continue; }
    if (known.has(e.path)) { await forget(project, space, e.path); known.delete(e.path); }
    await add(project, space, e.path, e.at);
  }
  for (const path of known.keys()) await forget(project, space, path);
}

export interface Hit { space: string; path: string; text: string; score: number; stable: boolean }
/** Fusion par rang (RRF) des listes de résultats ; le contenu validé remonte. */
export function fuse(lists: { space: string; path: string; text: string }[][], stable: (space: string, path: string) => boolean, limit = 8): Hit[] {
  const found = new Map<string, Hit>();
  for (const results of lists) results.forEach((r, rank) => {
    const key = `${r.space}\u0000${r.path}\u0000${r.text}`;
    const hit = found.get(key) ?? { space: r.space, path: r.path, text: r.text, score: 0, stable: stable(r.space, r.path) };
    hit.score += 1 / (60 + rank);
    found.set(key, hit);
  });
  return [...found.values()].map((h) => ({ ...h, score: h.score * (h.stable ? 1.25 : 1) })).sort((a, b) => b.score - a.score).slice(0, limit);
}

/** Cherche dans les Spaces autorisés, et nulle part ailleurs. */
export async function search(project: string, spaces: string[], query: string): Promise<Hit[]> {
  if (!spaces.length) return [];
  for (const s of spaces) await sync(project, s);
  const scopes = spaces.map((s) => scopeOf(project, s));
  const filter = { must: [{ key: "scope", match: { any: scopes } }] };
  const [[vector], [clip]] = await Promise.all([embed("text", [query]), embed("clip-text", [query])]);
  const [sense, words, images] = await Promise.all([
    qdrant("text", "/points/search", "POST", { vector, filter, limit: 20, with_payload: true }),
    meili("/search", "POST", { q: query, filter: `scope IN [${scopes.map((s) => JSON.stringify(s)).join(",")}]`, limit: 20 }),
    qdrant("image", "/points/search", "POST", { vector: clip, filter, limit: 4, with_payload: true }),
  ]);
  const isStable = (space: string, path: string) => {
    const a = adopt({ project, space }, path, inside(spaceDir(project, space), path));
    return !!a && published(a).stable;
  };
  const rows = (r: any[]) => r.map((x) => ({ space: String(x.space), path: String(x.path), text: String(x.text) }));
  // Sécurité en profondeur : même si un index renvoyait autre chose, rien ne sort du périmètre.
  const keep = (r: any[]) => rows(r.filter((x) => scopes.includes(x.scope)));
  return fuse([keep(sense.result.map((p: any) => p.payload)), keep(words.hits), keep(images.result.map((p: any) => p.payload))], isStable);
}
