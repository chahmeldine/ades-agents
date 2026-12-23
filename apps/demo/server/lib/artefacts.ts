// Artefacts et facts (architecture, chapitre 3).
// Tout fichier d'un Space est un artefact : un ID stable posé sur le fichier, des versions immuables,
// un statut « en-cours » ou « stable ». Un fact est une valeur nommée à l'intérieur d'un artefact.
import { AsyncLocalStorage } from "node:async_hooks";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { all, dataDir, now, one, run, uid, useDb } from "./db";

const SCHEMA = `
create table if not exists artefacts(id text primary key, project text, space text, path text, type text, version integer default 0, stable_version integer, mission_id text, deleted integer default 0, created_at text);
create unique index if not exists artefacts_path on artefacts(project, space, path) where deleted=0;
create table if not exists artefact_versions(artefact_id text, version integer, hash text, author text, mission_id text, ts text, primary key(artefact_id, version));
create table if not exists facts(artefact_id text, name text, value text, author text, human integer default 0, ts text, primary key(artefact_id, name));
create table if not exists fact_history(id integer primary key, artefact_id text, name text, value text, author text, ts text);
create table if not exists links(id text primary key, project text, space text, target text, fact text, mode text, version integer, author text, ts text);
`;
let ready: unknown;
const db = () => { const d = useDb(); if (ready !== d) { d.exec(SCHEMA); ready = d; } return d; };

/** Qui écrit en ce moment. Sans contexte d'agent, c'est la personne. */
interface Actor { author: string; mission?: string }
const actor = new AsyncLocalStorage<Actor>();
export const as = <T>(a: Actor, f: () => T) => actor.run(a, f);
const who = (): Actor => actor.getStore() ?? { author: "Toi" };
export const HUMAN = "Toi";

export interface Artefact { id: string; project: string; space: string; path: string; type: string; version: number; stable_version: number | null; mission_id: string | null; created_at: string }
type Where = { project: string; space: string };

const TYPES: [RegExp, string][] = [
  [/\.(acrom|canvas\.json)$/i, "maquette"], [/\.(md|docx|txt|pdf)$/i, "document"], [/\.(csv|xlsx|json)$/i, "dataset"],
  [/\.(png|jpe?g|gif|webp|svg)$/i, "visuel"], [/\.(ts|tsx|js|jsx|mjs|vue|html|css|py|sh)$/i, "code"],
];
export const typeOf = (path: string) => TYPES.find(([re]) => re.test(path))?.[1] ?? "fichier";
const tracked = (path: string) => path !== "SPACE.md" && !/(^|\/)\./.test(path);

const store = () => join(dataDir, "versions");
function keep(data: Buffer) {
  const hash = createHash("sha256").update(data).digest("hex"), file = join(store(), hash);
  if (!existsSync(file)) { mkdirSync(store(), { recursive: true }); writeFileSync(file, data); }
  return hash;
}

export function find(w: Where, path: string) {
  db();
  return one<Artefact>("select * from artefacts where project=? and space=? and path=? and deleted=0", w.project, w.space, path);
}
export const byId = (id: string) => (db(), one<Artefact>("select * from artefacts where id=? and deleted=0", id));
export const inSpace = (w: Where) => (db(), all<Artefact>("select * from artefacts where project=? and space=? and deleted=0 order by path", w.project, w.space));

// Une personne qui tape enregistre toutes les secondes : ses frappes rapprochées font une seule version.
const MERGE_MS = 120_000;
function addVersion(a: Artefact, data: Buffer, by: Actor) {
  const hash = keep(data);
  const last = one<{ version: number; hash: string; author: string; ts: string }>("select * from artefact_versions where artefact_id=? order by version desc limit 1", a.id);
  if (last?.hash === hash) return;
  const pinned = last && (last.version === a.stable_version || last.version === 1 || one("select 1 from links where target=? and version=?", a.id, last.version));
  if (last && !pinned && by.author === HUMAN && last.author === HUMAN && Date.now() - Date.parse(last.ts) < MERGE_MS) {
    return run("update artefact_versions set hash=?, ts=? where artefact_id=? and version=?", hash, now(), a.id, last.version);
  }
  const v = (last?.version ?? 0) + 1;
  run("insert into artefact_versions values(?,?,?,?,?,?)", a.id, v, hash, by.author, by.mission ?? null, now());
  run("update artefacts set version=?, mission_id=coalesce(?, mission_id) where id=?", v, by.mission ?? null, a.id);
}
function register(w: Where, path: string): Artefact {
  const id = `art_${uid()}`;
  run("insert into artefacts(id,project,space,path,type,created_at) values(?,?,?,?,?,?)", id, w.project, w.space, path, typeOf(path), now());
  return byId(id)!;
}

/** À appeler autour de toute écriture : l'état d'avant est gardé s'il ne l'était pas, puis celui d'après. */
export function recordWrite(w: Where, path: string, full: string, write: () => void) {
  if (!tracked(path)) return write();
  db();
  let a = find(w, path);
  if (existsSync(full)) {
    a ??= register(w, path);
    addVersion(a, readFileSync(full), { author: a.version ? "Hors Acrom" : HUMAN });
  }
  write();
  a = find(w, path) ?? register(w, path);
  addVersion(a, readFileSync(full), who());
}
export function recordMove(w: Where, from: string, to: string) {
  db();
  // Renommer ne change pas l'ID : les liens tiennent. Un dossier emporte ses fichiers.
  for (const a of inSpace(w)) if (a.path === from || a.path.startsWith(`${from}/`)) run("update artefacts set path=?, type=? where id=?", to + a.path.slice(from.length), typeOf(to + a.path.slice(from.length)), a.id);
}
export function recordTrash(w: Where, path: string) {
  db();
  for (const a of inSpace(w)) if (a.path === path || a.path.startsWith(`${path}/`)) run("update artefacts set deleted=1 where id=?", a.id);
}

