// Lecture de la configuration et des pages du projet. La racine du projet est le dossier parent de .docsite/.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const ENGINE = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
export const ROOT = path.resolve(ENGINE, '..');

export function loadConfig() {
  const p = path.join(ROOT, 'docs.config.json');
  if (!fs.existsSync(p)) throw new Error('docs.config.json introuvable à la racine du projet');
  const c = JSON.parse(fs.readFileSync(p, 'utf8'));
  return {
    name: 'Project',
    description: '',
    lang: 'en-US',
    siteUrl: '',
    base: '/',
    ...c,
    brand: { appearance: 'dark', ...(c.brand || {}) },
  };
}

export const SECTIONS = [
  { dir: 'Produit', out: 'produit', index: 'Fonctionnalites.md', label: 'Product' },
  { dir: 'design', out: 'design', index: 'Design.system.md', label: 'Design' },
  { dir: 'Architecture', out: 'architecture', index: 'Architecture.md', label: 'Architecture' },
];

export const OPENAPI_FILE = path.join(ROOT, 'Architecture', 'api-spec', 'openapi.json');
export const SCHEMA_JSON = path.join(ROOT, 'Architecture', 'schema-de-donnees.json');

export function slug(s) {
  return s
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '');
}

function parseFrontmatter(text) {
  const m = text.match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n?/);
  if (!m) return { data: {}, body: text };
  const data = {};
  for (const line of m[1].split(/\r?\n/)) {
    const k = line.match(/^([A-Za-z_][\w-]*):\s*(.*)$/);
    if (k) data[k[1]] = k[2].replace(/^["']|["']$/g, '');
  }
  return { data, body: text.slice(m[0].length) };
}

function walkMd(dir, base = dir) {
  if (!fs.existsSync(dir)) return [];
  const out = [];
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const abs = path.join(dir, e.name);
    if (e.isDirectory()) out.push(...walkMd(abs, base));
    else if (/\.md$/i.test(e.name)) out.push(path.relative(base, abs));
  }
  return out.sort();
}

/** Pages publiées : Spec.md (accueil) + tout le Markdown de Produit/, Design/ et Architecture/. */
export function collect() {
  const items = [];
  const push = (rel, out) => {
    const fm = parseFrontmatter(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
    const h1 = fm.body.match(/^#\s+(.+)$/m)?.[1].trim();
    items.push({ out, data: fm.data, body: fm.body, title: fm.data.title || h1 || path.basename(rel, '.md') });
  };
  if (fs.existsSync(path.join(ROOT, 'Spec.md'))) push('Spec.md', 'index.md');
  for (const sec of SECTIONS) {
    for (const rel of walkMd(path.join(ROOT, sec.dir))) {
      const parts = rel.split(path.sep);
      if (['assets', 'api-spec'].includes(parts[0]) || /WorkingLog\.md$/i.test(rel)) continue;
      const out =
        rel === sec.index
          ? `${sec.out}/index.md`
          : `${sec.out}/${parts.map((p, i) => slug(i === parts.length - 1 ? p.replace(/\.md$/i, '') : p)).join('/')}.md`;
      push(path.join(sec.dir, rel), out);
    }
  }
  return items;
}

const SAFE_TAGS = new Set(['designsystem', 'iframe', 'br', 'hr', 'img', 'details', 'summary', 'kbd', 'sub', 'sup']);

/** Évite que « <truc> » ou « {{ x }} » (hors code) soit lu comme du Vue par VitePress. */
export function sanitizeMd(body) {
  let fence = null;
  return body
    .split('\n')
    .map((line) => {
      const f = line.match(/^\s*(```+|~~~+)/);
      if (f) {
        if (!fence) fence = f[1][0];
        else if (f[1][0] === fence) fence = null;
        return line;
      }
      if (fence) return line;
      return line
        .split(/(`[^`]*`)/)
        .map((seg, i) =>
          i % 2
            ? seg
            : seg
                .replace(/<(\/?)([A-Za-z][\w:-]*)/g, (m, sl, name) => (SAFE_TAGS.has(name.toLowerCase()) ? m : `&lt;${sl}${name}`))
                .replace(/\{\{/g, '&#123;&#123;'),
        )
        .join('');
    })
    .join('\n');
}

export function withFrontmatter(item) {
  const data = { ...item.data, title: item.title };
  const fm = Object.entries(data).map(([k, v]) => `${k}: ${JSON.stringify(String(v))}`).join('\n');
  return `---\n${fm}\n---\n\n${sanitizeMd(item.body.replace(/^\s+/, ''))}`;
}
