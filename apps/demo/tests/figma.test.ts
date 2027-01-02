import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { fromFigma } from "../proto/figma";
import { readFigma } from "../proto/xd";

const png = Buffer.from([0x89, 0x50, 0x4e, 0x47, 1, 2]);
const solid = (r: number, g: number, b: number) => [{ type: "SOLID", color: { r, g, b } }];
const at = (x: number, y: number) => [[1, 0, x], [0, 1, y]];
const node = (type: string, x: number, y: number, w: number, h: number, more: object = {}) => ({ type, name: type, width: w, height: h, absoluteTransform: at(x, y), fills: [], strokes: [], effects: [], ...more });

// Le module est un script Figma : on l'exécute avec un faux `figma`.
const code = readFileSync(new URL("../figma-plugin/code.js", import.meta.url), "utf8");
const exportNodes = new Function("figma", `${code}\nreturn exportNodes;`)({
  getImageByHash: () => ({ getBytesAsync: async () => png }),
  base64Encode: (b: Buffer) => b.toString("base64"),
});

describe("export Figma → Acrom", () => {
  it("reprend planche, formes, texte, tracé et image", async () => {
    const board = node("FRAME", 100, 50, 390, 844, { fills: solid(0, 0, 0), children: [
      node("GROUP", 0, 0, 0, 0, { children: [node("RECTANGLE", 120, 90, 200, 40, { fills: solid(1, 0, 0), cornerRadius: 8 })] }),
      node("TEXT", 130, 200, 100, 24, { characters: "Salut", textAlignHorizontal: "CENTER", getStyledTextSegments: () => [{ fontName: { family: "Inter", style: "Bold" }, fontSize: 20, fills: solid(1, 1, 1), lineHeight: { unit: "AUTO" }, letterSpacing: { unit: "PIXELS", value: 0 }, textCase: "ORIGINAL" }] }),
      node("VECTOR", 140, 300, 40, 30, { fills: solid(0, 1, 0), fillGeometry: [{ data: "M 0 0 L 40 0 L 20 30 Z" }] }),
      node("RECTANGLE", 150, 400, 100, 100, { fills: [{ type: "IMAGE", imageHash: "h1" }] }),
    ] });
    const r = readFigma(JSON.stringify(await exportNodes([board])));
    expect(r.boards).toBe(1);
    const [frame, rect, text, path, image] = r.nodes;
    expect(frame).toMatchObject({ type: "frame", x: 100, y: 50, w: 390, h: 844, fill: "#000000" });
    expect(rect).toMatchObject({ type: "rect", x: 120, y: 90, fill: "#ff0000", radius: 8 });
    expect(text).toMatchObject({ type: "text", text: "Salut", font: "Inter", weight: 700, align: "center", fill: "#ffffff" });
    expect(path).toMatchObject({ type: "path", x: 140, y: 300, w: 40, h: 30, view: [0, 0, 40, 30] });
    expect(image).toMatchObject({ type: "image", asset: "h1" });
    expect(r.assets.h1!.ext).toBe("png");
  });
  it("refuse un autre fichier", () => {
    expect(() => readFigma("{}")).toThrow(/module Figma/);
  });
});

describe("fichier Figma lu par son lien", () => {
  const box = (x: number, y: number, width: number, height: number) => ({ absoluteBoundingBox: { x, y, width, height }, size: { x: width, y: height }, relativeTransform: [[1, 0, 0], [0, 1, 0]] });
  const board = (x: number, children: any[] = []) => ({ type: "FRAME", name: "Accueil", ...box(x, 50, 390, 844), fills: solid(0, 0, 0), children });
  const page = (...children: any[]) => ({ type: "CANVAS", children });
  it("reprend planches, groupes, texte, tracé, image et rotation", () => {
    const r = fromFigma({ images: { h1: png.toString("base64") }, document: { type: "DOCUMENT", children: [page(board(-500, [
      { type: "GROUP", ...box(0, 0, 0, 0), children: [{ type: "RECTANGLE", ...box(-480, 90, 200, 40), fills: solid(1, 0, 0), cornerRadius: 8 }] },
      { type: "TEXT", ...box(-470, 200, 100, 24), characters: "Salut", fills: solid(1, 1, 1), style: { fontFamily: "Inter", fontWeight: 700, fontSize: 20, lineHeightPx: 24, textAlignHorizontal: "CENTER" } },
      { type: "VECTOR", ...box(-460, 300, 40, 30), fills: solid(0, 1, 0), fillGeometry: [{ path: "M 0 0 L 40 0 L 20 30 Z" }] },
      { type: "RECTANGLE", ...box(-450, 400, 100, 100), fills: [{ type: "IMAGE", imageRef: "h1" }] },
      { type: "RECTANGLE", absoluteBoundingBox: { x: -400, y: 600, width: 20, height: 100 }, size: { x: 100, y: 20 }, relativeTransform: [[0, -1, 0], [1, 0, 0]], fills: solid(0, 0, 1) },
    ])), page(board(3000))] } });
    expect([r.boards, r.skipped]).toEqual([2, 0]);
    const [frame, rect, text, path, image, turned, second] = r.nodes;
    expect(frame).toMatchObject({ type: "frame", x: 0, y: 50, w: 390, h: 844, fill: "#000000" });
    expect(rect).toMatchObject({ type: "rect", x: 20, y: 90, fill: "#ff0000", radius: 8 });
    expect(text).toMatchObject({ type: "text", text: "Salut", font: "Inter", weight: 700, lineHeight: 1.2, align: "center" });
    expect(path).toMatchObject({ type: "path", x: 40, y: 300, w: 40, h: 30 });
    expect(image).toMatchObject({ type: "image", asset: "h1" });
    expect(turned).toMatchObject({ rotation: 90, x: 120, y: 600, w: 100, h: 20 });
    expect(second).toMatchObject({ type: "frame", x: 790 });
  });
});
