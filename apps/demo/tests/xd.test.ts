import { strToU8, zipSync } from "fflate";
import { describe, expect, it } from "vitest";
import { pathBox, readXd } from "../proto/xd";

const solid = (r: number, g: number, b: number) => ({ type: "solid", color: { mode: "RGB", value: { r, g, b } } });
const file = (agc: unknown) => zipSync({
  manifest: strToU8(JSON.stringify({ children: [{ name: "artwork", children: [{ path: "artboard-1", name: "Accueil", "uxdesign#bounds": { x: 100, y: 50, width: 400, height: 800 } }] }] })),
  "artwork/artboard-1/graphics/graphicContent.agc": strToU8(JSON.stringify(agc)),
  "resources/img1": new Uint8Array([0x89, 0x50, 0x4e, 0x47, 1, 2]),
});

describe("import Adobe XD", () => {
  it("reprend la planche, les formes, le texte et l'image", () => {
    const r = readXd(file({ children: [{ type: "artboard", style: { fill: solid(10, 20, 30) }, artboard: { children: [
      { type: "group", transform: { a: 1, b: 0, c: 0, d: 1, tx: 10, ty: 20 }, group: { children: [
        { type: "shape", transform: { a: 2, b: 0, c: 0, d: 2, tx: 5, ty: 5 }, style: { fill: solid(255, 0, 0) }, shape: { type: "rect", x: 0, y: 0, width: 50, height: 30 } },
      ] } },
      { type: "shape", transform: { a: 1, b: 0, c: 0, d: 1, tx: 20, ty: 200 }, style: { fill: { type: "pattern", pattern: { meta: { ux: { uid: "img1" } } } } }, shape: { type: "rect", x: 0, y: 0, width: 100, height: 100 } },
      { type: "text", transform: { a: 1, b: 0, c: 0, d: 1, tx: 40, ty: 400 }, style: { fill: solid(0, 0, 0), font: { family: "Arial", style: "Bold", size: 20 } }, text: { rawText: "Bonjour", paragraphs: [{ lines: [[{ x: 0, y: 0, from: 0, to: 7 }]] }] } },
      { type: "shape", transform: { a: 1, b: 0, c: 0, d: 1, tx: 30, ty: 500 }, style: { fill: solid(0, 255, 0) }, shape: { type: "path", path: "M 0 0 L 40 0 L 20 30 Z" } },
    ] } }] }));
    expect(r.boards).toBe(1);
    const [board, rect, image, text, path] = r.nodes;
    expect(board).toMatchObject({ type: "frame", name: "Accueil", x: 100, y: 50, w: 400, h: 800, fill: "#0a141e" });
    // Coordonnées locales à la planche : ramenées dans le document, avec les transformations du groupe.
    expect(rect).toMatchObject({ type: "rect", x: 115, y: 75, w: 100, h: 60, fill: "#ff0000" });
    expect(image).toMatchObject({ type: "image", asset: "img1", x: 120, y: 250 });
    expect(r.assets.img1!.ext).toBe("png");
    expect(text).toMatchObject({ type: "text", text: "Bonjour", fontSize: 20, weight: 700 });
    expect(path).toMatchObject({ type: "path", x: 130, y: 550, w: 40, h: 30, view: [0, 0, 40, 30] });
  });
  it("mesure un tracé avec commandes relatives", () => {
    expect(pathBox("m10 10 h20 v5 l-5 5 z")).toEqual([10, 10, 20, 10]);
  });
  it("refuse un fichier qui n'est pas un XD", () => {
    expect(() => readXd(zipSync({ a: strToU8("x") }))).toThrow(/Adobe XD/);
  });
});
