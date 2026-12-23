// Génère Architecture/schema-de-donnees.md et .json depuis un schéma Drizzle (PostgreSQL) compilé en JS.
// Config (docs.config.json) : "schema": { "module": "backend/build/db/schema.js", "groups": { "Comptes": ["users"] }, "descriptions": { "users": "..." } }
// Usage : compiler le backend, puis node .docsite/scripts/schema.mjs
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';
import { ROOT, SCHEMA_JSON, loadConfig } from './lib.mjs';

const cfg = loadConfig();
if (!cfg.schema?.module) {
  console.error('Renseigne "schema.module" dans docs.config.json (chemin du schéma Drizzle compilé en JS).');
  process.exit(1);
}
const modulePath = path.resolve(ROOT, cfg.schema.module);
const req = createRequire(modulePath);
const { is } = req('drizzle-orm');
const { PgTable, getTableConfig } = req('drizzle-orm/pg-core');
const schema = await import(pathToFileURL(modulePath).href);

const tables = new Map();
for (const v of Object.values(schema)) if (is(v, PgTable)) { const c = getTableConfig(v); tables.set(c.name, c); }
if (!tables.size) { console.error(`Aucune table PostgreSQL exportée par ${cfg.schema.module}`); process.exit(1); }

const groups = Object.entries(cfg.schema.groups ?? {});
const listed = new Set(groups.flatMap(([, t]) => t));
const rest = [...tables.keys()].filter((t) => !listed.has(t));
if (rest.length) groups.push([groups.length ? 'Autres' : 'Tables', rest]);
const DESC = cfg.schema.descriptions ?? {};

const short = (t) => t.replace('timestamp with time zone', 'timestamptz').replace('[]', '_array').replace(/[^a-zA-Z0-9_]/g, '_');
const jsonType = (col) => {
  const t = col.getSQLType();
  if (t.endsWith('[]')) return { type: 'array' };
  if (col.enumValues?.length) return { type: 'string', enum: col.enumValues };
  if (t === 'uuid') return { type: 'string', format: 'uuid' };
  if (t.startsWith('timestamp')) return { type: 'string', format: 'date-time' };
  if (t === 'date') return { type: 'string', format: 'date' };
  if (t === 'boolean') return { type: 'boolean' };
  if (/^(integer|smallint|bigint|serial|bigserial)/.test(t)) return { type: 'integer' };
  if (/^(real|double|numeric)/.test(t)) return { type: 'number' };
  if (/^jsonb?$/.test(t)) return {};
  return { type: 'string' };
};

const defs = {};
let md = `---
title: "Schéma de données"
group: "Les données"
order: 1
---

# Schéma de données

Tout ce que ${cfg.name} enregistre, table par table : ${tables.size} tables PostgreSQL.

> Cette page est **générée depuis le code** avec \`node .docsite/scripts/schema.mjs\`. Ne pas l'éditer à la main.
>
> Pour un agent : le même schéma en un seul fichier JSON Schema est à [/schema-de-donnees.json](/schema-de-donnees.json).
`;

for (const [group, names] of groups) {
  const present = names.filter((n) => tables.has(n));
  if (!present.length) continue;
  md += `\n## ${group}\n\n\`\`\`mermaid\nerDiagram\n`;
  for (const n of present) {
    const c = tables.get(n);
    const fk = new Set(c.foreignKeys.flatMap((f) => f.reference().columns.map((x) => x.name)));
    const pk = new Set([...c.columns.filter((x) => x.primary).map((x) => x.name), ...c.primaryKeys.flatMap((p) => p.columns.map((x) => x.name))]);
    md += `  ${n} {\n`;
    for (const col of c.columns) {
      const keys = [pk.has(col.name) && 'PK', fk.has(col.name) && 'FK'].filter(Boolean).join(',');
      md += `    ${short(col.getSQLType())} ${col.name}${keys ? ' ' + keys : ''}\n`;
    }
    md += '  }\n';
    for (const f of c.foreignKeys) {
      const r = f.reference();
      md += `  ${getTableConfig(r.foreignTable).name} ||--o{ ${n} : "${r.columns.map((x) => x.name).join(', ')}"\n`;
    }
  }
  md += '```\n';
  for (const n of present) {
    const props = {};
    const required = [];
    for (const col of tables.get(n).columns) {
      props[col.name] = jsonType(col);
      if (col.notNull && !col.hasDefault) required.push(col.name);
    }
    defs[n] = { type: 'object', description: (DESC[n] ?? '').replace(/`/g, ''), properties: props, required };
    md += `\n### ${n}\n\n${DESC[n] ?? ''}\n\n::: details JSON Schema de \`${n}\`\n\`\`\`json\n${JSON.stringify(defs[n], null, 2)}\n\`\`\`\n:::\n`;
  }
}

const dir = path.join(ROOT, 'Architecture');
fs.mkdirSync(dir, { recursive: true });
fs.writeFileSync(path.join(dir, 'schema-de-donnees.md'), md);
fs.writeFileSync(SCHEMA_JSON, JSON.stringify({ $schema: 'https://json-schema.org/draft/2020-12/schema', title: `${cfg.name} : schéma de données`, $defs: defs }, null, 2) + '\n');
const missing = [...tables.keys()].filter((t) => !DESC[t]);
console.log(`✓ ${tables.size} tables → Architecture/schema-de-donnees.md et .json`);
if (missing.length) console.log(`  sans description (à ajouter dans schema.descriptions) : ${missing.join(', ')}`);
