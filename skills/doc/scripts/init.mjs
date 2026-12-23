#!/usr/bin/env node
// Installe ou met à jour la doc dans un projet.
//   node init.mjs <dossier-du-projet>            installe le moteur (.docsite/) + les modèles de pages absents
//   node init.mjs <dossier-du-projet> --update   remplace seulement le moteur, ne touche à aucune page
// Ne remplace JAMAIS une page ou un docs.config.json existant.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const skill = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const update = args.includes('--update');
const target = args.find((a) => !a.startsWith('--'));
if (!target || !fs.existsSync(target) || !fs.statSync(target).isDirectory()) {
  console.error('Usage : node init.mjs <dossier-du-projet> [--update]');
  process.exit(1);
}
const root = path.resolve(target);
const dest = path.join(root, '.docsite');
if (update && !fs.existsSync(dest)) {
  console.error('Pas de .docsite/ dans ce projet : lance d’abord l’installation, sans --update.');
  process.exit(1);
}

const existed = fs.existsSync(dest);
if (existed && !update) {
  console.log('• .docsite/ existe déjà, moteur laissé tel quel (--update pour le remplacer)');
} else {
  for (const part of ['scripts', 'vitepress']) fs.rmSync(path.join(dest, part), { recursive: true, force: true });
  fs.cpSync(path.join(skill, 'engine'), dest, {
    recursive: true,
    filter: (src) => !['node_modules', '.build'].includes(path.basename(src)),
  });
  fs.writeFileSync(path.join(dest, '.gitignore'), 'node_modules/\n.build/\n');
  console.log(update ? '✓ moteur mis à jour (.docsite/)' : '✓ moteur installé (.docsite/)');
}

if (!update) {
  const templates = path.join(skill, 'templates');
  const walk = (dir) =>
    fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(path.join(dir, e.name)) : [path.join(dir, e.name)]));
  for (const src of walk(templates)) {
    const rel = path.relative(templates, src);
    const out = path.join(root, rel);
    if (fs.existsSync(out)) {
      console.log(`• ${rel} existe déjà, non modifié`);
      continue;
    }
    fs.mkdirSync(path.dirname(out), { recursive: true });
    fs.copyFileSync(src, out);
    console.log(`✓ ${rel}`);
  }
}

console.log(`
Ensuite, depuis ${root} :
  node .docsite/scripts/docs.mjs build`);
