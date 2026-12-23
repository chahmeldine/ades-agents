// La porte d'entrée d'Acrom : comptes, mots de passe, puis relais vers le conteneur de la personne connectée.
// Mots de passe et sessions sont gérés par Better Auth. Ce service n'a aucun accès à Docker.
import http from "node:http";
import { DatabaseSync } from "node:sqlite";
import { randomBytes } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { betterAuth } from "better-auth";
import { admin } from "better-auth/plugins";
import { getMigrations } from "better-auth/db/migration";
import * as pages from "./pages.mjs";

const dir = process.env.ACROM_GATE_DATA || "/gate";
if (!existsSync(`${dir}/secret`)) writeFileSync(`${dir}/secret`, randomBytes(32).toString("hex"), { mode: 0o600 });
const db = new DatabaseSync(`${dir}/comptes.db`);
const BASE = "http://acrom.internal";
const hosts = new Set(["localhost", "127.0.0.1", ...(process.env.ACROM_HOSTS || "").split(",").map((h) => h.trim().toLowerCase()).filter(Boolean)]);
const options = {
  database: db,
  secret: readFileSync(`${dir}/secret`, "utf8"),
  baseURL: BASE,
  emailAndPassword: { enabled: true, disableSignUp: true },
  plugins: [admin()],
  rateLimit: { enabled: true, customRules: { "/sign-in/email": { window: 60, max: 8 } } },
  advanced: { useSecureCookies: process.env.ACROM_HTTPS === "1", ipAddress: { ipAddressHeaders: ["x-acrom-ip"] } },
};
const auth = betterAuth(options);
await (await getMigrations(options)).runMigrations();

db.exec("create table if not exists equipe (id text primary key, name text not null); create table if not exists membre (equipe text not null, user text not null, primary key (equipe, user));");
if (!db.prepare("select 1 from pragma_table_info('membre') where name = 'droit'").get()) db.exec("alter table membre add column droit text not null default 'modifier'");
const teamsOf = (user) => (user.role === "admin" ? db.prepare("select id, name from equipe order by rowid").all() : db.prepare("select e.id, e.name from equipe e join membre m on m.equipe = e.id where m.user = ? order by e.rowid").all(user.id))
  .map((t) => ({ ...t, members: Object.fromEntries(db.prepare("select user, droit from membre where equipe = ?").all(t.id).map((m) => [m.user, m.droit])) }));
// Où la personne travaille. Le cookie ne fait que demander : le droit est revérifié à chaque requête.
function placeOf(req, user) {
  const asked = /(?:^|;\s*)acrom_ou=([a-f0-9]{32})/.exec(req.headers.cookie || "")?.[1];
  const team = asked && teamsOf(user).find((t) => t.id === asked);
  if (!team) return { id: user.id, team: "", name: "Mon espace", admin: user.role === "admin", droit: "tout" };
  return { id: team.id, team: team.id, name: team.name, admin: false, droit: user.role === "admin" ? "tout" : team.members[user.id] === "lire" ? "lire" : "modifier" };
}
// Ce qu'un membre d'équipe peut faire. Liste blanche : tout ce qui n'y est pas est réservé au compte ONE
// (terminal, clés du Vault, modèles, mise en ligne, import d'un dossier du serveur).
const MODIFIER = new Set(["sync", "projects", "brief", "one", "create", "space", "table", "docx", "upload", "write", "gather", "mkdir", "move", "trash", "artefact", "chat"].map((p) => `/api/ui/${p}`));
function refus(req, here) {
  if (here.droit === "tout") return "";
  let path;
  try { path = decodeURIComponent(new URL(req.url, BASE).pathname); } catch { return "Requête refusée."; }
  if (path === "/api/ui/term") return "Le terminal de l'équipe est réservé au compte ONE.";
  if (["GET", "HEAD", "OPTIONS"].includes(req.method)) return "";
  if (here.droit === "lire") return "Tu es en lecture seule dans cette équipe.";
  return MODIFIER.has(path) ? "" : "Réservé au compte ONE dans une équipe.";
}
const place = (id) => `acrom_ou=${id}; Path=/; HttpOnly; SameSite=Lax; Max-Age=31536000${process.env.ACROM_HTTPS === "1" ? "; Secure" : ""}`;
const chatgpt = (here, action) => inside(here, "/api/ui/chatgpt", action && { action });
// Parle au conteneur de la personne (ou de l'équipe), au nom de la page compte.
async function inside(here, path, payload) {
  const t = await target(here);
  return new Promise((ok, fail) => {
    const body = payload ? JSON.stringify(payload) : "";
    const req = http.request({ host: t.host, port: 3000, path, method: payload ? "POST" : "GET", timeout: 40000,
      headers: { host: "127.0.0.1:3000", origin: "http://127.0.0.1:3000", "x-acrom-gate": t.token, "content-type": "application/json", "content-length": Buffer.byteLength(body) } }, (res) => {
      let s = "";
      res.on("data", (d) => (s += d));
      res.on("end", () => { try { const j = JSON.parse(s); if (res.statusCode !== 200) throw new Error(j.message || "Erreur"); ok(j); } catch (e) { fail(e); } });
    });
    req.on("timeout", () => req.destroy(new Error("délai dépassé")));
    req.on("error", (e) => { targets.delete(here.id); fail(e); });
    req.end(body);
  });
}
const users = () => db.prepare("select id, name, email, role from user order by createdAt").all();
const empty = () => users().length === 0;
let creating = false;

