import { describe, expect, it } from "vitest";
import { cut, duration, fadeIn, silence, trim, wav, type Track } from "../components/editors/audio";

const track: Track = { rate: 10, channels: [Float32Array.from({ length: 20 }, () => 0.5)] };

describe("retouches audio", () => {
  it("rogne et coupe la sélection", () => {
    expect(duration(trim(track, 0.5, 1.5))).toBeCloseTo(1);
    expect(duration(cut(track, 0.5, 1.5))).toBeCloseTo(1);
    expect(duration(track)).toBe(2);
  });
  it("met du silence et fait un fondu sans toucher à l'original", () => {
    expect(Array.from(silence(track, 0, 0.2).channels[0].slice(0, 3))).toEqual([0, 0, 0.5]);
    const faded = fadeIn(track, 0, 1).channels[0];
    expect(faded[0]).toBe(0);
    expect(faded[9]).toBeCloseTo(0.5);
    expect(track.channels[0][0]).toBe(0.5);
  });
  it("écrit un WAV lisible", () => {
    const v = new DataView(wav(track));
    expect(String.fromCharCode(v.getUint8(0), v.getUint8(1), v.getUint8(2), v.getUint8(3))).toBe("RIFF");
    expect(v.getUint32(24, true)).toBe(10);
    expect(v.getUint32(40, true)).toBe(40);
    expect(v.getInt16(44, true)).toBe(16383);
  });
});
