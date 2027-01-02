// Démo web : il n'y a pas de serveur d'agents. Les appels de l'interface reçoivent ici une réponse simulée,
// et tout ce que le visiteur fait reste dans son navigateur.
type File_ = { content?: string; sheets?: any[]; folder?: boolean; at: number };
const KEY = "acrom.demo.v1";
const db: { projects: any; files: Record<string, Record<string, File_>>; chats: Record<string, any[]>; busy: Record<string, boolean> } = { projects: {}, files: {}, chats: {}, busy: {} };
const save = () => { try { localStorage.setItem(KEY, JSON.stringify({ ...db, busy: {} })); } catch {} };
const no = (message: string) => Object.assign(new Error(message), { data: { message } });
const OFF = "Pas disponible dans la démo en ligne. ADES SYSTEM s'installe chez toi pour ça.";

const seed = (type: string, name: string): Record<string, File_> => {
  const at = Date.now();
  if (type === "Coding") return {
    "index.html": { at, content: `<!doctype html>\n<html lang="fr">\n  <head>\n    <meta charset="utf-8">\n    <link rel="stylesheet" href="style.css">\n  </head>\n  <body>\n    <h1>Bienvenue</h1>\n    <p>Cette page a été écrite par FOURTH-Codeur, puis relue par THREE-${name}.</p>\n  </body>\n</html>\n` },
    "style.css": { at, content: "body {\n  font-family: system-ui;\n  background: #0B0A12;\n  color: #F4F2FA;\n}\n\nh1 {\n  color: #7B6EF6;\n}\n" },
    "README.md": { at, content: "# Projet de démonstration\n\nModifie ce fichier : c'est la boîte de verre. Tout ce qu'un agent produit reste éditable.\n" },
  };
  if (type === "Graphic") return { "maquette.acrom": { at, content: JSON.stringify({ w: 1080, h: 1080, bg: "#ffffff", nodes: [] }) } };
  return { "bienvenue.md": { at, content: `# ${name}\n\nCe document a été préparé par les agents du Space.\n\nTu peux le modifier directement, comme dans un traitement de texte.\n` } };
};
const box = (q: any) => (db.files[`${q.project}|${q.space}`] ??= {});
const say = (key: string, role: string, text: string, kind = "message") => { (db.chats[key] ??= []).push({ id: Date.now() + Math.random(), role, kind, text }); save(); };

function chat(b: any) {
  const key = `${b.project}|${b.space || ""}`;
  const here = b.spaces?.find((s: any) => s.key === b.space);
  const lead = b.space ? here?.agent || `THREE-${here?.name || "Space"}` : `TWO-${b.projectName}`;
  say(key, "Toi", b.text);
  db.busy[key] = true;
  const steps = b.space
    ? [[`Je confie ça à mon FOURTH.`, "event"], [`C'est produit. Je relis avant de te le montrer.`, "event"], [`Relu, c'est conforme à ta demande.\n\nDans la démo, mes réponses sont écrites d'avance. Dans ADES SYSTEM installé chez toi, c'est le modèle de ton choix qui travaille ici, et la mission apparaît dans l'Historique avec ses tokens.`, "message"]]
    : [[`Je regarde quel Space est concerné.`, "event"], [`Je confie la mission au THREE du Space. Il la fera produire par un FOURTH, puis la relira.`, "event"], [`C'est fait et relu. Rien ne part sans ta validation.\n\nDans la démo, mes réponses sont écrites d'avance. Dans ADES SYSTEM installé chez toi, c'est le modèle de ton choix qui travaille ici.`, "message"]];
  steps.forEach(([text, kind], i) => setTimeout(() => { say(key, lead, text!, kind); if (i === steps.length - 1) db.busy[key] = false; }, 1500 * (i + 1)));
  return { ok: true };
}

