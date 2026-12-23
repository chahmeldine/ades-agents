import { describe, expect, it } from "vitest";
import { merge } from "../proto/merge";

describe("état partagé d'une équipe", () => {
  const base = { pNew: [{ id: "p1", name: "Orbite" }], pGone: [], spNames: { "p1|write": "Textes" }, pSeq: 1 };
  it("garde les projets créés par chacun", () => {
    const mine = { ...base, pNew: [...base.pNew, { id: "p2", name: "Alice" }] };
    const theirs = { ...base, pNew: [...base.pNew, { id: "p3", name: "Bob" }] };
    expect(merge(base, mine, theirs).pNew.map((p: any) => p.name).sort()).toEqual(["Alice", "Bob", "Orbite"]);
  });
  it("garde deux renommages de Spaces différents", () => {
    const out = merge(base, { ...base, spNames: { ...base.spNames, "p1|code": "Code" } }, { ...base, spNames: { "p1|write": "Rédaction" } });
    expect(out.spNames).toEqual({ "p1|write": "Rédaction", "p1|code": "Code" });
  });
  it("une suppression n'est pas annulée par l'autre", () => {
    const out = merge(base, base, { ...base, pNew: [] });
    expect(out.pNew).toEqual([]);
    expect(merge(base, { ...base, spNames: {} }, { ...base, pSeq: 2 }).spNames).toEqual({});
  });
  it("sans base commune, on additionne", () => {
    expect(merge({}, { added: { p1: ["a"] } }, { added: { p2: ["b"] } })).toEqual({ added: { p1: ["a"], p2: ["b"] } });
  });
  it("sur la même valeur, le dernier arrivé l'emporte", () => {
    expect(merge({ t: "a" }, { t: "b" }, { t: "c" })).toEqual({ t: "b" });
  });
});
