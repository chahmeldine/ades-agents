#!/usr/bin/env node
// Vérifie la conception sécurité : chaque exigence de app-manifest/security.md a une preuve qui existe
// (fichier, ou fichier::test dont le nom figure dans le fichier), et le modèle de menaces n'a aucune
// menace ouverte de gravité High ou Critical. Échec = pipeline rouge. Ne pas assouplir pour faire passer.
import { readFileSync, existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join, resolve } from "node:path";

// La racine se déduit de l'emplacement du script (scripts/ci/), sans lancer de commande via le PATH.
const root = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const errors = [];

const sec = join(root, "app-manifest/security.md");
if (!existsSync(sec)) errors.push("app-manifest/security.md manque (skill app-spec, étape sécurité)");
else {
  const text = readFileSync(sec, "utf8");
  if (!/^Niveau ASVS\s*:\s*L[123]\s*$/m.test(text)) errors.push("security.md : ligne « Niveau ASVS : L1|L2|L3 » manquante");
  const rows = text.split("\n").filter((l) => /^\|\s*SEC-\d+/.test(l));
  if (!rows.length) errors.push("security.md : aucune exigence SEC-xx");
  for (const row of rows) {
    const cells = row.split("|").slice(1, -1).map((c) => c.trim());
    const [req, , control, proof] = cells;
    if (!control || !proof) { errors.push(`${req?.slice(0, 40)} : contrôle ou preuve vide`); continue; }
    const [file, name] = proof.split("::");
    const path = join(root, file);
    if (!existsSync(path)) { errors.push(`${req.slice(0, 40)} : preuve introuvable (${file})`); continue; }
    if (name && !readFileSync(path, "utf8").includes(name)) errors.push(`${req.slice(0, 40)} : ${name} absent de ${file}`);
  }
  console.log(`security.md : ${rows.length} exigences vérifiées`);
}

const tm = join(root, "docs/security/threat-model.json");
if (!existsSync(tm)) errors.push("docs/security/threat-model.json manque (modèle de menaces Threat Dragon)");
else {
  let model;
  try { model = JSON.parse(readFileSync(tm, "utf8")); } catch (e) { errors.push("threat-model.json invalide : " + e.message); }
  let n = 0;
  for (const d of model?.detail?.diagrams ?? []) for (const c of d.cells ?? []) for (const t of c.data?.threats ?? []) {
    n++;
    if (t.status === "Open" && ["High", "Critical"].includes(t.severity)) errors.push(`menace ouverte ${t.severity} : ${t.title}`);
    if (t.status === "Mitigated" && !String(t.mitigation || "").trim()) errors.push(`menace sans mesure : ${t.title}`);
  }
  if (!n) errors.push("threat-model.json : aucune menace décrite");
  else console.log(`threat-model.json : ${n} menaces vérifiées`);
}

if (errors.length) { console.error("Conception sécurité non conforme :\n- " + errors.join("\n- ")); process.exit(1); }
