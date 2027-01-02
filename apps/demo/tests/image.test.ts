import { describe, expect, it } from "vitest";
import { NEUTRAL, LOOKS, autoTune, cropBox, curve, develop, isNeutral, upended } from "../components/editors/image";

describe("recadrage", () => {
  it("garde la zone dans l'image, quel que soit le sens du geste", () => {
    expect(cropBox({ x: 120, y: 90 }, { x: -10, y: 10.4 }, 100, 80)).toEqual({ x: 0, y: 10, w: 100, h: 70 });
  });
  it("ignore un simple clic", () => {
    expect(cropBox({ x: 5, y: 5 }, { x: 7, y: 6 }, 100, 80)).toBeNull();
  });
});

const dots = (...list: number[][]) => new Uint8ClampedArray(list.flatMap(([r, g, b]) => [r!, g!, b!, 255]));
const tuned = (data: Uint8ClampedArray, t: object) => { const out = new Uint8ClampedArray(data); develop(out, data.length / 4, 1, { ...NEUTRAL, ...t }); return [...out]; };
describe("réglages", () => {
  const some = dots([20, 40, 60], [200, 120, 80], [128, 128, 128]);
  it("sans réglage, l'image ne change pas", () => {
    expect(tuned(some, {})).toEqual([...some]);
    expect(isNeutral(NEUTRAL)).toBe(true);
  });
  it("chaque réglage va dans son sens", () => {
    expect(tuned(some, { temperature: 50 })[8]).toBeGreaterThan(128);
    expect(tuned(some, { temperature: 50 })[10]).toBeLessThan(128);
    expect(tuned(some, { brightness: 40 })[8]).toBeGreaterThan(128);
    const grey = tuned(some, { mono: 100 });
    expect(grey[4]).toBe(grey[6]);
    const c = curve({ ...NEUTRAL, shadows: 60 });
    expect(c[60]).toBeGreaterThan(60);
    expect(Math.abs(c[230]! - 230)).toBeLessThan(3);
  });
  it("la lumière monte toujours du noir au blanc, à tous les réglages des ambiances", () => {
    for (const [, , t] of LOOKS) { const c = curve({ ...NEUTRAL, ...t }); for (let i = 1; i < 256; i++) expect(c[i]! >= c[i - 1]! - 1).toBe(true); }
  });
  it("l'ajustement automatique éclaircit une image sombre et corrige une dominante", () => {
    const t = autoTune(dots([70, 40, 20], [60, 34, 16], [80, 50, 30], [20, 10, 5]));
    expect(t.brightness).toBeGreaterThan(0);
    expect(t.temperature).toBeLessThan(0);
    expect(autoTune(new Uint8ClampedArray(8))).toEqual({});
  });
  it("retourne un calque de haut en bas", () => expect(upended({ left: 5, top: 10, w: 20, h: 30 }, 100)).toEqual({ left: 5, top: 60, w: 20, h: 30 }));
});
