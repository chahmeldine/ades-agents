import { expect, it } from "vitest";
import { level, peaks, reach, wav } from "../components/editors/sound";

it("écrit un WAV lisible", () => {
  const v = new DataView(wav([Float32Array.from({ length: 20 }, () => 0.5)], 10));
  expect(String.fromCharCode(v.getUint8(0), v.getUint8(1), v.getUint8(2), v.getUint8(3))).toBe("RIFF");
  expect(v.getUint32(24, true)).toBe(10);
  expect(v.getUint32(40, true)).toBe(40);
  expect(v.getInt16(44, true)).toBe(16383);
});
it("mesure l'onde et les fondus", () => {
  const data = Float32Array.from({ length: 2000 }, (_, i) => (i === 1500 ? -0.9 : 0.5));
  expect(reach(data, peaks(data), 0, 2000).map((v) => +v.toFixed(2))).toEqual([-0.9, 0.5]);
  expect(reach(data, peaks(data), 0, 100)).toEqual([0, 0.5]);
  const clip = { file: "a", at: 0, from: 0, to: 4, volume: 2, fadeIn: 1, fadeOut: 2 };
  expect([0, 0.5, 1.5, 3, 4].map((x) => level(clip, x))).toEqual([0, 1, 2, 1, 0]);
});