const SPAWNER = process.env.ACROM_SPAWNER || "http://lanceur:4000";
// Le Vault est créé en même temps que le compte ou l'équipe. En cas d'échec, il sera retenté à la première ouverture.
async function vault(id, login) {
  try {
    const r = await fetch(`${SPAWNER}/coffre`, { method: "POST", body: JSON.stringify({ id }), signal: AbortSignal.timeout(60000) });
    if (!r.ok) throw new Error(await r.text());
    const out = await r.json();
    if (out.openbao && login) await bao(login.id, login.email, login.password);
    return out.infisical || out.openbao ? ` Son Vault ${out.openbao ? "OpenBao" : "Infisical"} est créé.` : "";
  } catch (e) { console.error("Vault :", e.message); return " Son Vault n'a pas pu être créé : regarde « docker compose logs lanceur »."; }
}
// Le compte OpenBao de la personne : même email, même mot de passe, et les droits de ses équipes. Sans mot de passe : seulement les droits.
function bao(id, email, password) {
  const equipes = db.prepare("select membre.equipe as id, membre.droit as droit from membre where user = ?").all(id);
  return fetch(`${SPAWNER}/compte`, { method: "POST", body: JSON.stringify({ id, email, password, equipes }), signal: AbortSignal.timeout(30000) })
    .then(async (r) => { if (!r.ok) console.error("Compte OpenBao :", await r.text()); }).catch((e) => console.error("Compte OpenBao :", e.message));
}
const baoFor = (userId) => { const u = users().find((x) => x.id === userId); return u && bao(u.id, u.email); };
const targets = new Map(), pending = new Map();
const answers = (host) => new Promise((ok) => {
  const req = http.get({ host, port: 3000, path: "/", timeout: 2000 }, (res) => { res.resume(); ok(true); });
  req.on("timeout", () => req.destroy());
  req.on("error", () => ok(false));
});
async function ready(t) {
  for (let i = 0; i < 60; i++) {
    if (await answers(t.host)) return t;
    await new Promise((r) => setTimeout(r, 500));
  }
  throw new Error(`${t.host} ne répond pas`);
}
function target(here) {
  if (targets.has(here.id)) return targets.get(here.id);
  if (!pending.has(here.id)) pending.set(here.id, fetch(`${SPAWNER}/ensure`, { method: "POST", body: JSON.stringify({ id: here.id, admin: here.admin }), signal: AbortSignal.timeout(90000) })
    .then(async (r) => { if (!r.ok) throw new Error(await r.text()); const t = await ready(await r.json()); targets.set(here.id, t); return t; })
    .finally(() => pending.delete(here.id)));
  return pending.get(here.id);
}

