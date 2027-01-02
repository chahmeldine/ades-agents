// pages/*.dc.html -> dist/ : chaque page est écrite en HTML complet, puis reprise par Vue dans le navigateur.
import { cp, mkdir, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { build } from "esbuild";
import { parseDocument } from "htmlparser2";

const root = new URL(".", import.meta.url), at = (p) => new URL(p, root);
const SITE = process.env.SITE_URL || (process.env.VERCEL_PROJECT_PRODUCTION_URL ? `https://${process.env.VERCEL_PROJECT_PRODUCTION_URL}` : "");
const ABOUT = "ADES est un environnement agentique open source : des agents créent vos projets, leurs Spaces et leurs fichiers, et vous gardez la main.";
const text = (n) => n.data ?? (n.children ?? []).map(text).join("");
const find = (n, test) => { if (test(n)) return n; for (const c of n.children ?? []) { const f = find(c, test); if (f) return f; } return null; };

/** Découpe une page : titre, styles (remontés dans <head>), arbre et logique. */
export function parsePage(source) {
  const doc = parseDocument(source, { lowerCaseTags: false, lowerCaseAttributeNames: false, recognizeSelfClosing: true });
  const styles = [];
  const clean = (nodes) => nodes.flatMap((n) => {
    if (n.type === "text") return n.data.trim() || /^ +$/.test(n.data) ? [n.data] : [];
    if (n.type === "style" || n.name === "style") { styles.push(text(n)); return []; }
    if (n.type !== "tag" || n.name === "helmet") return [];
    return [[n.name, Object.fromEntries(Object.entries(n.attribs).filter(([k]) => !k.startsWith("hint-"))), clean(n.children)]];
  });
  const xdc = find(doc, (n) => n.name === "x-dc"), helmet = find(xdc, (n) => n.name === "helmet");
  styles.push(text(find(helmet, (n) => n.name === "style")));
  return {
    title: text(find(doc, (n) => n.name === "title")),
    font: find(helmet, (n) => n.name === "link").attribs.href,
    tree: clean(xdc.children), styles,
    logic: text(find(doc, (n) => n.attribs && "data-dc-script" in n.attribs)),
  };
}

export async function buildSite() {
  const out = at("dist/"), tmp = at(".build/");
  await Promise.all([rm(out, { recursive: true, force: true }), rm(tmp, { recursive: true, force: true })]);
  await mkdir(tmp, { recursive: true });
  const names = (await readdir(at("pages/"))).filter((f) => f.endsWith(".dc.html")).map((f) => f.slice(0, -8));
  const pages = {};
  for (const name of names) {
    const p = pages[name] = parsePage(await readFile(at(`pages/${name}.dc.html`), "utf8"));
    await writeFile(new URL(`${name}.page.mjs`, tmp), `import { createPage, DCLogic } from "../runtime.mjs";\n${p.logic}\nexport default () => createPage(${JSON.stringify(p.tree)}, Component);\n`);
    await writeFile(new URL(`${name}.mjs`, tmp), `import page from "./${name}.page.mjs";\npage().mount("#page");\n`);
  }
  const { metafile } = await build({
    entryPoints: names.map((n) => ({ in: new URL(`${n}.mjs`, tmp).pathname.replace(/^\/([A-Z]:)/i, "$1").replace(/%20/g, " "), out: n })),
    outdir: "dist/js", absWorkingDir: process.cwd() === root.pathname ? undefined : decodeURIComponent(root.pathname).replace(/^\/([A-Z]:)/i, "$1"),
    bundle: true, minify: true, splitting: true, format: "esm", target: "es2022", entryNames: "[name]-[hash]", chunkNames: "commun-[hash]", metafile: true,
    define: { "process.env.NODE_ENV": '"production"', __VUE_OPTIONS_API__: "true", __VUE_PROD_DEVTOOLS__: "false", __VUE_PROD_HYDRATION_MISMATCH_DETAILS__: "false" },
  });
  await cp(at("public/"), out, { recursive: true });
  const { renderToString } = await import("vue/server-renderer");
  for (const name of names) {
    const p = pages[name], path = name === "index" ? "" : name;
    const js = Object.entries(metafile.outputs).find(([, o]) => o.entryPoint?.endsWith(`.build/${name}.mjs`))[0].replace(/^dist/, "");
    const body = await renderToString((await import(pathToFileURL(new URL(`${name}.page.mjs`, tmp).pathname.replace(/^\/([A-Z]:)/i, "$1")).href)).default());
    await mkdir(new URL(path ? `${path}/` : "./", out), { recursive: true });
    await writeFile(new URL(`${path ? `${path}/` : ""}index.html`, out), `<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${p.title}</title>
<meta name="description" content="${ABOUT}">
<meta property="og:title" content="${p.title}">
<meta property="og:description" content="${ABOUT}">
<meta property="og:type" content="website">${SITE ? `\n<meta property="og:image" content="${SITE}/partage.jpg">\n<link rel="canonical" href="${SITE}/${path}">` : ""}
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="/logo.svg" type="image/svg+xml">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link rel="stylesheet" href="${p.font.replace(/&/g, "&amp;")}">
<style>${p.styles.join("\n")}</style>
<script type="module" src="${js}"></script>
</head>
<body><div id="page">${body}</div></body>
</html>
`);
  }
  await rm(tmp, { recursive: true, force: true });
  return names;
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) console.log(`Pages : ${(await buildSite()).join(", ")}`);
