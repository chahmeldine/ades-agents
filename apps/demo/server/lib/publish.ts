// Mise en ligne d'un projet, demandée par l'humain dans la conversation avec TWO.
// Le serveur agit comme courtier : il lit les secrets dans Infisical et les utilise ; aucune valeur
// ne passe par un agent, la base, le journal ou le navigateur.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { list, spaceDir } from "./files";
import { mask, serverSecret } from "./vault";
import { now, run } from "./db";

const slug = (s: string) => s.normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "").slice(0, 40) || "projet";
const audit = (keys: string, command: string, code: number) => run("insert into audit(ts,agent,keys,command,code) values(?,?,?,?,?)", now(), "Toi", keys, command, code);

async function json(url: string, init: RequestInit & { token: string }) {
  const r = await fetch(url, { ...init, headers: { authorization: `Bearer ${init.token}`, "content-type": "application/json", accept: url.includes("api.github.com") ? "application/vnd.github+json" : "application/json", "user-agent": "acrom", ...(init.headers || {}) } });
  const body: any = await r.json().catch(() => ({}));
  return { ok: r.ok, status: r.status, body };
}

export interface Step { name: string; ok: boolean; url?: string; kind: string; detail: string }

async function github(dir: string, name: string): Promise<Step & { repo?: string }> {
  const token = await serverSecret("GITHUB_TOKEN"), owner = await serverSecret("GITHUB_OWNER");
  const me = await json("https://api.github.com/user", { token });
  const create = await json(me.body.login === owner ? "https://api.github.com/user/repos" : `https://api.github.com/orgs/${owner}/repos`, { method: "POST", token, body: JSON.stringify({ name, private: true, description: "Créé par Acrom" }) });
  if (!create.ok && create.status !== 422) return { name: "GitHub", ok: false, kind: "code", detail: `création du dépôt refusée (${create.status})` };
  const git = (...args: string[]) => execFileSync("git", ["-C", dir, "-c", "user.name=Acrom", "-c", "user.email=acrom@localhost", ...args], {
    env: { ...process.env, GIT_TERMINAL_PROMPT: "0", GIT_CONFIG_COUNT: "1", GIT_CONFIG_KEY_0: "http.https://github.com/.extraheader", GIT_CONFIG_VALUE_0: `AUTHORIZATION: basic ${Buffer.from(`x-access-token:${token}`).toString("base64")}` },
    stdio: "pipe",
  }).toString();
  try {
    if (!existsSync(join(dir, ".git"))) git("init", "-q", "-b", "main");
    git("add", "-A");
    try { git("commit", "-q", "-m", "Publication par Acrom"); } catch { /* rien à valider */ }
    git("push", "-q", "-f", `https://github.com/${owner}/${name}.git`, "HEAD:main");
    audit("GITHUB_TOKEN", `git push ${owner}/${name}`, 0);
    return { name: "GitHub", ok: true, url: `https://github.com/${owner}/${name}`, kind: "code", detail: "code poussé sur main", repo: `${owner}/${name}` };
  } catch (e: any) {
    audit("GITHUB_TOKEN", `git push ${owner}/${name}`, 1);
    return { name: "GitHub", ok: false, kind: "code", detail: mask(String(e.stderr || e.message), { GITHUB_TOKEN: token }).slice(0, 300) };
  }
}

async function vercel(dir: string, name: string): Promise<Step> {
  const token = await serverSecret("VERCEL_API_TOKEN");
  const teams = await json("https://api.vercel.com/v2/teams", { token });
  const team = teams.body.teams?.[0]?.id, q = team ? `?teamId=${team}` : "";
  const files = list(dir).filter((e) => !e.folder && !/^(api\/|SPACE\.md$|\.git)/.test(e.path)).map((e) => ({ file: e.path, data: readFileSync(join(dir, e.path), "utf8") }));
  const d = await json(`https://api.vercel.com/v13/deployments${q}${q ? "&" : "?"}skipAutoDetectionConfirmation=1`, { method: "POST", token, body: JSON.stringify({ name, files, target: "production", projectSettings: { framework: null } }) });
  audit("VERCEL_API_TOKEN", `vercel deploy ${name}`, d.ok ? 0 : 1);
  if (!d.ok) return { name: "Vercel", ok: false, kind: "site", detail: d.body.error?.message ?? `refusé (${d.status})` };
  let state = d.body.readyState, alias: string[] = d.body.alias ?? [];
  for (let i = 0; i < 30 && state !== "READY" && state !== "ERROR"; i++) {
    await new Promise((r) => setTimeout(r, 3000));
    const s = await json(`https://api.vercel.com/v13/deployments/${d.body.id}${q}`, { token });
    state = s.body.readyState; alias = s.body.alias ?? alias;
  }
  // L'adresse courte est publique ; celle qui porte le nom de l'équipe est protégée par une connexion Vercel.
  const host = alias.find((a) => a === `${name}.vercel.app`) ?? alias.find((a) => a.endsWith(".vercel.app") && !a.includes("-projects")) ?? alias.find((a) => a.endsWith(".vercel.app")) ?? d.body.url;
  // Les domaines du projet donnent l'adresse publique (celle de l'équipe exige une connexion Vercel).
  const doms = await json(`https://api.vercel.com/v9/projects/${name}/domains${q}`, { token });
  const pub = (doms.body.domains ?? []).map((x: any) => x.name).find((x: string) => !x.includes("-projects")) ?? host;
  return { name: "Site (Vercel)", ok: state === "READY", url: `https://${pub}`, kind: "site", detail: state === "READY" ? "en ligne" : `état : ${state}` };
}