const send = (res, status, html, headers = {}) => { res.writeHead(status, { "content-type": "text/html; charset=utf-8", "cache-control": "no-store", "x-frame-options": "DENY", ...headers }); res.end(html); };
const go = (res, to, headers = {}) => { res.writeHead(303, { location: to, ...headers }); res.end(); };
const form = (req) => new Promise((ok, fail) => {
  let s = "";
  req.on("data", (d) => { s += d; if (s.length > 20000) { fail(new Error("trop long")); req.destroy(); } });
  req.on("end", () => ok(Object.fromEntries(new URLSearchParams(s))));
});
const headersOf = (req) => new Headers(req.headers.cookie ? { cookie: req.headers.cookie } : {});
// Les appels passent par le routeur de Better Auth : c'est lui qui limite les essais de mot de passe.
const call = (req, path, body) => auth.handler(new Request(`${BASE}/api/auth${path}`, {
  method: "POST", body: JSON.stringify(body),
  headers: { "content-type": "application/json", origin: BASE, "x-acrom-ip": req.socket.remoteAddress || "?", ...(req.headers.cookie ? { cookie: req.headers.cookie } : {}) },
}));
const cookies = (r) => ({ "set-cookie": r.headers.getSetCookie() });
async function signIn(req, res, email, password) {
  const r = await call(req, "/sign-in/email", { email, password });
  if (r.ok) return go(res, "/", cookies(r));
  return send(res, r.status === 429 ? 429 : 401, pages.login(r.status === 429 ? "Trop d'essais. Réessaie dans une minute." : "Email ou mot de passe incorrect."));
}

