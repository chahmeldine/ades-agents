import { describe, expect, it } from "vitest";
import { blend, mirrored, turned } from "../components/editors/image";

describe("calques d'une image", () => {
  const spot = { left: 10, top: 20, w: 30, h: 40 };
  it("quatre quarts de tour ramènent le calque à sa place", () => {
    // Image de 200 × 100 : sa hauteur alterne à chaque quart de tour.
    const once = turned(spot, 100);
    expect(once).toEqual({ left: 40, top: 10, w: 40, h: 30 });
    expect([200, 100, 200].reduce((s, height) => turned(s, height), once)).toEqual(spot);
  });
  it("retourner deux fois ne change rien", () => {
    expect(mirrored(spot, 200).left).toBe(160);
    expect(mirrored(mirrored(spot, 200), 200)).toEqual(spot);
  });
  it("traduit les modes de fusion de Photoshop", () => {
    expect([blend("color dodge"), blend("linear dodge"), blend("pass through"), blend()]).toEqual(["color-dodge", "lighter", "source-over", "source-over"]);
  });
});
