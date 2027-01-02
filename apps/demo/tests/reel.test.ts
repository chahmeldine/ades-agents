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

it("l'historique s'affiche même si le projet de la tâche a été retiré", () => {
  const c = new Component();
  Object.assign(c.state, { reel: true, page: "history", realHist: [["parti", "", "Lancer la page", "", "1 janv. 2027 · 10h00", "done"]], realExt: [["", "", "", "Toi", 0, 0, null, null]] });
  expect(() => c.renderVals()).not.toThrow();
});

describe("vraie application : pas de faux écran", () => {
  const gabarit = source.slice(0, source.indexOf("data-dc-script"));
  const vals = (etat: object) => { const c = new Component(); Object.assign(c.state, { reel: true }, etat); return c.renderVals(); };
  it("seuls Coding, Office et Custom ont des widgets", () => {
    const avec = (space: string) => { const v = vals({ ...structuredClone(PROJET), page: "space", space }); return [v.avecW, v.isPlein || v.isDesign]; };
    expect(vals({ ...structuredClone(PROJET), page: "space", space: "image" }).tabAddShow).toBe(true);
    // Ils s'ouvrent sur leur accueil, sans widget ; les widgets sont dans l'onglet d'un projet ou d'un fichier.
    for (const space of ["coding", "write", "custom"]) {
      expect([space, ...avec(space)]).toEqual([space, false, false]);
      const v = vals({ ...structuredClone(PROJET), page: "space", space, boards: { [`${PROJET.project}:${space}`]: { active: "t", tabs: [{ id: "accueil", name: "Accueil", home: 1, w: {} }, { id: "t", name: "Ouvert", w: { read: [12, 6] } }] } } });
      expect([space, v.avecW, v.tabWork]).toEqual([space, true, true]);
    }
    for (const space of ["knowledge", "marketing", "image", "3d", "movie", "audio"]) expect([space, ...avec(space)]).toEqual([space, false, true]);
  });

  it("le fil d'Ariane dit toujours où l'on est", () => {
    const fil = (etat: object) => vals(etat).crumbs.map((c: any) => c.label).join(" / ");
    expect(fil({ page: "projects" })).toBe("Projets");
    expect(fil({ page: "newproject" })).toBe("Conversations avec ONE");
    expect(fil({ page: "vault", vsec: [] })).toBe("Vault");
    expect(fil({ ...PROJET, sub: "overview" })).toBe("Projets / Essai");
    expect(fil({ ...PROJET, sub: "flow" })).toBe("Projets / Essai / Spaces");
    expect(fil({ ...PROJET, page: "space", space: "graphic", spNames: { "p1|graphic": "Les couleurs" } })).toBe("Projets / Essai / Les couleurs");
  });
  it("un projet se crée avec ONE, pas à la main", () => expect(gabarit).not.toMatch(/à la main<\/span>|createByHand|acrom-manual/));
  it("le Vault range les secrets et les identifiants dans deux carrés, chacun avec son bouton", () => {
    const vsec = [{ id: 1, name: "GITHUB_TOKEN", level: "account", project: "", space: "" }, { id: 2, name: "NAV_X", type: "login", label: "x.example", user: "moi", url: "https://x.example", level: "account", project: "", space: "" }];
    const carres = (etat: object) => vals({ page: "vault", vsec, ...etat }).vCards;
    expect(carres({}).map((b: any) => [b.label, b.rows.map((r: any) => r.shown), b.hasImp, b.open])).toEqual([["Secrets", ["GITHUB_TOKEN"], false, false], ["Identifiants de connexion", ["x.example"], true, false]]);
    // Le formulaire s'ouvre dans le carré dont on a cliqué le bouton.
    expect(carres({ vm: "add", vkind: "key" }).map((b: any) => b.open)).toEqual([true, false]);
    expect(carres({ vm: "add", vkind: "login" }).map((b: any) => b.open)).toEqual([false, true]);
    expect(vals({ page: "vault", vsec, vm: "add", vkind: "key" }).vKinds.map((k: any) => k.label)).toEqual(["Écrire un secret", "En coller plusieurs", "Fichier .env"]);
  });
  it("le balisage ne nomme personne", () => expect(gabarit.match(/Salut Alex|>A<\/button>/g)).toBeNull());
  it("les réglages ne montrent que ce qui marche", () => {
    const v = vals({ page: "settings", setTab: "account" });
    expect(v.setTabs).toEqual([]);
    expect(v.setAcc).toBe(false);
    expect(v.setRows.map((r: any) => r.label)).toEqual(["Langue"]);
  });
});