function answer(path: string, method: string, q: any, b: any): any {
  const post = method === "POST";
  switch (path) {
    case "/api/ui/projects": if (post) { db.projects = b; save(); } return db.projects;
    case "/api/ui/missions": return [];
    case "/api/ui/brief": return { unchanged: true };
    case "/api/ui/chat": {
      if (post) return chat(b);
      const key = `${q.project}|${q.space || ""}`;
      return { busy: !!db.busy[key], messages: [...(db.chats[key] ?? [])] };
    }
    case "/api/ui/space": {
      const k = `${b.project}|${b.space}`;
      if (!Object.keys(db.files[k] ?? {}).length) { db.files[k] = seed(b.type, b.spaceName); save(); }
      return { folder: "démo", root: "démo", specs: null };
    }
    case "/api/ui/files": return Object.entries(box(q)).map(([p, f]) => ({ path: p, folder: !!f.folder, at: f.at, size: f.content?.length ?? 0 }));
    case "/api/ui/raw": return box(q)[q.path]?.content ?? "";
    case "/api/ui/text": return { text: box(q)[q.path]?.content ?? "" };
    case "/api/ui/html": return { html: box(q)[q.path]?.content ?? "" };
    case "/api/ui/table": {
      if (!post) return { sheets: box(q)[q.path]?.sheets ?? [{ name: "Feuille 1", rows: [] }] };
      box(q)[b.path] = { sheets: b.sheets, at: Date.now() }; save(); return { path: b.path };
    }
    case "/api/ui/docx": case "/api/ui/write": box(q)[b.path] = { content: b.content ?? b.html, at: Date.now() }; save(); return { path: b.path };
    case "/api/ui/mkdir": box(q)[b.path] = { folder: true, at: Date.now() }; save(); return { path: b.path };
    case "/api/ui/gather": return { path: Object.keys(box(q)).find((p) => p.endsWith(".acrom") && (b.folder ? p.startsWith(`${b.folder}/`) : !p.includes("/"))) ?? null };
    case "/api/ui/move": case "/api/ui/trash": {
      const files = box(q), from = path.endsWith("move") ? b.from : b.path;
      for (const p of Object.keys(files)) if (p === from || p.startsWith(`${from}/`)) {
        if (path.endsWith("move")) files[b.to + p.slice(from.length)] = files[p]!;
        delete files[p];
      }
      save(); return { ok: true };
    }
    case "/api/ui/term": return { running: false, output: "Le terminal est désactivé dans la démo en ligne.\n", cwd: "démo" };
    case "/api/ui/publish": return { steps: [] };
    case "/api/vault": if (post) throw no("Ne colle pas de vraie clé ici : le Vault est désactivé dans la démo."); return { name: "démo", keys: [] };
    case "/api/tools": return [];
    case "/api/skills": if (post) throw no(OFF); return [];
    case "/api/models": return { owned: [], families: [], total: 0, levels: {} };
    case "/api/ui/one": return { reply: "Bonne idée. Dans ADES SYSTEM installé chez toi, je te poserais quelques questions puis je créerais le projet : Brief, Spaces, maquettes et un premier site. La démo en ligne ne crée pas de nouveau projet : ouvre un des projets d'exemple." };
    default: throw no(OFF);
  }
}

export default defineNuxtPlugin(() => {
  if (location.pathname !== "/app") return;
  try { Object.assign(db, JSON.parse(localStorage.getItem(KEY) || "{}"), { busy: {} }); } catch {}
  const mine = (url: string) => { const u = new URL(url, location.origin); return u.origin === location.origin && u.pathname.startsWith("/api/") && !u.pathname.startsWith("/api/auth/") ? u : null; };
  const real = globalThis.$fetch;
  globalThis.$fetch = (async (req: any, opts: any = {}) => {
    const u = typeof req === "string" ? mine(req) : null;
    if (!u) return real(req, opts);
    const r = answer(u.pathname, String(opts.method || "GET").toUpperCase(), { ...Object.fromEntries(u.searchParams), ...opts.query }, opts.body);
    return r && typeof r === "object" ? JSON.parse(JSON.stringify(r)) : r;
  }) as typeof real;
  const realFetch = window.fetch.bind(window);
  window.fetch = async (input, init) => {
    const u = mine(typeof input === "string" ? input : input instanceof URL ? input.href : input.url);
    if (!u) return realFetch(input, init);
    try {
      const r = answer(u.pathname, String(init?.method || "GET").toUpperCase(), Object.fromEntries(u.searchParams), null);
      return new Response(typeof r === "string" ? r : JSON.stringify(r));
    } catch (e: any) { return new Response(e.message, { status: 403 }); }
  };
});