async function door(req, res, path, user) {
  const post = req.method === "POST";
  if (path === "/_porte/installation") {
    if (!empty()) return go(res, "/_porte/connexion");
    if (!post) return send(res, 200, pages.setup());
    const f = await form(req);
    if (creating || !empty()) return go(res, "/_porte/connexion");
    creating = true;
    try { const { user: one } = await auth.api.createUser({ body: { name: f.name, email: f.email, password: checked(f.password), role: "admin" } }); await vault(one.id, { id: one.id, email: f.email, password: f.password }); }
    catch (e) { return send(res, 400, pages.setup(e.message)); }
    finally { creating = false; }
    return signIn(req, res, f.email, f.password);
  }
  if (path === "/_porte/connexion") {
    if (empty()) return go(res, "/_porte/installation");
    if (!post) return send(res, 200, pages.login());
    const f = await form(req);
    return signIn(req, res, f.email, f.password);
  }
  if (!user) return go(res, "/_porte/connexion");
  const here = placeOf(req, user);
  const page = async (m, status = 200, gpt) => send(res, status, pages.account({ user, here, list: teamsOf(user), users: user.role === "admin" ? users() : [], gpt: gpt ?? await chatgpt(here).catch(() => null), infisical: await inside(here, "/api/vault/infisical").catch(() => null) }, m));
  if (path === "/_porte/lieu" && !post) { res.writeHead(200, { "content-type": "application/json", "cache-control": "no-store" }); return res.end(JSON.stringify({ id: here.id })); }
  if (path === "/_porte/compte" && !post) return page();
  if (!post) return go(res, "/_porte/compte");
  const f = await form(req);
  if (path === "/_porte/deconnexion") {
    const r = await call(req, "/sign-out", {});
    return go(res, "/_porte/connexion", { ...cookies(r), "clear-site-data": '"storage"' });
  }
  if (path === "/_porte/mot-de-passe") {
    const r = await call(req, "/change-password", { currentPassword: f.current, newPassword: f.next, revokeOtherSessions: true });
    if (!r.ok) return page("Mot de passe actuel incorrect, ou nouveau mot de passe trop court.", 400);
    await bao(user.id, user.email, f.next);
    return go(res, "/_porte/compte", cookies(r));
  }
  if (path === "/_porte/ouvrir") {
    if (f.id && !teamsOf(user).some((t) => t.id === f.id)) return page("Tu ne fais pas partie de cette équipe.", 403);
    return go(res, "/", { "set-cookie": place(f.id || "") });
  }
  if (path === "/_porte/chatgpt") {
    if (!["start", "logout"].includes(f.action)) return page();
    if (here.droit !== "tout") return page("L'abonnement de l'équipe est géré par le compte ONE.", 403);
    const gpt = await chatgpt(here, f.action).catch(() => null);
    return f.action === "start" && gpt && !gpt.code && !gpt.connected ? page("ChatGPT n'a pas donné de code. Réessaie dans un instant.", 502, gpt) : page(undefined, 200, gpt);
  }
  if (path === "/_porte/infisical") {
    if (here.droit !== "tout") return page("Le Vault de l'équipe est géré par le compte ONE.", 403);
    const payload = f.action === "disconnect" ? { action: "disconnect" } : { action: "connect", clientId: String(f.clientId || ""), clientSecret: String(f.clientSecret || ""), projectId: String(f.projectId || "") };
    try { await inside(here, "/api/vault/infisical", payload); }
    catch (e) { return page(e.message, 400); }
    return page(f.action === "disconnect" ? "Infisical est débranché. Les clés restent dans ton compte Infisical." : "Infisical est branché. Chaque projet aura son dossier dedans.");
  }
  if (user.role !== "admin") return page("Réservé au compte ONE.", 403);
  if (path === "/_porte/equipe") {
    const name = String(f.name || "").trim().slice(0, 60);
    if (!name) return page("Donne un nom à l'équipe.", 400);
    const id = randomBytes(16).toString("hex");
    db.prepare("insert into equipe (id, name) values (?, ?)").run(id, name);
    return page(`L'équipe ${name} est créée. Ajoute ses membres.${await vault(id)}`);
  }
  if (path === "/_porte/membre") {
    if (!db.prepare("select 1 from equipe where id = ?").get(String(f.equipe)) || !users().some((u) => u.id === f.id)) return page("Personne ou équipe inconnue.", 400);
    if (f.action === "lire" || f.action === "modifier") {
      db.prepare("update membre set droit = ? where equipe = ? and user = ?").run(f.action, f.equipe, f.id);
      await baoFor(f.id);
      return page(f.action === "lire" ? "Passé en lecture seule." : "Peut maintenant modifier.");
    }
    db.prepare(f.action === "ajouter" ? "insert or ignore into membre (equipe, user) values (?, ?)" : "delete from membre where equipe = ? and user = ?").run(f.equipe, f.id);
    await baoFor(f.id);
    return page(f.action === "ajouter" ? "Ajouté à l'équipe." : "Retiré de l'équipe.");
  }
  if (path === "/_porte/ajouter") {
    let made;
    try { made = await auth.api.createUser({ body: { name: f.name, email: f.email, password: checked(f.password), role: "user" } }); }
    catch (e) { return page(e.message, 400); }
    return page(`${f.name} peut maintenant se connecter.${await vault(made.user.id, { id: made.user.id, email: f.email, password: f.password })}`);
  }
  if (path === "/_porte/retirer" && f.id !== user.id) {
    await auth.api.removeUser({ body: { userId: String(f.id) }, headers: headersOf(req) });
    targets.delete(f.id);
    db.prepare("delete from membre where user = ?").run(String(f.id));
    await fetch(`${SPAWNER}/remove`, { method: "POST", body: JSON.stringify({ id: f.id }) }).catch(() => {});
    return page("Accès retiré. Ses fichiers sont conservés sur le serveur.");
  }
  return page();
}
function checked(p) {
  if (typeof p !== "string" || p.length < 8 || p.length > 128) throw new Error("Le mot de passe doit faire au moins 8 caractères.");
  return p;
}