export function versions(id: string) {
  db();
  return all<{ version: number; author: string; mission_id: string | null; ts: string }>("select version,author,mission_id,ts from artefact_versions where artefact_id=? order by version desc", id);
}
export function contentOf(id: string, version: number): Buffer {
  db();
  const v = one<{ hash: string }>("select hash from artefact_versions where artefact_id=? and version=?", id, version);
  if (!v) throw new Error("Version inconnue");
  return readFileSync(join(store(), v.hash));
}

/** Passage en « stable » : réservé à la personne. Les missions dont tout est validé sont terminées. */
export function promote(id: string) {
  const a = byId(id);
  if (!a || !a.version) throw new Error("Artefact inconnu");
  run("update artefacts set stable_version=version where id=?", id);
  if (!a.mission_id) return;
  run("insert into mission_events(mission_id,ts,event,by_agent,reason) values(?,?,?,?,?)", a.mission_id, now(), "promoted_to_stable", HUMAN, JSON.stringify({ artefact: id, version: a.version }));
  if (!one("select 1 from artefacts where mission_id=? and deleted=0 and (stable_version is null or stable_version<>version)", a.mission_id)) {
    run("update missions set status='done', ended_at=coalesce(ended_at, ?) where id=? and status='waiting'", now(), a.mission_id);
  }
}

// ---- facts
const NAME = /^[\p{L}\p{N}_.-]{1,80}$/u;
export function facts(id: string) {
  db();
  return all<{ name: string; value: string; author: string; human: number; ts: string }>("select name,value,author,human,ts from facts where artefact_id=? order by name", id);
}
export function setFact(id: string, name: string, value: string) {
  if (!byId(id)) throw new Error("Artefact inconnu");
  if (!NAME.test(name)) throw new Error("Nom de fact invalide : lettres, chiffres, « _ », « . », « - »");
  const by = who(), human = by.author === HUMAN;
  const old = one<{ value: string; human: number }>("select value,human from facts where artefact_id=? and name=?", id, name);
  if (old?.value === value) return;
  if (old?.human && !human) throw new Error(`« ${name} » a été fixé à la main (« ${old.value} »). Ne le change pas : demande d'abord à l'utilisateur.`);
  run("insert into facts values(?,?,?,?,?,?) on conflict(artefact_id,name) do update set value=excluded.value, author=excluded.author, human=excluded.human, ts=excluded.ts", id, name, value, by.author, human ? 1 : 0, now());
  run("insert into fact_history(artefact_id,name,value,author,ts) values(?,?,?,?,?)", id, name, value, by.author, now());
}
export function removeFact(id: string, name: string) {
  db();
  run("delete from facts where artefact_id=? and name=?", id, name);
}

// ---- liens : un pointeur vers un ID, jamais une copie
export function link(w: Where, target: string, mode: "vivant" | "figé", fact?: string) {
  const a = byId(target);
  if (!a || a.project !== w.project) throw new Error("Artefact inconnu dans ce projet");
  if (fact && !one("select 1 from facts where artefact_id=? and name=?", target, fact)) throw new Error("Fact inconnu");
  const old = one<{ id: string }>("select id from links where project=? and space=? and target=? and coalesce(fact,'')=?", w.project, w.space, target, fact ?? "");
  if (old) { run("update links set mode=?, version=? where id=?", mode, mode === "figé" ? (a.stable_version ?? a.version) : null, old.id); return old.id; }
  const id = `lien_${uid()}`;
  run("insert into links values(?,?,?,?,?,?,?,?,?)", id, w.project, w.space, target, fact ?? null, mode, mode === "figé" ? (a.stable_version ?? a.version) : null, who().author, now());
  return id;
}
export function unlink(w: Where, id: string) {
  db();
  run("delete from links where id=? and project=? and space=?", id, w.project, w.space);
}
export interface LinkRow { id: string; target: string; fact: string | null; mode: string; version: number | null; space: string }
export const linksFrom = (w: Where) => (db(), all<LinkRow>("select * from links where project=? and space=?", w.project, w.space));
export const usedBy = (id: string) => (db(), all<LinkRow>("select * from links where target=?", id));

/** Version servie aux autres Spaces : la stable si elle existe, sinon le brouillon, signalé. */
export function published(a: Artefact) {
  return a.stable_version ? { version: a.stable_version, stable: true } : { version: a.version, stable: false };
}

/** Un fichier arrivé sans passer par là (projet généré, ancien dossier) devient un artefact dès qu'on en a besoin. */
export function adopt(w: Where, path: string, full: string): Artefact | undefined {
  db();
  if (!tracked(path) || !existsSync(full)) return find(w, path);
  const a = find(w, path) ?? register(w, path);
  if (!a.version) addVersion(a, readFileSync(full), { author: HUMAN });
  return find(w, path);
}
