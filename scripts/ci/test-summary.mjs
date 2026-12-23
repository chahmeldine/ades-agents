// Lit reports/junit-<app>.xml et écrit un tableau Markdown (résumé d'un run GitHub Actions).
import { existsSync, readFileSync } from "node:fs";
const app = process.argv[2], file = `reports/junit-${app}.xml`;
if (!existsSync(file)) { console.log(`### ${app}\n\nAucun rapport de test produit.`); process.exit(0); }
const xml = readFileSync(file, "utf8");
const rows = [...xml.matchAll(/<testcase\b([^>]*?)(?:\/>|>([\s\S]*?)<\/testcase>)/g)].map(([, attrs, body = ""]) => {
  const get = (k) => (attrs.match(new RegExp(`\\b${k}="([^"]*)"`)) || [])[1] || "";
  const state = /<(failure|error)\b/.test(body) ? "❌" : /<skipped\b/.test(body) ? "⏭️" : "✅";
  return `| ${state} | ${get("name").replace(/\|/g, "\\|")} | ${(+get("time") || 0).toFixed(2)} s |`;
});
const ok = rows.filter((r) => r.startsWith("| ✅")).length;
console.log([`### ${app} : ${ok} / ${rows.length} tests verts`, "", "| | Test | Durée |", "|---|---|---|", ...rows].join("\n"));
