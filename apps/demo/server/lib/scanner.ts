import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";

export interface ScanReport {
  path: string; stack: string[]; scripts: string[]; git: { remote: string; branch: string; commits: string[] } | null;
  designs: string[]; envKeys: { file: string; keys: string[] }[]; docs: string[]; pages: string[]; readme: string; vercel: boolean; railway: boolean;
}
const SKIP = new Set(["node_modules", ".git", ".nuxt", ".next", ".output", "dist", "build", ".vercel", "coverage"]);
function walk(dir: string, depth: number, out: string[] = []) {
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    if (SKIP.has(e.name) || out.length > 4000) continue;
    const p = join(dir, e.name);
    if (e.isDirectory()) { if (depth > 0) walk(p, depth - 1, out); } else out.push(p);
  }
  return out;
}
// Les valeurs ne sortent jamais de cette fonction : seuls les noms.
export function parseEnv(text: string): [string, string][] {
  return text.split(/\r?\n/).flatMap((l) => {
    const m = /^\s*(?:export\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(.*)$/.exec(l);
    return m ? [[m[1]!, m[2]!.trim().replace(/^(["'])(.*)\1$/, "$2")] as [string, string]] : [];
  });
}
const git = (cwd: string, ...a: string[]) => { try { return execFileSync("git", ["-C", cwd, ...a], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim(); } catch { return ""; } };

export function scan(path: string): ScanReport {
  if (!existsSync(path) || !statSync(path).isDirectory()) throw new Error("Dossier introuvable");
  const files = walk(path, 4);
  const rel = (f: string) => relative(path, f).replace(/\\/g, "/");
  let pkg: any = {};
  try { pkg = JSON.parse(readFileSync(join(path, "package.json"), "utf8")); } catch {}
  const deps = { ...pkg.dependencies, ...pkg.devDependencies };
  const branch = git(path, "rev-parse", "--abbrev-ref", "HEAD");
  const readme = files.find((f) => /^readme\.md$/i.test(rel(f)));
  return {
    path,
    stack: ["nuxt", "next", "vue", "react", "@nestjs/core", "tailwindcss", "typescript"].filter((d) => d in deps).map((d) => `${d} ${deps[d]}`),
    scripts: Object.keys(pkg.scripts ?? {}),
    git: branch ? { branch, remote: git(path, "remote", "get-url", "origin").replace(/\/\/[^@/]*@/, "//"), commits: git(path, "log", "-10", "--format=%ad %s", "--date=short").split("\n") } : null,
    designs: files.filter((f) => /\.(xd|fig|psd|svg)$/i.test(f)).map(rel).slice(0, 30),
    envKeys: files.filter((f) => /(^|\/)\.env[^/]*$/.test(rel(f))).map((f) => ({ file: rel(f), keys: parseEnv(readFileSync(f, "utf8")).map(([k]) => k) })),
    docs: files.filter((f) => /\.(md|pdf)$/i.test(f)).map(rel).slice(0, 30),
    pages: files.map(rel).filter((f) => /^(pages|app)\//.test(f)).slice(0, 60),
    readme: readme ? readFileSync(readme, "utf8").slice(0, 3000) : "",
    vercel: existsSync(join(path, ".vercel", "project.json")) || existsSync(join(path, "vercel.json")),
    railway: existsSync(join(path, "railway.json")) || existsSync(join(path, "railway.toml")),
  };
}
