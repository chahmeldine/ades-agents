import { describe, expect, it } from "vitest";
import { combine, flip, fromPath, insertAt, outline, parsePath, pathBox, rub, setPath, smooth, starPath, writePath } from "../components/editors/vector";
import { copies, dashOf, filterOf, type Adjust } from "../components/editors/design";
import { toSvg } from "../proto/export";

const rect = (x: number, y: number, w = 100, h = 100, more = {}) => ({ id: `${x}-${y}`, type: "rect", x, y, w, h, ...more }) as any;

describe("dessin vectoriel", () => {
  it("relit un tracé, ses courbes et ses arcs, et l'écrit pareil", () => {
    const d = "M0 0C10 0 20 10 20 20L0 20Z";
    expect(writePath(parsePath(d))).toBe(d);
    expect(pathBox("M0 10A10 10 0 0 1 20 10A10 10 0 0 1 0 10Z")).toEqual({ x: 0, y: 0, w: 20, h: 20 });
  });
  it("unit, soustrait, garde le commun", () => {
    const a = rect(0, 0), b = rect(50, 0);
    expect(pathBox(combine([a, b], "unite"))).toEqual({ x: 0, y: 0, w: 150, h: 100 });
    expect(pathBox(combine([a, b], "subtract"))).toEqual({ x: 0, y: 0, w: 50, h: 100 });
    expect(pathBox(combine([a, b], "intersect"))).toEqual({ x: 50, y: 0, w: 50, h: 100 });
    expect(parsePath(combine([a, b], "exclude")).length).toBe(2);
    expect(combine([rect(0, 0), rect(500, 0)], "intersect")).toBe("");
  });
  it("tient compte de la rotation et de la taille affichée", () => {
    const b = pathBox(combine([rect(100, 0, 40, 20, { rotation: 90 }), rect(100, 0, 40, 20, { rotation: 90 })], "unite"));
    expect(b).toEqual({ x: 80, y: 0, w: 20, h: 40 });
    const p = { ...fromPath("M0 0H10V10H0Z"), x: 5, y: 5, w: 20, h: 20 } as any;
    expect(pathBox(combine([p, p], "unite"))).toEqual({ x: 5, y: 5, w: 20, h: 20 });
  });
  it("déplacer un point ne déplace pas la forme", () => {
    const n = setPath(rect(10, 10), "M-20 0H100V100H0Z");
    expect([n.type, n.x, n.y, n.w, n.h, n.view]).toEqual(["path", -10, 10, 120, 100, [-20, 0, 120, 100]]);
    const e = setPath({ ...rect(10, 10), type: "ellipse" }, outline({ ...rect(10, 10), type: "ellipse" }));
    expect([e.x, e.y, e.w, e.h]).toEqual([10, 10, 100, 100]);
  });
  it("la gomme coupe une forme en deux", () => {
    const cut = rub(rect(0, 0), [50, -20, 50, 60, 50, 120], 10);
    expect(parsePath(cut).length).toBe(2);
    expect(pathBox(cut)).toEqual({ x: 0, y: 0, w: 100, h: 100 });
  });
  it("ajoute un point sans changer la courbe, lisse un trait à main levée", () => {
    expect(parsePath(insertAt("M0 0L100 0", 40, 3))[0]!.pts.map((p) => p.x)).toEqual([0, 40, 100]);
    const wave = Array.from({ length: 80 }, (_, i) => [i * 3, Math.sin(i / 8) * 40]).flat();
    expect(parsePath(smooth(wave))[0]!.pts.length).toBeLessThan(15);
  });
  it("polygone et étoile remplissent leur cadre", () => {
    expect(parsePath(starPath(6, 0))[0]!.pts.length).toBe(6);
    expect(parsePath(starPath(5, 50))[0]!.pts.length).toBe(10);
    expect(pathBox(starPath(5, 50))).toEqual({ x: 0, y: 0, w: 100, h: 100 });
  });
  it("retourner deux fois remet tout en place", () => {
    const list = [rect(0, 0, 40, 20, { rotation: 30 }), { ...rect(200, 50), ...fromPath("M0 0L50 0L0 80Z"), x: 200, y: 50 }, { ...rect(80, 80), type: "image" }] as any[];
    const before = JSON.parse(JSON.stringify(list));
    flip(list, "x");
    expect([list[2].flipX, list[0].rotation, list[1].d]).toEqual([true, -30, "M50 0L0 0L50 80Z"]);
    flip(list, "x");
    expect(list.map((n: any) => [Math.round(n.x), Math.round(n.y), n.rotation, n.d])).toEqual(before.map((n: any) => [n.x, n.y, n.rotation, n.d]));
  });
});

describe("images, masques et contours", () => {
  it("écrit les réglages d'image en filtre, et rien quand tout est à zéro", () => {
    expect(filterOf({ light: 20, color: -100, hue: 30 })).toBe("brightness(1.2) saturate(0) hue-rotate(30deg)");
    expect([filterOf({} as Adjust), filterOf(undefined)]).toEqual(["", ""]);
  });
  it("les tirets suivent l'épaisseur", () => { expect([dashOf("dash", 2), dashOf("dot", 2), dashOf(undefined, 2)]).toEqual([[8, 6], [0, 5], undefined]); });
  it("une copie masquée garde la copie du masque", () => {
    const [a, b] = copies([rect(0, 0, 1, 1, { clip: "m" }), { ...rect(0, 0), id: "m", mask: true }]);
    expect((a as any).clip).toBe(b!.id);
  });
  it("le SVG exporté découpe et met en tirets, sans dessiner le masque", () => {
    const svg = toSvg([rect(0, 0, 50, 50, { clip: "m", stroke: "#000000", dash: "dash" }), { ...rect(5, 5, 20, 20), id: "m", mask: true }], { x: 0, y: 0, w: 50, h: 50 }, { paint: () => "red", lines: () => [], href: () => "" });
    expect(svg).toContain('<clipPath id="m0"><path transform="translate(5 5)" d="M0 0H20V20H0Z"/></clipPath>');
    expect(svg).toContain('clip-path="url(#m0)"'); expect(svg).toContain("stroke-dasharray");
    expect(svg.match(/<rect/g)!.length).toBe(1);
  });
});
