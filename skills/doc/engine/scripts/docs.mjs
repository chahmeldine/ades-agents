// Depuis la racine du projet : node .docsite/scripts/docs.mjs build | dev   (installe ses dépendances au premier lancement)
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { ENGINE } from './lib.mjs';
import { prepare } from './prepare.mjs';

const mode = process.argv[2] === 'dev' ? 'dev' : 'build';
const { site } = prepare();
const bin = path.join(ENGINE, 'node_modules', 'vitepress', 'bin', 'vitepress.js');

if (!fs.existsSync(bin)) {
  console.log('Première fois : installation de VitePress dans .docsite/ …');
  const i = spawnSync('npm', ['install', '--no-audit', '--no-fund'], { cwd: ENGINE, stdio: 'inherit', shell: process.platform === 'win32' });
  if (i.status !== 0) {
    console.error('L’installation a échoué. Lance « npm install » dans .docsite/ pour voir pourquoi.');
    process.exit(1);
  }
}

const r = spawnSync(process.execPath, [bin, mode, '.'], { cwd: site, stdio: 'inherit' });
if (r.error) {
  console.error(`Impossible de lancer VitePress : ${r.error.message}`);
  process.exit(1);
}
if (r.status !== 0) process.exit(r.status ?? 1);

if (mode === 'build') {
  const dist = path.join(ENGINE, '.build', 'dist');
  fs.rmSync(dist, { recursive: true, force: true });
  fs.cpSync(path.join(site, '.vitepress', 'dist'), dist, { recursive: true });
  // URL propres en accès direct, sans réglage d'hébergeur : X.html est aussi servi par X/index.html
  for (const rel of fs.readdirSync(dist, { recursive: true })) {
    if (!rel.endsWith('.html') || /(^|[\\/])(index|404)\.html$/.test(rel)) continue;
    const dir = path.join(dist, rel.slice(0, -5));
    fs.mkdirSync(dir, { recursive: true });
    fs.copyFileSync(path.join(dist, rel), path.join(dir, 'index.html'));
  }
  console.log('✓ site statique → .docsite/.build/dist');
}
