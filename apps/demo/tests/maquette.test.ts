// L'app exécute le script de la maquette au démarrage : une faute de syntaxe y donne une erreur 500.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "vitest";

test("le script de la maquette se compile", () => {
  const source = readFileSync(resolve(__dirname, "../../../design/Acrom.dc.html"), "utf8");
  const logic = /<script[^>]*data-dc-script[^>]*>([\s\S]*?)<\/script>/.exec(source)![1]!;
  new Function("DCLogic", `${logic}\nreturn Component;`);
});

/** Les tailles des widgets, telles que l'écran les reçoit : colonnes, rangées, puis la règle des rangées. */
function board(w: Record<string, number[]>, more: object = {}, state: object = {}) {
  const source = readFileSync(resolve(__dirname, "../../../design/Acrom.dc.html"), "utf8");
  const logic = /<script[^>]*data-dc-script[^>]*>([\s\S]*?)<\/script>/.exec(source)![1]!;
  class DCLogic { props = {}; state: any = {}; setState(p: any) { Object.assign(this.state, typeof p === "function" ? p(this.state) : p); } }
  const c = new (new Function("DCLogic", `${logic}\nreturn Component;`)(DCLogic))();
  Object.assign(c.state, { page: "space", project: "orbite", space: "coding", boards: { "orbite:coding": { active: "t1", tabs: [{ id: "t1", name: "A", w, ...more }] } } }, state);
  const show = () => { const v = c.renderVals(); return { ide: [v.wi.c, v.wi.r], term: [v.wt.c, v.wt.r], web: [v.ww.c, v.ww.r], rows: v.gtr, v }; };
  return { show };
}
test("un widget seul prend toute la place, et le partage se refait à chaque ajout ou retrait", () => {
  const b = board({ ide: [7, 4], term: [7, 2], web: [5, 6] });
  expect(b.show()).toMatchObject({ ide: [6, 2], term: [6, 1], web: [6, 1] });
  b.show().v.wt.x();
  expect(b.show()).toMatchObject({ ide: [6, 1], web: [6, 1], rows: "repeat(1, minmax(0, 1fr))" });
  b.show().v.ww.x();
  expect(b.show().ide).toEqual([12, 1]);
  b.show().v.wmOptions.find((o: any) => o.label === "Terminal").pick();
  expect(b.show()).toMatchObject({ ide: [6, 1], term: [6, 1] });
  expect(board({ ide: [7, 4], web: [5, 6] }, { s: [9, 50] }).show()).toMatchObject({ ide: [9, 1], web: [3, 1] });
  expect(board({ ide: [7, 4], web: [5, 6] }, {}, { wNarrow: true }).show()).toMatchObject({ ide: [12, 1], web: [12, 1] });
});
test("dans ADES SYSTEM, Coding s'ouvre sur son accueil en page entière, et chaque projet a son onglet", () => {
  const b = board({}, {}, { boards: {}, reel: true }), names = () => b.show().v.tabsList.map((t: any) => t.name);
  expect(names()).toEqual(["Accueil"]);
  expect(b.show().v).toMatchObject({ tabHome: true, tabWork: false, avecW: false, tabNow: { id: "accueil", home: true } });
  b.show().v.openTab({ id: "app:web", name: "web", dir: "web" });
  expect(b.show().v).toMatchObject({ tabHome: false, tabWork: true, avecW: true, onIde: true, onTerm: true, onWeb: true, tabNow: { id: "app:web", dir: "web" } });
  b.show().v.openTab({ id: "app:api", name: "api", dir: "api" });
  b.show().v.openTab({ id: "app:web", name: "web", dir: "web" });
  expect(names()).toEqual(["Accueil", "web", "api"]);
  expect(b.show().v.tabsList.map((t: any) => t.canClose)).toEqual([false, true, true]);
  b.show().v.tabsList[1].close();
  expect([names(), b.show().v.tabHome]).toEqual([["Accueil", "api"], true]);
});
