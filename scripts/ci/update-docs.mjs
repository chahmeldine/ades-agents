// Met à jour docs/STATUS.md de façon déterministe, sans agent : seulement quand tout le CI est vert.
// Pour chaque exigence citée par un trailer « Req: » dans les commits poussés, la ligne devient « validé »
// avec le sha, le run CI et la date. Aucune phrase libre n'est écrite.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync, mkdirSync } from "node:fs";

const FILE = "docs/STATUS.md";
const HEADER = [
  "# Statut des exigences",
  "",
  "Généré par le CI après un pipeline entièrement vert. Ne pas éditer à la main.",
  "",
  "| Exigence | Statut | Commit | Run | Date |",
  "|---|---|---|---|---|",
];

const git = (...args) => execFileSync("git", args, { encoding: "utf8" }).trim();

// Plage de commits poussés : avant le push -> HEAD (repli : le dernier commit)
const before = process.env.PUSH_BEFORE || "";
const zero = /^0+$/.test(before);
const base = before && !zero ? before : "HEAD~1";
let range;
try { git("rev-parse", "--verify", base); range = `${base}..HEAD`; } catch { range = "HEAD"; }

const out = git("log", "--no-merges", "--format=%H%x1f%(trailers:key=Req,valueonly,separator=%x2C)%x1e", range);
const validated = new Map(); // exigence -> sha (le plus récent gagne : git log va du plus récent au plus ancien)
for (const rec of out.split("\x1e")) {
  const [sha, reqs] = rec.trim().split("\x1f");
  if (!sha || !reqs) continue;
  for (const id of reqs.split(",").map((s) => s.trim()).filter(Boolean)) {
    if (!validated.has(id)) validated.set(id, sha.slice(0, 7));
  }
}

const platform = process.env.GITLAB_CI ? "gitlab" : process.env.GITHUB_ACTIONS ? "github" : "local";
const pipeline = process.env.CI_PIPELINE_ID || process.env.GITHUB_RUN_ID || "local";
const run = `${platform}#${pipeline}`;
const date = new Date().toISOString().slice(0, 10);

const rows = new Map();
if (existsSync(FILE)) {
  for (const line of readFileSync(FILE, "utf8").split("\n")) {
    const m = line.match(/^\| ((?:REQ-[A-Z0-9-]+|F[0-9]+)) \|/);
    if (m) rows.set(m[1], line);
  }
}
for (const [id, sha] of validated) rows.set(id, `| ${id} | validé | ${sha} | ${run} | ${date} |`);

mkdirSync("docs", { recursive: true });
const body = [...rows.keys()].sort().map((k) => rows.get(k));
writeFileSync(FILE, [...HEADER, ...body, ""].join("\n"));
console.log(`docs/STATUS.md : ${validated.size} exigence(s) mise(s) à jour (${range})`);
