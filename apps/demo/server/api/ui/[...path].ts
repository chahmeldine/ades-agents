// Fichiers des Spaces et conversations avec TWO / THREE.
import { createReadStream, statSync } from "node:fs";
import { z } from "zod";
import { all } from "../../lib/db";
import { busy, chatKey, start } from "../../lib/chat";
import { fillBrief } from "../../lib/brief";
import { importProject, readProjects, saveProjects, scanProject } from "../../lib/importer";
import { ensureSpace, extractText, freePath, gather, IGNORED, inside, list, move, readTable, save, savedSpecs, spaceDir, trash, workspaceRoot, writeDocx, writeTable } from "../../lib/files";
import { exec, state, stop } from "../../lib/shell";
import { createProject, oneReply } from "../../lib/create";
import { checkAccess, publish } from "../../lib/publish";
import { busy as working, chatKey as keyOf } from "../../lib/chat";
import { addCost, createMission, now as stamp, say, setMission } from "../../lib/db";
import { demand } from "../../lib/chat";
import { MODEL_ID, picked } from "../../lib/llm";
import { unzipInto } from "../../lib/unzip";
import { merge } from "../../../proto/merge";
import * as chatgpt from "../../lib/chatgpt";
import * as A from "../../lib/artefacts";

const TYPES: Record<string, string> = { png: "image/png", jpg: "image/jpeg", jpeg: "image/jpeg", gif: "image/gif", webp: "image/webp", svg: "image/svg+xml", pdf: "application/pdf" };
const WEB: Record<string, string> = { ...TYPES, html: "text/html; charset=utf-8", css: "text/css; charset=utf-8", js: "text/javascript; charset=utf-8", mjs: "text/javascript; charset=utf-8", json: "application/json", woff2: "font/woff2", ico: "image/x-icon" };

