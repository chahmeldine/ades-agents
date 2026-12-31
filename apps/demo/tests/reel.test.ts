// La vraie application (avec le moteur) ne doit montrer aucune donnée d'exemple de la maquette.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";

const source = readFileSync(resolve(__dirname, "../../../design/Acrom.dc.html"), "utf8");
const code = /<script[^>]*data-dc-script[^>]*>([\s\S]*?)<\/script>/.exec(source)![1]!;
class DCLogic { props = {}; state: any = {}; setState(p: any) { Object.assign(this.state, typeof p === "function" ? p(this.state) : p); } }
const Component = new Function("DCLogic", `${code}\nreturn Component;`)(DCLogic);

const EXEMPLES = /Orbite|Pagina|Bavard|Lunaire|Awa Diop|Yann Petit|Moussa|Inès|Camille|Alex|factures\.csv|profil\.vue|PR #42|cgu-v3|logo\.svg|FOURTH-Relecteur|erreur 500|★/i;
const PAGES: [string, object][] = [
  ["vue d'ensemble", { page: "overview" }], ["dépenses", { page: "overview", ovTab: "cost" }], ["activité", { page: "overview", ovTab: "act" }], ["objectifs", { page: "overview", ovTab: "goal" }],
  ["projets", { page: "projects" }], ["nouveau projet", { page: "newproject" }], ["fichiers", { page: "files" }], ["vault", { page: "vault", vsec: [] }],
  ["store", { page: "store" }], ["historique", { page: "history" }], ["réglages", { page: "settings" }], ["équipe", { page: "settings", stab: "team" }],
];
const PROJET = { pNew: [{ id: "p1", name: "Essai", blurb: "Essai", spaces: ["coding", "graphic", "knowledge"], origin: ["une page de bienvenue"], files: [], agents: [["Codeur", "coding", "Écrit le code.", ""]] }], project: "p1", page: "project" };
for (const sub of ["overview", "live", "docs", "flow", "agents", "brief", "links", "history", "stats", "vault", "monitor", "review", "conn"]) PAGES.push([`projet ${sub}`, { ...PROJET, sub }]);
for (const space of ["coding", "graphic", "knowledge"]) PAGES.push([`space ${space}`, { ...PROJET, page: "space", space }]);

// Tout le texte affiché, avec l'endroit d'où il vient.
function textes(v: any, path = "", seen = new Set()): [string, string][] {
  if (typeof v === "string") return [[path, v]];
  if (!v || typeof v !== "object" || seen.has(v)) return [];
  seen.add(v);
  return Object.entries(v).flatMap(([k, x]) => textes(x, `${path}.${k}`, seen));
}

describe("vraie application", () => {
  for (const [nom, etat] of PAGES)
    it(`${nom} : aucune donnée d'exemple`, () => {
      const c = new Component();
      Object.assign(c.state, { reel: true }, structuredClone(etat));
      expect(textes(c.renderVals()).filter(([, t]) => EXEMPLES.test(t)).slice(0, 8)).toEqual([]);
    });
});

describe("vraie application : pas de faux écran", () => {
  const gabarit = source.slice(0, source.indexOf("data-dc-script"));
  const vals = (etat: object) => { const c = new Component(); Object.assign(c.state, { reel: true }, etat); return c.renderVals(); };

  it("le balisage ne nomme personne", () => expect(gabarit.match(/Salut Alex|>A<\/button>/g)).toBeNull());
  it("les réglages ne montrent que ce qui marche", () => {
    const v = vals({ page: "settings", setTab: "account" });
    expect(v.setTabs).toEqual([]);
    expect(v.setAcc).toBe(false);
    expect(v.setRows.map((r: any) => r.label)).toEqual(["Langue"]);
  });
});
