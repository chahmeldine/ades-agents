// Un Space est un vrai dossier : ~/Acrom/<Projet>/<Space>/, avec un SPACE.md qui le décrit (son mini harnais).
// Rien n'est effacé : la suppression déplace vers la corbeille, et un Word ou Excel modifié garde son original.
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, renameSync, statSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { all, dataDir } from "./db";
import { allowedPath } from "./paths";
import { recordMove, recordTrash, recordWrite } from "./artefacts";

export const workspaceRoot = process.env.ACROM_WORKSPACE || (process.env.ACROM_DATA ? join(process.env.ACROM_DATA, "workspace") : join(homedir(), "Acrom"));
const ID = /^[A-Za-z0-9_~-]{1,40}$/;
const clean = (n: string) => n.replace(/[\\/:*?"<>|\x00-\x1f]/g, " ").replace(/\s+/g, " ").replace(/^[. ]+|[. ]+$/g, "").slice(0, 60) || "Sans nom";
const registryFile = () => join(dataDir, "spaces.json");
const registry = (): Record<string, string> => (existsSync(registryFile()) ? JSON.parse(readFileSync(registryFile(), "utf8")) : {});

/** À quel Space appartient ce dossier. */
export function spaceOf(dir: string): { project: string; space: string } | null {
  const same = (p: string) => resolve(p) === resolve(dir);
  const key = Object.entries(registry()).find(([, folder]) => same(join(workspaceRoot, folder)))?.[0];
  if (key) { const [project, space] = key.split("|"); return { project: project!, space: space! }; }
  const parts = relative(join(dataDir, "files"), resolve(dir)).split(/[\\/]/);
  return parts.length === 2 && parts.every((p) => ID.test(p) && p !== "..") ? { project: parts[0]!, space: parts[1]! } : null;
}
export function spaceDir(project: string, space: string) {
  if (!ID.test(project) || !ID.test(space)) throw new Error("Space inconnu");
  const known = registry()[`${project}|${space}`];
  // Tant que le Space n'a pas de nom, ses fichiers restent dans les données de l'application.
  const dir = known ? join(workspaceRoot, known) : join(dataDir, "files", project, space);
  mkdirSync(dir, { recursive: true });
  return dir;
}

export type SpecFields = Record<string, string>;
export interface SpaceMeta { project: string; projectName: string; space: string; spaceName: string; type: string; specs: string; fields?: SpecFields | null; brief?: string; agents?: { name: string; space: string; role: string }[]; spaces?: { name: string; type: string }[] }
/** Crée (ou renomme) le dossier du Space et met à jour son SPACE.md. */
export function ensureSpace(m: SpaceMeta) {
  if (!ID.test(m.project) || !ID.test(m.space)) throw new Error("Space inconnu");
  const reg = registry(), key = `${m.project}|${m.space}`;
  const projectFolder = clean(m.projectName || m.project);
  let folder = join(projectFolder, clean(m.spaceName || m.space));
  // Deux Spaces de même nom ne partagent pas un dossier.
  for (let n = 2; Object.entries(reg).some(([k, v]) => k !== key && v.toLowerCase() === folder.toLowerCase()); n++) folder = join(projectFolder, `${clean(m.spaceName)} (${n})`);
  const dir = join(workspaceRoot, folder), previous = reg[key] ? join(workspaceRoot, reg[key]!) : "";
  if (previous && previous !== dir && existsSync(previous) && !existsSync(dir)) { mkdirSync(dirname(dir), { recursive: true }); renameSync(previous, dir); }
  if (!existsSync(dir)) {
    mkdirSync(dir, { recursive: true });
    const old = join(dataDir, "files", m.project, m.space); // ancien emplacement : copié, pas déplacé
    if (!previous && existsSync(old)) cpSync(old, dir, { recursive: true });
  }
  if (reg[key] !== folder) { reg[key] = folder; mkdirSync(dataDir, { recursive: true }); writeFileSync(registryFile(), JSON.stringify(reg, null, 1)); }
  // Les anciens canevas prennent l'extension propre à Acrom.
  for (const e of list(dir)) if (!e.folder && e.path.endsWith(".canvas.json")) { const to = join(dir, e.path.replace(/\.canvas\.json$/, ".acrom")); if (!existsSync(to)) renameSync(join(dir, e.path), to); }
  writeProjectFiles(join(workspaceRoot, projectFolder), m);
  writeSpaceFile(dir, m);
  return dir;
}
/** Le projet est un dossier : son brief, la fiche de ses agents, puis un dossier par Space. Rien n'est réécrit. */
function writeProjectFiles(root: string, m: SpaceMeta) {
  const once = (path: string, text: string) => { if (!existsSync(path)) { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, text); } };
  if (m.brief !== undefined) once(join(root, "BRIEF.md"), `# ${m.projectName}\n\n${m.brief}\n\n## Spaces\n${(m.spaces ?? []).map((s) => `- ${s.name} (${s.type})`).join("\n")}\n`);
  for (const a of m.agents ?? []) once(join(root, "agents", `${clean(a.name)}.md`), `# ${a.name}\nSpace : ${a.space}\n\n## Rôle\n${a.role}\n`);
}
const SPECS = /<!-- specs:(.*?) -->/;
/** Specs gardées dans le SPACE.md, pour les retrouver à la prochaine ouverture. */
export function savedSpecs(dir: string): SpecFields | null {
  const file = join(dir, "SPACE.md");
  const found = existsSync(file) ? SPECS.exec(readFileSync(file, "utf8")) : null;
  try { return found ? JSON.parse(found[1]!) : null; } catch { return null; }
}
function writeSpaceFile(dir: string, m: SpaceMeta) {
  const file = join(dir, "SPACE.md");
  const before = existsSync(file) ? readFileSync(file, "utf8") : "";
  // Tout ce qui est sous « ## Notes » appartient à l'utilisateur et aux agents : jamais réécrit.
  const notes = before.includes("\n## Notes") ? before.slice(before.indexOf("\n## Notes")) : "\n## Notes\n";
  const files = list(dir).filter((e) => !e.folder && e.path !== "SPACE.md");
  const missions = all<{ agent_name: string; task: string; status: string; created_at: string }>(
    "select m.agent_name, m.task, m.status, m.created_at from missions m where m.project_id=? and m.agent_name like 'THREE-%' and m.task is not null and (m.agent_name=? or m.agent_name=?) order by m.created_at desc limit 10",
    m.project, `THREE-${m.spaceName}`, `THREE-${m.type}`);
  const last = files.reduce((t, f) => Math.max(t, f.at), 0);
  // Sans nouvelles specs (page rechargée), on garde celles du fichier.
  const kept = m.fields ? null : /## Objectif et règles\n([\s\S]*?)\n\n## Chiffres/.exec(before)?.[1]?.replace(SPECS, "").trim();
  const fields = m.fields ?? savedSpecs(dir);
  const text = `# ${m.spaceName}
Projet : ${m.projectName} · Type : ${m.type}

## Objectif et règles
${m.specs || kept || "(à remplir dans l'onglet Specs)"}${fields ? `\n<!-- specs:${JSON.stringify(fields).replace(/-->/g, "→")} -->` : ""}

## Chiffres
- Fichiers : ${files.length}
- Dernière modification : ${last ? new Date(last).toLocaleString("fr-FR") : "aucune"}
- Missions récentes : ${missions.length}

## Journal
${missions.map((x) => `- ${x.created_at.slice(0, 16).replace("T", " ")} · ${x.agent_name} · ${x.status} · ${x.task.replace(/\s+/g, " ").slice(0, 100)}`).join("\n") || "(rien encore)"}
${notes}`;
  if (text !== before) writeFileSync(file, text);
}

/** Chemin à l'intérieur du Space, jamais en dehors. */
export function inside(dir: string, p: string) {
  if (!p || !allowedPath(dir, p)) throw new Error(`Chemin refusé : ${p}`);
  const full = resolve(dir, p);
  let parent = full;
  while (!existsSync(parent)) parent = dirname(parent);
  if (full === resolve(dir) || relative(realpathSync(dir), realpathSync(parent)).startsWith("..")) throw new Error(`Chemin refusé : ${p}`);
  return full;
}
export interface Entry { path: string; folder: boolean; size: number; at: number }
export const IGNORED = /(^|\/)(node_modules|\.git|\.nuxt|\.output|\.vercel|\.originaux|dist|__pycache__|\.venv)(\/|$)|(^|\/)(\.env[^/]*|env_variables\.json)$/i;
export function list(dir: string, base = dir, out: Entry[] = []): Entry[] {
  for (const e of readdirSync(base, { withFileTypes: true })) {
    const full = join(base, e.name), path = relative(dir, full).replace(/\\/g, "/");
    if (e.isSymbolicLink() || IGNORED.test(path) || out.length >= 3000) continue;
    const s = statSync(full);
    out.push({ path, folder: e.isDirectory(), size: s.size, at: s.mtimeMs });
    if (e.isDirectory()) list(dir, full, out);
  }
  return out;
}
/** Ne remplace jamais un fichier existant : « nom (2).ext ». */
export function freePath(dir: string, p: string) {
  const dot = p.lastIndexOf("."), cut = dot > p.lastIndexOf("/") + 1 ? dot : p.length;
  let candidate = p;
  for (let n = 2; existsSync(inside(dir, candidate)); n++) candidate = `${p.slice(0, cut)} (${n})${p.slice(cut)}`;
  return candidate;
}
export function save(dir: string, p: string, data: Buffer | string) {
  const full = inside(dir, p);
  mkdirSync(dirname(full), { recursive: true });
  const w = spaceOf(dir);
  if (w) recordWrite(w, relative(resolve(dir), full).replace(/\\/g, "/"), full, () => writeFileSync(full, data));
  else writeFileSync(full, data);
}
export function move(dir: string, from: string, to: string) {
  const target = inside(dir, to);
  if (existsSync(target)) throw new Error("Ce nom existe déjà");
  mkdirSync(dirname(target), { recursive: true });
  renameSync(inside(dir, from), target);
  const w = spaceOf(dir);
  if (w) recordMove(w, from, to);
}
export function trash(dir: string, p: string) {
  const bin = join(workspaceRoot, ".corbeille", String(Date.now()));
  mkdirSync(bin, { recursive: true });
  renameSync(inside(dir, p), join(bin, p.split("/").pop()!));
  const w = spaceOf(dir);
  if (w) recordTrash(w, p);
}

export const IMAGE = /\.(png|jpe?g|gif|webp)$/i;
// ---- Tableurs et documents
export interface Sheet { name: string; rows: string[][] }
export function parseCsv(text: string): string[][] {
  const head = text.split("\n")[0] ?? "";
  const sep = head.split(";").length > head.split(",").length ? ";" : ",";
  const rows: string[][] = [[]];
  let cell = "", quoted = false;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i]!;
    if (quoted) { if (ch === '"' && text[i + 1] === '"') { cell += '"'; i++; } else if (ch === '"') quoted = false; else cell += ch; }
    else if (ch === '"') quoted = true;
    else if (ch === sep) { rows.at(-1)!.push(cell); cell = ""; }
    else if (ch === "\n") { rows.at(-1)!.push(cell); cell = ""; rows.push([]); }
    else if (ch !== "\r") cell += ch;
  }
  rows.at(-1)!.push(cell);
  return rows.filter((r, i) => i < rows.length - 1 || r.some(Boolean));
}
const toCsv = (rows: string[][]) => rows.map((r) => r.map((c) => (/[",;\n]/.test(c) ? `"${c.replace(/"/g, '""')}"` : c)).join(",")).join("\n") + "\n";

export async function readTable(full: string): Promise<Sheet[]> {
  if (/\.csv$/i.test(full)) return [{ name: "Feuille 1", rows: parseCsv(readFileSync(full, "utf8").replace(/^﻿/, "")) }];
  const xlsx: any = await import("read-excel-file/node");
  const sheets: any = await xlsx.default(full);
  const rows = (r: any[]) => r.map((l) => l.map((c: any) => (c === null || c === undefined ? "" : c instanceof Date ? c.toISOString().slice(0, 10) : String(c))));
  return sheets[0]?.data ? sheets.map((s: any) => ({ name: s.sheet, rows: rows(s.data) })) : [{ name: "Feuille 1", rows: rows(sheets) }];
}
const NUMBER = /^-?(0|[1-9]\d*)(\.\d+)?$/;
export async function writeTable(dir: string, p: string, sheets: Sheet[]) {
  if (/\.csv$/i.test(p)) return save(dir, p, toCsv(sheets[0]?.rows ?? []));
  const writeXlsx: any = (await import("write-excel-file/node")).default;
  const data = sheets.map((s) => ({ sheet: s.name.replace(/[\\/?*[\]:]/g, " ").slice(0, 31) || "Feuille", data: (s.rows.length ? s.rows : [[""]]).map((r) => r.map((c) => (c === "" ? null : NUMBER.test(c) && c.length < 15 ? { type: Number, value: Number(c) } : { type: String, value: c }))) }));
  keepOriginal(dir, p);
  save(dir, p, await writeXlsx(data).toBuffer());
}
export async function writeDocx(dir: string, p: string, html: string) {
  const toDocx: any = (await import("@turbodocx/html-to-docx")).default;
  const safe = html.replace(/<img\b(?![^>]*\ssrc=["']data:)[^>]*>/gi, ""); // aucune image distante n'est téléchargée
  const out = await toDocx(`<!DOCTYPE html><html><body>${safe}</body></html>`);
  keepOriginal(dir, p);
  save(dir, p, Buffer.isBuffer(out) ? out : Buffer.from(await out.arrayBuffer()));
}
function keepOriginal(dir: string, p: string) {
  const full = inside(dir, p), copy = join(dir, ".originaux", p);
  if (existsSync(full) && !existsSync(copy)) { mkdirSync(dirname(copy), { recursive: true }); cpSync(full, copy); }
}

/** Texte lisible par un agent, y compris PDF, Word et Excel. */
export async function extractText(full: string): Promise<string> {
  if (/\.pdf$/i.test(full)) {
    const { extractText: pdf, getDocumentProxy } = await import("unpdf");
    return (await pdf(await getDocumentProxy(new Uint8Array(readFileSync(full))), { mergePages: true })).text as string;
  }
  if (/\.docx$/i.test(full)) return (await (await import("mammoth")).default.extractRawText({ path: full })).value;
  if (/\.xlsx$/i.test(full)) return (await readTable(full)).map((s) => `## ${s.name}\n${s.rows.map((r) => r.join(" | ")).join("\n")}`).join("\n\n");
  if (IMAGE.test(full)) return "(image : joins-la au message pour que je la voie)";
  const data = readFileSync(full);
  if (data.subarray(0, 4000).includes(0)) return "(fichier binaire, illisible en texte)";
  return data.toString("utf8");
}

const CANVAS = /(\.acrom|\.canvas\.json)$/i;
/** Un dossier = un seul plan : les autres canevas du dossier y deviennent des planches, côte à côte.
    Les fichiers d'origine sont gardés dans `.originaux`. Renvoie le chemin du plan, ou "" s'il n'y en a pas. */
export function gather(dir: string, folder: string): string {
  const base = folder ? inside(dir, folder) : dir, rel = (n: string) => (folder ? `${folder}/${n}` : n);
  const names = readdirSync(base).filter((n) => CANVAS.test(n) && statSync(join(base, n)).isFile()).sort();
  if (names.length < 2) return names[0] ? rel(names[0]) : "";
  const read = (name: string) => {
    const d = JSON.parse(readFileSync(join(base, name), "utf8"));
    const nodes: any[] = d.nodes ?? [];
    // Ancien format : le plan de travail unique devient une planche au nom du fichier.
    if (!d.boards) nodes.unshift({ id: "board", type: "frame", name: name.replace(CANVAS, ""), x: 0, y: 0, w: d.w || 1080, h: d.h || 1080, fill: d.bg || "#ffffff" });
    return { ...d, boards: true, nodes, seen: d.seen ?? [] };
  };
  const main = names.includes("maquette.acrom") ? "maquette.acrom" : "";
  const all = main ? read(main) : { w: 1080, h: 1080, bg: "#ffffff", boards: true, nodes: [] as any[], seen: [] as string[] };
  const merged: string[] = [];
  for (const [k, name] of names.filter((n) => n !== main).entries()) {
    let d: any;
    try { d = read(name); } catch { continue; } // illisible : laissé en place
    const right = Math.max(0, ...all.nodes.map((n: any) => n.x + n.w + 120)), left = Math.min(0, ...d.nodes.map((n: any) => n.x));
    const ids = new Map<string, string>(d.nodes.map((n: any, i: number) => [n.id, `${Date.now().toString(36)}-${k}-${i}`]));
    all.nodes.push(...d.nodes.map((n: any) => ({ ...n, id: ids.get(n.id), x: n.x - left + right, ...(n.link ? { link: ids.get(n.link) } : {}) })));
    all.seen.push(...d.seen);
    merged.push(name);
  }
  writeFileSync(join(base, "maquette.acrom"), JSON.stringify(all, null, 1));
  mkdirSync(join(base, ".originaux"), { recursive: true });
  for (const name of merged) renameSync(join(base, name), join(base, ".originaux", `${Date.now()}-${name}`));
  return rel("maquette.acrom");
}