export default defineEventHandler(async (event) => {
  const method = getMethod(event), origin = getHeader(event, "origin"), host = getHeader(event, "host") ?? "";
  if (!/^(localhost|127\.0\.0\.1)(:\d+)?$/.test(host) || (method !== "GET" && origin && new URL(origin).host !== host)) throw createError({ statusCode: 403 });
  const what = event.context.params?.path ?? "";
  const q = getQuery(event);
  const guard = async <T>(f: () => T | Promise<T>) => { try { return await f(); } catch (e: any) { throw createError({ statusCode: e.statusCode ?? 400, message: e.message }); } };
  const body = async <T>(s: z.ZodType<T>) => {
    const r = s.safeParse(await readBody(event));
    if (!r.success) throw createError({ statusCode: 400, statusMessage: "Requête invalide" });
    return r.data;
  };
  const at = () => spaceDir(String(q.project ?? ""), String(q.space ?? ""));

  if (what === "projects" && method === "GET") return guard(() => readProjects());
  if (what === "projects" && method === "POST") return guard(async () => saveProjects(await body(z.record(z.string(), z.any()))));
  // Auto-hébergé : état partagé entre les membres d'une équipe, et connexion de l'abonnement ChatGPT.
  if (process.env.ACROM_GATE) {
    if (what === "sync" && method === "GET") return guard(() => readProjects());
    if (what === "sync" && method === "POST") return guard(async () => {
      const d = await body(z.object({ base: z.record(z.string(), z.any()), mine: z.record(z.string(), z.any()) }));
      const merged = merge(d.base, d.mine, readProjects());
      saveProjects(merged);
      return merged;
    });
    if (what === "chatgpt" && method === "GET") return chatgpt.status();
    if (what === "chatgpt" && method === "POST") return guard(async () => ((await body(z.object({ action: z.enum(["start", "logout"]) }))).action === "start" ? chatgpt.start() : chatgpt.logout()));
  }
  if (what === "brief" && method === "POST") return guard(async () => { const b = await body(z.object({ id: z.string().max(40), since: z.string().max(60) })); return fillBrief(b.id, b.since); });
  if (what === "import-scan" && method === "POST") return guard(async () => scanProject((await body(z.object({ path: z.string().min(3).max(300) }))).path));
  if (what === "import" && method === "POST") return guard(async () => importProject(await body(z.object({ id: z.string().max(40), name: z.string().min(1).max(60), path: z.string().min(3).max(300), answers: z.array(z.string().max(4000)).max(20) }))));
  const chosen = { model: z.string().regex(MODEL_ID).optional(), modelName: z.string().max(80).optional() };
  if (what === "one" && method === "POST") return guard(async () => { const d = await body(z.object({ messages: z.array(z.object({ me: z.boolean(), text: z.string().max(8000) })).max(40), ...chosen })); return { reply: await oneReply(d.messages, picked(d.model, d.modelName)) }; });
  if (what === "create" && method === "POST") return guard(async () => { const d = await body(z.object({ id: z.string().regex(/^[A-Za-z0-9_-]{1,40}$/), name: z.string().min(1).max(60), conversation: z.array(z.string().max(8000)).max(40), ...chosen })); return createProject(d, picked(d.model, d.modelName)); });
  // Historique : toutes les missions réelles des agents.
  if (what === "missions" && method === "GET") return guard(() => all("select id,project_id,level,agent_name,executor,requester,task,status,created_at,ended_at,cost_usd,hours from missions order by created_at desc limit 300").map((m: any) => ({ ...m, task: demand(m.task), usage: all("select agent,model,tokens_in,tokens_out,tools,cost_usd from mission_usage where mission_id=? order by id", m.id).map((u: any) => ({ ...u, tools: JSON.parse(u.tools || "{}") })), files: all("select reason from mission_events where mission_id=? and event in ('wrote','read') order by id", m.id).map((e: any) => { try { return JSON.parse(e.reason); } catch { return { path: e.reason }; } }) })));
  if (what === "access" && method === "GET") return guard(() => checkAccess());
  // Mise en ligne : seulement sur demande de l'humain, depuis cette page.
  if (what === "publish" && method === "POST") return guard(async () => {
    if (!origin || new URL(origin).host !== host) throw createError({ statusCode: 403 });
    const d = await body(z.object({ project: z.string().regex(/^[A-Za-z0-9_~-]{1,40}$/), projectName: z.string().min(1).max(60), text: z.string().max(2000), space: z.string().max(40).optional(), spaceName: z.string().max(80).optional() }));
    // Depuis le Space Coding, c'est son THREE qui publie ; depuis le projet, TWO.
    const key = keyOf(d.project, d.space || ""), two = d.space ? `THREE-${d.spaceName || d.space}` : `TWO-${d.projectName}`;
    const mission = createMission({ projectId: d.project, level: d.space ? "three" : "two", agent: two, requester: "Toi", task: `Publier : ${d.text.slice(0, 150)}`, verifier: "Toi" });
    if (working.has(key)) throw new Error("TWO travaille déjà");
    say(key, "Toi", d.text); working.add(key);
    try {
      say(key, two, "Je publie : code sur GitHub, site sur Vercel, API sur Render. Les clés restent dans Infisical : Acrom s'en sert sans me les montrer.", "event");
      const steps = await publish(d.project, d.projectName);
      setMission(mission, { status: steps.every((s) => s.ok) ? "done" : "blocked", ended_at: stamp(), summary: steps.map((s) => `${s.ok ? "✓" : "✗"} ${s.name} : ${s.detail}`).join(" · ").slice(0, 600) });
      say(key, two, steps.map((s) => `${s.ok ? "✓" : "✗"} ${s.name} : ${s.detail}${s.url ? `\n   ${s.url}` : ""}`).join("\n") + (steps.some((s) => s.ok && s.url) ? "\n\nLes adresses sont dans Liens." : ""));
      return { steps };
    } finally { working.delete(key); }
  });
  if (what === "files" && method === "GET") return guard(() => list(at()));
  // Crée ou renomme le dossier du Space et met à jour son SPACE.md.
  if (what === "space" && method === "POST") return guard(async () => {
    const d = await body(z.object({ project: z.string(), projectName: z.string().max(60), space: z.string(), spaceName: z.string().max(80), type: z.string().max(30), specs: z.string().max(6000), fields: z.record(z.string(), z.string().max(3000)).nullable().optional(), brief: z.string().max(2000).optional(), spaces: z.array(z.object({ name: z.string().max(80), type: z.string().max(30) })).max(40).optional(), agents: z.array(z.object({ name: z.string().max(80), space: z.string().max(80), role: z.string().max(400) })).max(60).optional() }));
    const folder = ensureSpace(d);
    return { folder, root: workspaceRoot, specs: savedSpecs(folder) };
  });
  // Aperçu d'un site statique du Space, toujours dans un bac à sable (origine séparée de l'application).
  if (what.startsWith("preview/") && method === "GET") return guard(() => {
    const [, project, space, ...rest] = what.split("/").map(decodeURIComponent);
    const full = inside(spaceDir(project!, space!), rest.join("/") || "index.html");
    if (!statSync(full).isFile()) throw new Error("Pas un fichier");
    setHeader(event, "content-type", WEB[full.split(".").pop()!.toLowerCase()] ?? "text/plain; charset=utf-8");
    setHeader(event, "content-security-policy", "sandbox allow-scripts allow-forms allow-modals");
    setHeader(event, "x-content-type-options", "nosniff");
    setHeader(event, "cache-control", "no-store");
    return sendStream(event, createReadStream(full));
  });
  // Terminal : réservé à l'humain, depuis cette page. Origine exacte et en-tête propre à Acrom exigés.
  if (what === "term") return guard(async () => {
    const key = `${q.project}|${q.space}`, root = at();
    if (method === "POST") {
      if (!origin || new URL(origin).host !== host || getHeader(event, "x-acrom") !== "terminal") throw createError({ statusCode: 403 });
      const d = await body(z.object({ command: z.string().max(2000).optional(), stop: z.boolean().optional() }));
      if (d.stop) stop(key); else if (d.command?.trim()) exec(key, root, d.command);
    }
    return state(key, root);
  });
  if (what === "table" && method === "GET") return guard(async () => ({ sheets: await readTable(inside(at(), String(q.path ?? ""))) }));
  if (what === "table" && method === "POST") return guard(async () => {
    const d = await body(z.object({ path: z.string().max(300), fresh: z.boolean().optional(), sheets: z.array(z.object({ name: z.string().max(60), rows: z.array(z.array(z.string().max(5000)).max(200)).max(5000) })).max(30) }));
    const dir = at(), path = d.fresh ? freePath(dir, d.path) : d.path;
    await writeTable(dir, path, d.sheets);
    return { path };
  });
  if (what === "docx" && method === "POST") return guard(async () => {
    const d = await body(z.object({ path: z.string().max(300), fresh: z.boolean().optional(), html: z.string().max(5_000_000) }));
    const dir = at(), path = d.fresh ? freePath(dir, d.path) : d.path;
    await writeDocx(dir, path, d.html);
    return { path };
  });
  if (what === "raw" && method === "GET") return guard(() => {
    const full = inside(at(), String(q.path ?? ""));
    if (!statSync(full).isFile()) throw new Error("Pas un fichier");
    // Un fichier importé ne doit jamais s'exécuter dans l'application : type sûr et bac à sable.
    const ext = full.split(".").pop()!.toLowerCase();
    setHeader(event, "content-type", TYPES[ext] ?? "text/plain; charset=utf-8");
    setHeader(event, "x-content-type-options", "nosniff");
    if (ext !== "pdf") setHeader(event, "content-security-policy", "sandbox");
    setHeader(event, "cache-control", "no-store");
    return sendStream(event, createReadStream(full));
  });
  if (what === "text" && method === "GET") return guard(async () => ({ text: (await extractText(inside(at(), String(q.path ?? "")))).slice(0, 200000) }));
  if (what === "html" && method === "GET") return guard(async () => ({ html: (await (await import("mammoth")).default.convertToHtml({ path: inside(at(), String(q.path ?? "")) })).value }));
  if (what === "upload" && method === "POST") return guard(async () => {
    const parts = (await readMultipartFormData(event)) ?? [], dir = at(), folder = String(q.dir ?? "");
    const added: string[] = [];
    // Import d'un dossier : les chemins relatifs sont transmis à part ; secrets et dépendances sont laissés de côté.
    const paths: string[] = JSON.parse(parts.find((p) => p.name === "paths")?.data.toString("utf8") ?? "[]");
    let skipped = 0, n = -1;
    for (const p of parts) {
      if (!p.filename) continue;
      n++;
      if (q.unzip && /\.zip$/i.test(p.filename)) {
        if (p.data.length > 100_000_000) { skipped++; continue; }
        const z = unzipInto(dir, p.filename, p.data);
        skipped += z.skipped;
        if (z.files) added.push(z.root);
        continue;
      }
      const name = (paths[n] || p.filename).split(/[\\/]/).filter((s) => s && s !== "..").map((s) => s.replace(/[:*?"<>|]/g, "_")).join("/");
      const wanted = folder ? `${folder}/${name}` : name;
      // Un fichier de design (Adobe XD, export Figma) pèse souvent bien plus qu'un document.
      if (IGNORED.test(wanted) || p.data.length > (/\.(xd|figacrom)$/i.test(wanted) ? 400_000_000 : 25_000_000)) { skipped++; continue; }
      const path = freePath(dir, wanted);
      save(dir, path, p.data);
      added.push(path);
    }
    return { added, skipped };
  });
  if (what === "write" && method === "POST") return guard(async () => {
    const d = await body(z.object({ path: z.string().max(300), content: z.string().max(40_000_000), fresh: z.boolean().optional(), base64: z.boolean().optional() }));
    const dir = at(), path = d.fresh ? freePath(dir, d.path) : d.path;
    save(dir, path, d.base64 ? Buffer.from(d.content, "base64") : d.content);
    return { path };
  });
  // L'artefact d'un fichier : statut, versions, facts, liens.
  if (what === "artefact" && method === "GET") return guard(() => {
    const w = { project: String(q.project ?? ""), space: String(q.space ?? "") }, dir = at(), path = String(q.path ?? "");
    const a = A.adopt(w, path, inside(dir, path));
    if (!a) return null;
    const named = (l: A.LinkRow) => { const t = A.byId(l.target); return { id: l.id, mode: l.mode, version: l.version, space: t?.space ?? "", path: t?.path ?? "", from: l.space }; };
    const others = all<{ id: string; space: string; path: string }>("select id,space,path from artefacts where project=? and space<>? and deleted=0 and version>0 order by space,path limit 500", w.project, w.space);
    return { ...a, stable: a.stable_version === a.version, versions: A.versions(a.id), facts: A.facts(a.id), links: A.linksFrom(w).map(named), usedBy: A.usedBy(a.id).map(named), others };
  });
  // Valider, restaurer, fixer un fact, relier : gestes de la personne, depuis cette page seulement.
  if (what === "artefact" && method === "POST") return guard(async () => {
    if (!origin || new URL(origin).host !== host) throw createError({ statusCode: 403 });
    const d = await body(z.object({ path: z.string().max(300), action: z.enum(["stable", "restore", "fact", "unfact", "link", "unlink"]), version: z.number().int().optional(), name: z.string().max(80).optional(), value: z.string().max(4000).optional(), target: z.string().max(60).optional(), mode: z.enum(["vivant", "figé"]).optional() }));
    const w = { project: String(q.project ?? ""), space: String(q.space ?? "") }, dir = at(), full = inside(dir, d.path);
    const a = A.adopt(w, d.path, full);
    if (!a) throw new Error("Fichier introuvable");
    A.recordWrite(w, d.path, full, () => {}); // ce qui est validé est ce qui est sur le disque
    if (d.action === "stable") A.promote(a.id);
    if (d.action === "restore") A.as({ author: "Toi (restauration)" }, () => save(dir, d.path, A.contentOf(a.id, d.version ?? 0)));
    if (d.action === "fact") A.setFact(a.id, d.name ?? "", d.value ?? "");
    if (d.action === "unfact") A.removeFact(a.id, d.name ?? "");
    if (d.action === "link") A.link(w, d.target ?? "", d.mode ?? "vivant");
    if (d.action === "unlink") A.unlink(w, d.target ?? "");
    return { ok: true };
  });
  if (what === "gather" && method === "POST") return guard(async () => ({ path: gather(at(), (await body(z.object({ folder: z.string().max(300) }))).folder) }));
  if (what === "mkdir" && method === "POST") return guard(async () => {
    const d = await body(z.object({ path: z.string().max(300) }));
    const { mkdirSync } = await import("node:fs");
    const dir = at(), path = freePath(dir, d.path);
    mkdirSync(inside(dir, path), { recursive: true });
    return { path };
  });
  if (what === "move" && method === "POST") return guard(async () => { const d = await body(z.object({ from: z.string().max(300), to: z.string().max(300) })); move(at(), d.from, d.to); return { ok: true }; });
  if (what === "trash" && method === "POST") return guard(async () => { trash(at(), (await body(z.object({ path: z.string().max(300) }))).path); return { ok: true }; });

  if (what === "chat" && method === "GET") {
    const key = chatKey(String(q.project ?? ""), String(q.space ?? ""));
    return { busy: busy.has(key), messages: all("select id,role,kind,text from chat where project_id=? order by id", key) };
  }
  if (what === "chat" && method === "POST") {
    const d = await body(z.object({
      project: z.string().regex(/^[A-Za-z0-9_~-]{1,40}$/), projectName: z.string().max(60), space: z.string().max(40),
      spaces: z.array(z.object({ key: z.string().max(40), name: z.string().max(60), type: z.string().max(30), specs: z.string().max(6000), agent: z.string().max(80).optional() })).max(60),
      text: z.string().min(1).max(8000), files: z.array(z.string().max(300)).max(10), folder: z.string().max(300).optional(), ...chosen,
    }));
    return guard(async () => { const { model, modelName, ...rest } = d; await start({ ...rest, model: picked(model, modelName) }); return { ok: true }; });
  }
  throw createError({ statusCode: 404 });
});