// Ajouté à la page d'Acrom : le lien vers le compte, et l'espace dans lequel cet onglet travaille.
function decorate(html, here) {
  const label = pages.esc(here.team ? here.name : "Mon espace");
  const add = `<script>window.__acromPorte=${JSON.stringify(here.id)};(()=>{const f=window.fetch.bind(window);window.fetch=async(i,o)=>{const u=new URL(i instanceof Request?i.url:String(i),location.href);if(u.origin!==location.origin)return f(i,o);const h=new Headers(o&&o.headers||(i instanceof Request?i.headers:undefined));h.set("x-acrom-ou",window.__acromPorte);const r=await f(i,{...o,headers:h});if(r.status===409&&r.headers.get("x-acrom-recharger"))location.reload();return r}})()</script><style>#acrom-porte{position:fixed;top:8px;right:12px;z-index:2147483000;padding:5px 12px;border-radius:999px;background:#1C1A2E;border:1px solid rgba(123,110,246,.35);color:#D9D5FF;font:600 12px "DM Sans",system-ui,sans-serif;text-decoration:none;max-width:220px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis}</style>`;
  return html.replace(/<head([^>]*)>/, (m) => m + add).replace("</body>", () => `<a id="acrom-porte" href="/_porte/compte">${label}</a></body>`);
}
// Un espace sans activité depuis un moment est arrêté (ses données restent) ; il redémarre à la prochaine visite.
const IDLE_MS = Number(process.env.ACROM_IDLE_MIN ?? 30) * 60000;
const seen = new Map();
const touch = (id, delta = 0) => { const s = seen.get(id) ?? { at: 0, open: 0 }; s.at = Date.now(); s.open += delta; seen.set(id, s); };
if (IDLE_MS > 0) setInterval(async () => {
  for (const [id, s] of seen) {
    if (s.open > 0 || Date.now() - s.at < IDLE_MS || !targets.has(id)) continue;
    try {
      if ((await inside({ id }, "/api/busy")).busy) { s.at = Date.now(); continue; }
      targets.delete(id); seen.delete(id);
      await fetch(`${SPAWNER}/stop`, { method: "POST", body: JSON.stringify({ id }), signal: AbortSignal.timeout(20000) });
      console.log(`Espace ${id} arrêté (inactif)`);
    } catch (e) { console.error("Veille :", e.message); }
  }
}, 60000).unref();
function relay(req, res, here, t, user) {
  touch(here.id, 1);
  res.on("close", () => touch(here.id, -1));
  // Un onglet resté ouvert sur un autre espace ne doit rien lire ni écrire ici.
  const from = req.headers["x-acrom-ou"];
  if (from ? from !== here.id : !["GET", "HEAD"].includes(req.method)) { res.writeHead(409, { "x-acrom-recharger": "1" }); return res.end(); }
  // Le conteneur ne voit ni le cookie de session, ni l'adresse publique.
  const headers = { ...req.headers, host: "127.0.0.1:3000", "x-acrom-gate": t.token };
  delete headers.cookie; delete headers.authorization; delete headers["x-acrom-ou"]; delete headers["x-acrom-qui"];
  // En équipe, l'historique signe les modifications du nom de la personne.
  if (here.team) headers["x-acrom-qui"] = encodeURIComponent(user.name);
  const document = req.method === "GET" && (headers.accept || "").includes("text/html") && !req.url.startsWith("/api/");
  if (document) { delete headers["accept-encoding"]; delete headers["if-none-match"]; delete headers["if-modified-since"]; }
  if (headers.origin) headers.origin = "http://127.0.0.1:3000";
  const up = http.request({ host: t.host, port: 3000, method: req.method, path: req.url, headers }, (r) => {
    const out = { ...r.headers };
    delete out["set-cookie"]; delete out["clear-site-data"];
    if (document && r.statusCode === 200 && /^text\/html/.test(out["content-type"] || "") && !out["content-security-policy"]) {
      const parts = [];
      r.on("data", (d) => parts.push(d));
      r.on("end", () => {
        delete out["content-length"]; delete out["transfer-encoding"]; delete out.etag;
        res.writeHead(200, { ...out, "cache-control": "no-store" });
        res.end(decorate(Buffer.concat(parts).toString("utf8"), here));
      });
      return;
    }
    res.writeHead(r.statusCode, out);
    r.pipe(res);
  });
  up.on("error", () => {
    targets.delete(here.id);
    if (!res.headersSent) send(res, 503, pages.wait("Ton espace redémarre."));
    else res.destroy();
  });
  res.on("close", () => up.destroy());
  req.pipe(up);
}

