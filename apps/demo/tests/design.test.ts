import { describe, expect, it } from "vitest";
import { copies, cssFill, konvaFill, newGradient, restack, snap, spread, svgFill, withGroup } from "../components/editors/design";
import { fromFigma } from "../proto/figma";
import { toSvg } from "../proto/export";

const n = (id: string, x = 0, more = {}) => ({ id, type: "rect", x, y: 0, w: 10, h: 10, ...more });
describe("plan de design", () => {
  it("prend tout le groupe", () => expect(withGroup([n("a", 0, { group: "g" }), n("b", 0, { group: "g" }), n("c")], ["a"])).toEqual(["b", "a"]));
  it("copie sans partager identifiants ni groupes", () => {
    const list = [n("p", 0, { type: "frame" }), n("a", 5, { group: "g", link: "p" }), n("b", 9, { group: "g", link: "ailleurs" })], c = copies(list, 20, 0);
    expect(c.map((x) => x.x)).toEqual([20, 25, 29]);
    expect(new Set([...list, ...c].map((x) => x.id)).size).toBe(6);
    expect(c[1]!.group).toBe(c[2]!.group); expect(c[1]!.group).not.toBe("g");
    expect([c[1]!.link, c[2]!.link]).toEqual([c[0]!.id, "ailleurs"]);
  });
  it("range les calques", () => {
    const l = ["a", "b", "c", "d"].map((i) => n(i)), s = (x: any[]) => x.map((i) => i.id).join("");
    expect([s(restack(l, ["a", "b"], "up")), s(restack(l, ["c", "d"], "up")), s(restack(l, ["b", "c"], "down")), s(restack(l, ["a", "c"], "top")), s(restack(l, ["d"], "bottom"))]).toEqual(["cabd", "abcd", "bcad", "bdac", "dabc"]);
  });
  it("espace également", () => { const l = [n("a", 0), n("b", 12), n("c", 50)]; spread(l, "x"); expect(l.map((x) => x.x)).toEqual([0, 25, 50]); });
  it("colle aux bords et aux milieux proches", () => { const s = snap({ x: 48, y: 200, w: 10, h: 10 }, [{ x: 0, y: 0, w: 100, h: 50 }], 5); expect([s.dx, s.x, s.dy, s.y]).toEqual([2, 50, 0, undefined]); });
  it("dit le même dégradé au plan, au SVG et au CSS", () => {
    const g = newGradient("#ff0000"), box = { x: 0, y: 0, w: 200, h: 100 };
    expect(konvaFill(g, box)).toMatchObject({ fillLinearGradientStartPoint: { x: 100, y: 0 }, fillLinearGradientEndPoint: { x: 100, y: 100 }, fillLinearGradientColorStops: [0, "rgba(255,0,0,1)", 1, "rgba(255,0,0,0)"] });
    expect(svgFill(g, "g", box)).toContain('x1="100" y1="0" x2="100" y2="100"');
    expect(cssFill(g, 200, 100)).toBe("linear-gradient(180deg, rgba(255,0,0,1) 0%, rgba(255,0,0,0) 100%)");
    expect(cssFill({ ...g, from: [0, 0.5], to: [0.5, 0.5] }, 200, 100)).toBe("linear-gradient(90deg, rgba(255,0,0,1) 0%, rgba(255,0,0,0) 50%)");
    const svg = toSvg([{ ...n("a"), w: 200, h: 100, gradient: g }], box, { paint: () => "red", lines: () => [], href: () => "" });
    expect(svg).toContain('fill="url(#g0)"'); expect(svg).toContain("<linearGradient id=\"g0\"");
  });
  it("garde les dégradés de Figma", () => {
    const r = fromFigma({ document: { type: "DOCUMENT", children: [{ type: "CANVAS", children: [{ type: "FRAME", name: "P", absoluteBoundingBox: { x: 0, y: 0, width: 100, height: 100 }, children: [{ type: "RECTANGLE", name: "R", absoluteBoundingBox: { x: 0, y: 0, width: 10, height: 10 }, fills: [{ type: "GRADIENT_LINEAR", gradientHandlePositions: [{ x: 0, y: 0 }, { x: 1, y: 0 }, { x: 0, y: 1 }], gradientStops: [{ position: 0, color: { r: 1, g: 0, b: 0, a: 1 } }, { position: 1, color: { r: 0, g: 0, b: 1, a: 0.5 } }] }] }] }] }] } } as any);
    expect(r.nodes.find((x: any) => x.name === "R")).toMatchObject({ gradient: { type: "linear", from: [0, 0], to: [1, 0], stops: [{ at: 0, color: "#ff0000", opacity: 1 }, { at: 1, color: "#0000ff", opacity: 0.5 }] } });
  });
});
