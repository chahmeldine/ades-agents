import { describe, expect, it } from "vitest";
import { matters, painted, parts, resized, sizes, STARTERS, watertight } from "../components/editors/sculta";

const script = `units("mm")
dents = 12 # Nombre de dents
_anneau = torus(10, 2, segs=96, at=(50, 0, 12))
pot = cyl(4, 9, segs=96)
  | shell(0.3, open_top=true) # box(1,2,3)
  | cut(cyl(1.5, 20)) | mat("verre, fin", color=(0.53,0.27,0.18), roughness=0.3, emissive=(1, 0, 0))
nu = union([box(1, a*2, 3), _anneau])
pot`;
describe("curseurs d'un script Sculta", () => {
  it("trouve les instructions, même sur plusieurs lignes", () => expect(parts(script).map((p) => p.name)).toEqual(["dents", "_anneau", "pot", "nu"]));
  it("fait une dimension de chaque nombre, sans lire les commentaires", () => {
    expect(sizes(script).map((s) => `${s.part}|${s.label}|${s.value}`)).toEqual(["|Nombre de dents|12", "Anneau|Rayon de l'anneau|10", "Anneau|Épaisseur|2", "Pot|Rayon|4", "Pot|Hauteur|9", "Pot|Épaisseur de paroi|0.3", "Pot|Rayon (creux)|1.5", "Pot|Hauteur (creux)|20", "Nu|Largeur|1", "Nu|Hauteur|3"]);
    expect(new Set(sizes(script).map((s) => s.key)).size).toBe(10);
  });
  it("change un seul nombre", () => {
    const s = sizes(script).find((x) => x.label === "Rayon (creux)")!;
    expect(resized(script, s, 2.25)).toBe(script.replace("cyl(1.5, 20)", "cyl(2.25, 20)"));
    expect(resized(script, sizes(script)[0]!, 14.4)).toContain("dents = 14 #");
  });
  it("change la matière en gardant le reste", () => {
    expect(matters(script).map((m) => m.part)).toEqual(["pot", "nu"]);
    const one = painted(script, "pot", { metallic: 1 });
    expect(one).toContain('mat("verre, fin", emissive=(1, 0, 0), color=(0.53, 0.27, 0.18), metallic=1, roughness=0.3)');
    expect(one).toContain("# box(1,2,3)");
    expect(painted(script, "", { color: [1, 0, 0] })).toContain('nu = union([box(1, a*2, 3), _anneau]) | mat("nu", color=(1, 0, 0), metallic=0, roughness=0.5)');
    expect(matters(painted(script, "pot", { alpha: 0.4 }))[0]!.alpha).toBe(0.4);
  });
  it("chaque modèle de départ a ses curseurs et sa matière", () => { for (const [, s] of STARTERS) { expect(sizes(s).length).toBeGreaterThan(3); expect(matters(s).length).toBeGreaterThan(0); } });
  it("reconnaît un volume fermé", () => {
    const p = [[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1]], f = [[0, 2, 1], [0, 1, 3], [1, 2, 3], [0, 3, 2]];
    const flat = (faces: number[][]) => Float32Array.from(faces.flat().flatMap((i) => p[i]!));
    expect([watertight(flat(f)), watertight(flat(f.slice(1)))]).toEqual([true, false]);
  });
});
