import assert from "node:assert/strict";
import { access, readdir, readFile } from "node:fs/promises";
import { test } from "node:test";
import { buildSite } from "./build.mjs";

const names = await buildSite();
const pages = Object.fromEntries(await Promise.all(names.map(async (n) => [n, await readFile(new URL(`dist/${n === "index" ? "" : `${n}/`}index.html`, import.meta.url), "utf8")])));

test("les quatre pages sont complètes sans JavaScript", () => {
  assert.deepEqual(names.sort(), ["enginops", "glossaire", "index", "telecharger"]);
  for (const html of Object.values(pages)) { assert.match(html, /<h1/); assert.doesNotMatch(html, /\{\{|<sc-|\[object|undefined/); }
});
test("chaque lien et chaque image du site existe", async () => {
  for (const html of Object.values(pages)) for (const [, url] of html.matchAll(/(?:href|src)="(\/[^"#]*)/g))
    await access(new URL(`dist${url}${/\.\w+$/.test(url) ? "" : `${url === "/" ? "" : "/"}index.html`}`, import.meta.url));
});
test("les dix Spaces ont leur capture", async () => {
  assert.equal(new Set([...pages.index.matchAll(/\/captures\/([\w]+)\.webp/g)].map((m) => m[1])).size, 11);
  assert.equal((await readdir(new URL("dist/captures/", import.meta.url))).length, 11);
});
test("plus rien de factice ni de périmé", () => {
  assert.doesNotMatch(Object.values(pages).join(""), /_blob|dc\.html|Accès privé|encore privé|WSL/);
});