// La documentation d'un projet publiée sur l'adresse d'Acrom : /d/<espace>.<jeton>/… , lecture seule, sans compte. C'est la seule adresse que la porte
// laisse passer sans connexion : l'espace doit exister, et le conteneur ne répond que si le jeton est le bon.
async function publicDocs(req, res, m) {
  if (!["GET", "HEAD"].includes(req.method)) return send(res, 405, "Méthode non permise");
  const [, id, secret, rest] = m;
  if (!db.prepare("select 1 from user where id = ? union select 1 from equipe where id = ?").get(id, id)) return send(res, 404, "Introuvable");
  // Sans « / » final, les liens relatifs pointeraient à côté : on le dit, on ne redirige pas.
  if (!rest) return send(res, 404, pages.wait("Ajoute « / » à la fin de l'adresse de la documentation."));
  // Le chemin est refait segment par segment : jamais de « .. », jamais de séparateur caché dans un segment.
  const parts = rest.split("/").slice(1).map((x) => { try { return decodeURIComponent(x); } catch { return null; } });
  if (parts.some((x) => x === null || x === "." || x === ".." || /[\\/\0]/.test(x))) return send(res, 404, "Introuvable");
  const safe = "/" + parts.map(encodeURIComponent).join("/");
  let t;
  const owner = db.prepare("select role from user where id = ?").get(id); // même droits que quand la personne ouvre son espace
  try { t = await target({ id, admin: owner?.role === "admin" }); } catch { return send(res, 503, pages.wait("Cette documentation redémarre. Réessaie dans un instant.")); }
  const up = http.request({ host: t.host, port: 3000, method: req.method, path: `/docs/${encodeURIComponent(secret)}${safe}`, headers: { host: "127.0.0.1:3000", "x-acrom-gate": t.token } }, (r) => {
    // Seuls 200 et 404 passent, avec une liste fixe d'en-têtes : jamais de « location » ni de cookie venus du conteneur.
    const ok = r.statusCode === 200;
    const out = { "content-type": r.headers["content-type"] || "text/html; charset=utf-8" };
    for (const h of ["content-security-policy", "x-content-type-options", "referrer-policy", "x-robots-tag", "x-frame-options", "cache-control"]) if (r.headers[h]) out[h] = r.headers[h];
    res.writeHead(ok ? 200 : 404, ok ? out : { "content-type": "text/plain; charset=utf-8", "cache-control": "no-store" });
    if (ok) r.pipe(res); else { r.resume(); res.end("Introuvable"); }
  });
  up.on("error", () => { targets.delete(id); if (!res.headersSent) send(res, 503, pages.wait("Cette documentation redémarre.")); else res.destroy(); });
  res.on("close", () => up.destroy());
  up.end();
}

http.createServer(async (req, res) => {
  try {
    const host = (req.headers.host || "").toLowerCase();
    const path = new URL(req.url, BASE).pathname;
    if (path === "/_porte/sante") return res.end("ok");
    if (!hosts.has(host.replace(/:\d+$/, ""))) return send(res, 403, pages.wait("Adresse non autorisée. Ajoute-la à ACROM_HOSTS."));
    if (!["GET", "HEAD", "OPTIONS"].includes(req.method)) {
      let from = "";
      try { from = new URL(req.headers.origin).host.toLowerCase(); } catch {}
      if (from !== host) return send(res, 403, pages.wait("Requête refusée."));
    }
    const docs = /^\/d\/([a-f0-9]{32})\.([A-Za-z0-9_-]{16,40})(\/.*)?$/.exec(path);
    if (docs) return await publicDocs(req, res, docs);
    const session = await auth.api.getSession({ headers: headersOf(req) });
    const user = session?.user;
    if (path === "/compte") return go(res, "/_porte/compte");
    if (path.startsWith("/_porte/")) return await door(req, res, path, user);
    if (!user) return req.method === "GET" && !path.startsWith("/api/") ? go(res, empty() ? "/_porte/installation" : "/_porte/connexion") : send(res, 401, "Non connecté");
    const here = placeOf(req, user);
    const no = refus(req, here);
    if (no) { res.writeHead(403, { "content-type": "application/json" }); return res.end(JSON.stringify({ statusCode: 403, message: no })); }
    let t;
    try { t = await target(here); }
    catch (e) { console.error("lanceur :", e.message); return send(res, 503, pages.wait("Ton espace n'a pas pu démarrer. Regarde « docker compose logs lanceur ».")); }
    relay(req, res, here, t, user);
  } catch (e) {
    console.error(e);
    if (!res.headersSent) send(res, 500, pages.wait("Erreur."));
  }
}).listen(3000, () => console.log("Acrom est prêt."));
process.on("SIGTERM", () => process.exit(0));