async function render(name: string, repo?: string): Promise<Step> {
  if (!repo) return { name: "API (Render)", ok: false, kind: "mon", detail: "il faut d'abord le dépôt GitHub" };
  const token = await serverSecret("RENDER_API_KEY"), ownerId = await serverSecret("RENDER_OWNER_ID");
  const found = await json(`https://api.render.com/v1/services?name=${encodeURIComponent(name + "-api")}&limit=1`, { token });
  let svc = found.body?.[0]?.service;
  if (!svc) {
    const r = await json("https://api.render.com/v1/services", { method: "POST", token, body: JSON.stringify({
      type: "web_service", name: `${name}-api`, ownerId, repo: `https://github.com/${repo}`, branch: "main", rootDir: "api", autoDeploy: "yes",
      serviceDetails: { runtime: "node", plan: "free", region: "frankfurt", envSpecificDetails: { buildCommand: "npm install", startCommand: "node server.js" } },
    }) });
    audit("RENDER_API_KEY", `render create ${name}-api`, r.ok ? 0 : 1);
    if (!r.ok) return { name: "API (Render)", ok: false, kind: "mon", detail: r.body.message ?? `refusé (${r.status})` };
    svc = r.body.service;
  } else {
    const r = await json(`https://api.render.com/v1/services/${svc.id}/deploys`, { method: "POST", token, body: "{}" });
    audit("RENDER_API_KEY", `render deploy ${name}-api`, r.ok ? 0 : 1);
  }
  return { name: "API (Render)", ok: true, url: svc.serviceDetails?.url ?? `https://${name}-api.onrender.com`, kind: "mon", detail: "déploiement lancé (2 à 5 minutes)" };
}

export async function publish(project: string, projectName: string) {
  const dir = spaceDir(project, "coding"), name = slug(projectName);
  if (!existsSync(dir)) throw new Error("Ce projet n'a pas d'Application web");
  const steps: Step[] = [];
  const gh = await github(dir, name).catch((e) => ({ name: "GitHub", ok: false, kind: "code", detail: e.message }) as Step & { repo?: string });
  steps.push(gh);
  steps.push(await vercel(dir, name).catch((e) => ({ name: "Site (Vercel)", ok: false, kind: "site", detail: e.message })));
  if (existsSync(join(dir, "api", "server.js"))) steps.push(await render(name, gh.repo).catch((e) => ({ name: "API (Render)", ok: false, kind: "mon", detail: e.message })));
  return steps;
}

/** Vérifie les accès sans rien créer : chaque service répond-il avec la clé du Vault ? */
export async function checkAccess() {
  const out: Record<string, string> = {};
  const gh = await json("https://api.github.com/user", { token: await serverSecret("GITHUB_TOKEN") }); out.github = gh.ok ? "ok" : String(gh.status);
  const vc = await json("https://api.vercel.com/v2/user", { token: await serverSecret("VERCEL_API_TOKEN") }); out.vercel = vc.ok ? "ok" : String(vc.status);
  const rd = await json("https://api.render.com/v1/owners?limit=20", { token: await serverSecret("RENDER_API_KEY") }), owner = await serverSecret("RENDER_OWNER_ID");
  out.render = rd.ok ? (rd.body.some((o: any) => o.owner?.id === owner) ? "ok" : "compte absent") : String(rd.status);
  return out;
}
