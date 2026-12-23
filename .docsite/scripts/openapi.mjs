// Génère Architecture/api-spec/openapi.json : démarre le backend quelques secondes, lit sa spec OpenAPI, l'arrête.
// Config (docs.config.json) :
//   "api": {
//     "command": ["node", "backend/build/index.js"],   // lancé depuis la racine du projet
//     "env": { "DATABASE_URL": "postgres://doc:doc@127.0.0.1:1/doc" },  // valeurs FACTICES uniquement
//     "port": 4599, "path": "/openapi.json",
//     "server": "https://exemple.com/api", "description": "Markdown d'introduction",
//     "tags": [["^/auth", "Connexion", "Se connecter, se déconnecter"], [".", "Autres", ""]]
//   }
// Le backend ne reçoit que PATH, SystemRoot, PORT et "env" : jamais les variables (ni les secrets) de la session.
import fs from 'node:fs';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { ROOT, OPENAPI_FILE, loadConfig } from './lib.mjs';

const cfg = loadConfig();
const api = cfg.api;
if (!api?.command?.length) {
  console.error('Renseigne "api.command" dans docs.config.json (commande qui démarre le backend).');
  process.exit(1);
}
const port = api.port ?? 4599;
const env = { PATH: process.env.PATH, SystemRoot: process.env.SystemRoot, PORT: String(port), ...(api.env ?? {}) };
const [cmd, ...args] = api.command;
const child = spawn(cmd === 'node' ? process.execPath : cmd, args, { cwd: ROOT, env, stdio: ['ignore', 'pipe', 'pipe'] });
let out = '';
child.stdout.on('data', (d) => (out += d));
child.stderr.on('data', (d) => (out += d));
child.on('error', (e) => (out += String(e)));

let spec = null;
for (let i = 0; i < 40 && !spec && child.exitCode === null; i++) {
  await new Promise((r) => setTimeout(r, 500));
  spec = await fetch(`http://127.0.0.1:${port}${api.path ?? '/openapi.json'}`).then((r) => (r.ok ? r.json() : null)).catch(() => null);
}
child.kill();
if (!spec?.paths) {
  console.error('Le backend n’a pas renvoyé de spec OpenAPI. Fin de sa sortie :\n' + out.slice(-2000));
  process.exit(1);
}

if (api.tags?.length) {
  const tags = api.tags.map(([re, name, description]) => ({ re: new RegExp(re), name, description }));
  const used = new Set();
  for (const [p, item] of Object.entries(spec.paths)) {
    const tag = tags.find((t) => t.re.test(p));
    if (!tag) continue;
    used.add(tag.name);
    for (const op of Object.values(item)) if (op && typeof op === 'object') op.tags = [tag.name];
  }
  spec.tags = tags.filter((t) => used.has(t.name)).map(({ name, description }) => ({ name, description }));
}
spec.info = { ...spec.info, title: `API ${cfg.name}`, ...(api.description && { description: api.description }) };
if (api.server) spec.servers = [{ url: api.server }];

fs.mkdirSync(path.dirname(OPENAPI_FILE), { recursive: true });
fs.writeFileSync(OPENAPI_FILE, JSON.stringify(spec, null, 2) + '\n');
const n = Object.values(spec.paths).reduce((s, i) => s + Object.keys(i).filter((k) => ['get', 'post', 'put', 'patch', 'delete'].includes(k)).length, 0);
console.log(`✓ ${n} routes → Architecture/api-spec/openapi.json`);
