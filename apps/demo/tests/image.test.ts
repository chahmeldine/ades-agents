import { describe, expect, it } from "vitest";
import { cropBox } from "../components/editors/image";

describe("recadrage", () => {
  it("garde la zone dans l'image, quel que soit le sens du geste", () => {
    expect(cropBox({ x: 120, y: 90 }, { x: -10, y: 10.4 }, 100, 80)).toEqual({ x: 0, y: 10, w: 100, h: 70 });
  });
  it("ignore un simple clic", () => {
    expect(cropBox({ x: 5, y: 5 }, { x: 7, y: 6 }, 100, 80)).toBeNull();
  });
});
