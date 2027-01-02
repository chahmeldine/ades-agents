import { describe, expect, it } from "vitest";
import { build } from "../proto/graph";

const note = (path: string) => ({ path, title: path });
const raw = { nodes: ["Accueil", "A", "B", "C", "Seule"].map(note), edges: [{ from: "Accueil", to: "A" }, { from: "A", to: "Accueil" }, { from: "Accueil", to: "B" }, { from: "Accueil", to: "C" }, { from: "A", to: "Disparue" }] };

describe("graphe des notes", () => {
  it("un trait par paire, aucun vers une note absente, la plus citée est la plus grosse", () => {
    const { nodes, links } = build(raw);
    expect(links.length).toBe(3);
    expect(Math.max(...nodes.map((d) => d.r))).toBe(nodes[0]!.r);
  });
  it("les fichiers cités sont reliés à leur note, les images plus grandes", () => {
    const { nodes, links } = build({ nodes: [note("Logo.md")], files: [{ path: "graphic:logo.svg", title: "logo.svg", file: { space: "graphic", path: "logo.svg" } }], edges: [{ from: "Logo.md", to: "graphic:logo.svg" }] });
    expect([links.length, nodes[1]!.file?.space, nodes[1]!.r > nodes[0]!.r]).toEqual([1, "graphic", true]);
  });
  it("garde la place des notes déjà posées", () => {
    const first = build(raw).nodes;
    first[1]!.x = 321;
    expect(build(raw, first).nodes[1]!.x).toBe(321);
  });
});
