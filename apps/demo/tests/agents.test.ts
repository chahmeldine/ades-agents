// La page Agents et le détail d'une mission, dans un vrai projet : rien d'inventé, et aucune fiche ne casse la page.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "vitest";
import { agentOf, skillsOf } from "../proto/models";

const source = readFileSync(resolve(__dirname, "../../../design/Acrom.dc.html"), "utf8");
const logic = /<script[^>]*data-dc-script[^>]*>([\s\S]*?)<\/script>/.exec(source)![1]!;
function real(state: object = {}) {
  class DCLogic { props = {}; state: any = {}; setState(p: any) { Object.assign(this.state, typeof p === "function" ? p(this.state) : p); } }
  const c = new (new Function("DCLogic", `${logic}\nreturn Component;`)(DCLogic))();
  Object.assign(c.state, { reel: true, page: "project", sub: "agents", project: "orbite", pNew: [{ id: "orbite", name: "Orbite", blurb: "Essai", spaces: ["coding"], agents: [], files: [] }], realMis: [], realHist: [], realExt: [] }, state);
  return c;
}
const agReal = { orbite: { levels: { two: { name: "gpt-6.2-astra" }, three: { name: "gpt-6.2-sol" }, four: { name: "gpt-6.1-terra" }, five: { name: "claude-haiku" } }, own: [{ space: "coding", level: "four", model: { id: "openai/gpt-6-luna", name: "GPT-6 Luna", effort: "low" } }], skills: [{ id: "tableaux", name: "tableaux" }] } };
const value = (rows: any[], label: string) => rows.find((r) => r.label === label)?.value;

test("un Space s'ouvre au clic et montre sa hiérarchie, une fiche s'ouvre pour chaque agent", () => {
  const c = real({ agReal });
  expect(c.renderVals().agHasSel).toBe(false);
  c.setState({ agTeam: "coding" });
  const v = c.renderVals();
  expect(v.agSel1.rangs.map((g: any) => g.agents.map((a: any) => a.name.split("-")[0]))).toEqual([["THREE"], ["FOURTH"], ["FIVE", "SIX"]]);
  for (const a of [v.agChief, ...v.agSel1.rangs.flatMap((g: any) => g.agents)]) {
    a.open();
    const f = c.renderVals();
    expect(f.agOpen).toBe(true);
    expect(value(f.agRows, "Modèle utilisé")).toBe(a.mdl);
  }
  expect(c.renderVals().agCanChg).toBe(false); // SIX : du code, pas de modèle à changer
  c.setState({ agSel: "coding|1" });
  const four = c.renderVals();
  expect([value(four.agRows, "Modèle utilisé"), value(four.agRows, "Choix"), value(four.agRows, "Réflexion"), four.agIsOv]).toEqual(["GPT-6 Luna", "Choisi par toi pour cet agent", "Faible", true]);
});

test("sans réponse du moteur, la fiche s'ouvre quand même", () => {
  expect(real({ agSel: "coding|0" }).renderVals().agRows.length).toBeGreaterThan(5);
});

test("la clé d'une fiche donne le Space et le niveau", () => {
  expect(["two|0", "a~1|0", "a~1|1", "a~1|five", "a~1|six"].map(agentOf)).toEqual([{ space: "", level: "two" }, { space: "a~1", level: "three" }, { space: "a~1", level: "four" }, { space: "a~1", level: "five" }, null]);
});

test("les skills d'un agent : sa fiche, sinon la règle commune, sinon tous", () => {
  const rule = (project: string, space: string, level: string, skill: string, given: number) => ({ project, space, level, skill, given });
  const real = { skills: [{ id: "a", name: "A" }, { id: "b", name: "B" }], skillRules: [rule("", "", "", "b", 0), rule("p", "coding", "four", "b", 1), rule("p", "coding", "four", "a", 0)] };
  const ids = (space: string, level: string) => skillsOf(real, { space, level }).map((k) => k.id);
  expect([ids("coding", "four"), ids("coding", "three"), skillsOf(undefined, { space: "x", level: "four" })]).toEqual([["b"], ["a"], []]);
});

test("le détail dit qui a fait, qui a évalué, et sur quels critères", () => {
  const u = (agent: string, model: string, step: string) => ({ agent, model, step, tools: {}, tokens_in: 1, tokens_out: 1 });
  const detail = { created: "2027-01-01T10:00:00Z", ended: "2027-01-01T10:02:05Z", seconds: 125, executor: "FOURTH-Producteur", verifier: "THREE-Web", answers: 0, timeline: [], total: {},
    usage: [u("THREE-Web", "gpt-6.2-sol", "plan"), u("FOURTH-Producteur", "gpt-6.1-terra", "produce"), u("THREE-Web", "gpt-6.2-sol", "verify")], skills: [{ agent: "FOURTH-Producteur", id: "perso-essai" }],
    attempts: [{ n: 1, seconds: 60, tokens: 2, result: "refused", reason: "vide" }, { n: 2, seconds: 65, tokens: 2, result: "passed" }],
    reviews: [{ attempt: 1, verdict: "FAIL", reason: "vide", criteria: [] }, { attempt: 2, verdict: "PASS", reason: "", criteria: [{ id: "x", requirement: "Le fichier existe", verifier: "SIX", verdict: "PASS", evidence: "" }] }] };
  const c = real({ sub: "history", realHist: [["orbite", "coding", "Écrire", "Codeur", "1 janv. 2027 · 10h00", "done"]], realExt: [["1 janv. · 10h00", "1 janv. · 10h02", "2 min", "Toi", 0, 0, null, detail]] });
  const row = c.renderVals().hDays.flatMap((d: any) => d.rows)[0];
  row.info();
  const v = c.renderVals(), rows = v.msnRows;
  expect(v.msnOn).toBe(true);
  expect([value(rows, "Durée"), value(rows, "Boucles"), value(rows, "Le fichier existe"), value(rows, "Verdict"), value(rows, "Skills")]).toEqual(["2 min 5 s", "2, dont 1 reprise", "Réussi · SIX", "Réussi", "essai"]);
  expect(rows.filter((r: any) => r.label === "Agent").map((r: any) => r.value)).toEqual(["FOURTH-Producteur", "THREE-Web", "SIX"]);
  expect(rows.filter((r: any) => r.label === "Modèle").map((r: any) => r.value)).toEqual(["GPT-6.1 Terra", "GPT-6.2 Sol", "Code, sans modèle"]);
});
