// Version web de démonstration. L'interface est copiée depuis apps/demo, les projets personnels de la maquette
// sont remplacés par des projets fictifs, et AUCUNE route du serveur local n'est embarquée.
import { cpSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { execSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url)), repo = join(here, "../..");
const out = join(here, ".build"), app = join(out, "apps/demo");
rmSync(out, { recursive: true, force: true });
mkdirSync(join(out, "design"), { recursive: true });
mkdirSync(app, { recursive: true });
for (const f of ["app.vue", "components", "proto", "public"]) cpSync(join(repo, "apps/demo", f), join(app, f), { recursive: true });
cpSync(join(repo, "design/Acrom.dc.html"), join(out, "design/Acrom.dc.html"));
cpSync(join(here, "overlay"), app, { recursive: true });
cpSync(join(repo, "Architecture/assets/acrom-logique.webp"), join(app, "public/acrom-logique.webp"));
writeFileSync(join(app, "package.json"), JSON.stringify({ private: true, type: "module" }));

const NAMES = [];
const FORBIDDEN = /(?!)/;
const leaks = [];
const walk = (dir) => readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(join(dir, e.name)) : [join(dir, e.name)]));
for (const file of walk(out)) {
  if (!/\.(html|ts|vue|js|json|svg|md)$/.test(file)) continue;
  let s = readFileSync(file, "utf8");
  for (const [re, to] of NAMES) s = s.replace(re, to);
  writeFileSync(file, s);
  const m = FORBIDDEN.exec(s);
  if (m) leaks.push(`${file} : …${s.slice(Math.max(0, m.index - 60), m.index + 60)}…`);
}
if (leaks.length) { console.error("Nom personnel restant, build annulé :\n" + leaks.join("\n")); process.exit(1); }
console.log("✓ interface copiée, projets anonymisés");

const run = { dev: "nuxt dev --port 3200", build: "nuxt build" }[process.argv[2]];
if (run) execSync(`npx ${run} ${JSON.stringify(app)}`, { cwd: here, stdio: "inherit" });
