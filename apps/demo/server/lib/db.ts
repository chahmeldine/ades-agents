import { DatabaseSync } from "node:sqlite";
import { randomUUID } from "node:crypto";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

export const dataDir = process.env.ACROM_DATA || join(process.cwd(), "data");
export const uid = () => randomUUID().slice(0, 8);
export const now = () => new Date().toISOString();

const SCHEMA = `
create table if not exists projects(id text primary key, name text, path text, brief_md text, created_at text);
create table if not exists spaces(id text primary key, project_id text, type text, name text, root_path text);
create table if not exists agents(id text primary key, project_id text, space_id text, level text, name text);
create table if not exists missions(id text primary key, project_id text, parent_id text, level text, agent_name text, executor text, verifier text,
  rework_count integer default 0, requester text, task text, status text, created_at text, ended_at text, cost_usd real default 0, tokens integer default 0, summary text, hours real default 0);
create table if not exists mission_events(id integer primary key, mission_id text, ts text, event text, by_agent text, reason text);
create table if not exists artifacts(id text primary key, project_id text, space_id text, name text, kind text, content text, mission_id text, status text, validated_at text);
create table if not exists chat(id integer primary key, project_id text, ts text, role text, kind text, text text);
create table if not exists models(id text primary key, method text, created_at text);
create table if not exists connections(tool text primary key, method text, url text, secret_key text, created_at text);
create table if not exists custom_models(id text primary key, data text);
create table if not exists levels(level text primary key, choice text);
create table if not exists mission_usage(id integer primary key, mission_id text, agent text, model text, tokens_in integer default 0, tokens_out integer default 0, tools text, cost_usd real default 0);
create table if not exists audit(id integer primary key, ts text, agent text, keys text, command text, code integer);
`;

let db: DatabaseSync | undefined;
export function useDb(): DatabaseSync {
  if (!db) {
    mkdirSync(dataDir, { recursive: true });
    db = new DatabaseSync(join(dataDir, "acrom.db"));
    db.exec(SCHEMA);
  }
  return db;
}
export const all = <T = any>(sql: string, ...p: any[]) => useDb().prepare(sql).all(...p) as T[];
export const one = <T = any>(sql: string, ...p: any[]) => useDb().prepare(sql).get(...p) as T | undefined;
export const run = (sql: string, ...p: any[]) => void useDb().prepare(sql).run(...p);

export function createMission(m: { projectId: string; parentId?: string; level: string; agent: string; requester: string; task: string; verifier?: string }) {
  const id = uid();
  run("insert into missions(id,project_id,parent_id,level,agent_name,executor,verifier,requester,task,status,created_at) values(?,?,?,?,?,?,?,?,?,?,?)",
    id, m.projectId, m.parentId ?? null, m.level, m.agent, m.agent, m.verifier ?? null, m.requester, m.task, "doing", now());
  missionEvent(id, "created", m.requester);
  return id;
}
export const missionEvent = (id: string, event: string, by: string, reason?: string) =>
  run("insert into mission_events(mission_id,ts,event,by_agent,reason) values(?,?,?,?,?)", id, now(), event, by, reason ?? null);
export function setMission(id: string, patch: Record<string, string | number | null>) {
  const keys = Object.keys(patch); // noms de colonnes fixés par le code, jamais par l'utilisateur
  run(`update missions set ${keys.map((k) => `${k}=?`).join(",")} where id=?`, ...keys.map((k) => patch[k]), id);
}
/** Ajoute le coût d'un agent à sa mission : total, puis une ligne par agent (modèle, jetons lus et écrits, outils). */
export function addCost(id: string, r: { costUsd: number; tokens: number; input?: number; output?: number; model?: string; tools?: Record<string, number> }, agent?: string) {
  run("update missions set cost_usd=cost_usd+?, tokens=tokens+? where id=?", r.costUsd, r.tokens, id);
  if (agent) run("insert into mission_usage(mission_id,agent,model,tokens_in,tokens_out,tools,cost_usd) values(?,?,?,?,?,?,?)", id, agent, r.model ?? null, r.input ?? 0, r.output ?? 0, JSON.stringify(r.tools ?? {}), r.costUsd);
}
export const say = (projectId: string, role: string, text: string, kind = "message") =>
  run("insert into chat(project_id,ts,role,kind,text) values(?,?,?,?,?)", projectId, now(), role, kind, text);

export const levelChoice = (level: string) => { const r = one<{ choice: string }>("select choice from levels where level=?", level); return r ? JSON.parse(r.choice) : null; };
export const levelChoices = () => Object.fromEntries(all<{ level: string; choice: string }>("select * from levels").map((r) => [r.level, JSON.parse(r.choice)]));
