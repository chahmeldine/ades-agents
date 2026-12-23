// Assemble .docsite/.build/site : thème + pages + menu + logos + tokens + Swagger.
import fs from 'node:fs';
import path from 'node:path';
import { ENGINE, ROOT, SECTIONS, OPENAPI_FILE, SCHEMA_JSON, loadConfig, collect, withFrontmatter } from './lib.mjs';

const write = (file, content) => {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, content);
};

function buildNav(items, hasApi) {
  const nav = [];
  const sidebar = {};
  const link = (p) => '/' + p.out.replace(/index\.md$/, '').replace(/\.md$/, '');
  const rank = (p) => Number(p.data?.order ?? (p.out.endsWith('/index.md') ? -1 : 999));

  for (const sec of SECTIONS) {
    const pages = items
      .filter((i) => i.out.startsWith(`${sec.out}/`))
      .sort((x, y) => rank(x) - rank(y) || x.title.localeCompare(y.title));
    if (!pages.length) continue;
    const groups = new Map();
    for (const p of pages) {
      const g = p.data?.group || sec.label;
      if (!groups.has(g)) groups.set(g, []);
      groups.get(g).push({ text: p.title, link: link(p) });
    }
    sidebar[`/${sec.out}/`] = [...groups].map(([text, list]) => ({ text, items: list }));
  }

  const has = (out) => items.some((i) => i.out === out);
  const add = (cond, text, link, activeMatch) => cond && nav.push({ text, link, activeMatch });
  add(has('index.md'), 'Présentation', '/', '^/$');
  add(sidebar['/produit/'], 'Produit', '/produit/', '^/produit/(?!changelog|historique)');
  add(has('produit/changelog.md'), 'Changelog', '/produit/changelog', '^/produit/changelog');
  add(has('produit/historique.md'), 'Historique', '/produit/historique', '^/produit/historique');
  add(sidebar['/design/'], 'Design', '/design/', '^/design/');
  add(sidebar['/architecture/'], 'Architecture', '/architecture/', '^/architecture/(?!tests)');
  add(hasApi, 'API', '/api/', '^/api/');
  add(has('architecture/tests.md'), 'Tests', '/architecture/tests', '^/architecture/tests');
  return { nav, sidebar };
}

function copyIfExists(rel, dest) {
  if (!rel) return false;
  const src = path.join(ROOT, rel);
  if (!fs.existsSync(src)) {
    console.warn(`! fichier introuvable, ignoré : ${rel}`);
    return false;
  }
  fs.mkdirSync(path.dirname(dest), { recursive: true });
  fs.copyFileSync(src, dest);
  return true;
}

export function prepare() {
  const cfg = loadConfig();
  const items = collect();
  if (!items.length) throw new Error('Aucune page : il faut au moins Spec.md, ou du Markdown dans Produit/, Design/ ou Architecture/');

  const build = path.join(ENGINE, '.build');
  fs.rmSync(build, { recursive: true, force: true });
  const site = path.join(build, 'site');
  fs.cpSync(path.join(ENGINE, 'vitepress'), site, { recursive: true });
  const docs = path.join(site, 'docs');
  const pub = path.join(docs, 'public');

  for (const it of items) write(path.join(docs, it.out), withFrontmatter(it));
  for (const sec of SECTIONS) {
    const assets = path.join(ROOT, sec.dir, 'assets');
    if (fs.existsSync(assets)) fs.cpSync(assets, path.join(docs, sec.out, 'assets'), { recursive: true });
  }

  copyIfExists('install.sh', path.join(pub, 'install.sh')); // l'installation en une commande

  const brand = { ...cfg.brand };
  for (const k of ['logo', 'icon']) {
    if (!brand[k]) continue;
    const name = k + path.extname(brand[k]);
    brand[k] = copyIfExists(brand[k], path.join(pub, 'brand', name)) ? `/brand/${name}` : null;
  }

  const tokens = path.join(site, '.vitepress', 'theme', 'tokens.json');
  if (!(cfg.tokens && copyIfExists(cfg.tokens, tokens))) write(tokens, '{}');
  if (fs.existsSync(SCHEMA_JSON)) copyIfExists(path.relative(ROOT, SCHEMA_JSON), path.join(pub, 'schema-de-donnees.json'));

  const base = cfg.base.endsWith('/') ? cfg.base : cfg.base + '/';
  const hasApi = fs.existsSync(OPENAPI_FILE);
  if (hasApi) {
    const spec = base + 'api/openapi.json';
    fs.mkdirSync(path.join(pub, 'api'), { recursive: true });
    fs.copyFileSync(OPENAPI_FILE, path.join(pub, 'api', 'openapi.json'));
    const conf = JSON.stringify({
      darkMode: brand.appearance === 'dark',
      hideDarkModeToggle: true,
      hideTestRequestButton: true,
      hideClientButton: true,
      showDeveloperTools: 'never',
      agent: { disabled: true },
      telemetry: false,
    });
    write(
      path.join(pub, 'api', 'reference.html'),
      `<!doctype html><html><head><meta charset="utf-8"><title>API</title></head><body>
<script id="api-reference" data-url="${spec}" data-configuration='${conf}'></script>
<script src="https://cdn.jsdelivr.net/npm/@scalar/api-reference"></script>
</body></html>
`,
    );
    write(
      path.join(docs, 'api', 'index.md'),
      [
        '---', 'title: "API"', 'sidebar: false', 'aside: false', 'pageClass: api-page', '---', '',
        "# API : le contrat d'interface", '',
        "Tout ce que l'application peut demander au serveur, route par route (Swagger / OpenAPI) : ce qu'il faut envoyer, et ce qui revient. Décrit d'après les routes du serveur et leurs schémas de validation.", '',
        `<a href="${base}api/reference.html" target="_blank">Ouvrir en plein écran</a> · <a href="${spec}" target="_blank">Télécharger le fichier OpenAPI</a>`, '',
        `<iframe src="${base}api/reference.html" class="api-frame"></iframe>`, '',
      ].join('\n'),
    );
  }

  const url = (o) => (cfg.siteUrl ? cfg.siteUrl.replace(/\/$/, '') + '/' + o : o);
  write(
    path.join(pub, 'llms.txt'),
    `# ${cfg.name}\n\n> ${cfg.description}\n\n## Docs\n\n` +
      items.map((i) => `- [${i.title}](${url(i.out.replace(/index\.md$/, '').replace(/\.md$/, ''))})`).join('\n') +
      (hasApi ? `\n\n## API\n\n- [OpenAPI](${url('api/openapi.json')})\n` : '\n'),
  );
  write(path.join(pub, 'llms-full.txt'), `# ${cfg.name}\n\n> ${cfg.description}\n` + items.map((i) => `\n\n---\n\n${i.body.trim()}\n`).join(''));

  write(path.join(site, 'site.json'), JSON.stringify({ ...cfg, base, brand, ...buildNav(items, hasApi) }, null, 2));
  console.log(`✓ ${items.length} pages${hasApi ? ' + API' : ''}`);
  return { site };
}
