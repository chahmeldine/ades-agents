import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { canvasTools } from "../server/lib/canvas";

const node = (id: string, type: string, x: number, y: number, w: number, h: number) => ({ id, type, x, y, w, h });

describe("outils canevas des agents", () => {
  it("range les planches avec leur contenu et garde une copie d'origine", async () => {
    const dir = mkdtempSync(join(tmpdir(), "acrom-canvas-"));
    writeFileSync(join(dir, "maquette.acrom"), JSON.stringify({ boards: true, nodes: [node("d", "frame", 0, 0, 1000, 600), node("m", "frame", 2000, 0, 300, 600), node("t", "text", 2010, 10, 50, 20)] }));
    const written = new Set<string>(), run = (name: string, args: object) => canvasTools(dir, written).find((t) => t.name === name)!.run(args as never);
    expect(await run("arrange_boards", { path: "maquette.acrom", groups: [{ title: "Mobile", boards: ["m"] }, { title: "Ordinateur", boards: ["d"] }] })).toBe("2 planches rangées.");
    const doc = JSON.parse(readFileSync(join(dir, "maquette.acrom"), "utf8"));
    const at = (id: string) => doc.nodes.find((n: any) => n.id === id);
    expect([at("t").x - at("m").x, at("t").y - at("m").y]).toEqual([10, 10]);
    expect(at("d").y).toBeGreaterThan(at("m").y + 600);
    expect(JSON.parse(readFileSync(join(dir, ".originaux", "maquette.acrom"), "utf8")).nodes[1].x).toBe(2000);
    expect(canvasTools(dir).map((t) => t.name)).toEqual(["read_canvas", "read_board"]);
  });
});
