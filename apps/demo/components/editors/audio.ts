// Retouches d'une piste audio : des opérations pures sur les échantillons, et l'écriture en WAV.
export type Track = { rate: number; channels: Float32Array[] };

export const duration = (t: Track) => t.channels[0].length / t.rate;
const at = (t: Track, s: number) => Math.max(0, Math.min(t.channels[0].length, Math.round(s * t.rate)));
const each = (t: Track, f: (c: Float32Array) => Float32Array): Track => ({ rate: t.rate, channels: t.channels.map(f) });

/** Ne garde que la sélection. */
export const trim = (t: Track, a: number, b: number) => each(t, (c) => c.slice(at(t, a), at(t, b)));
/** Enlève la sélection. */
export const cut = (t: Track, a: number, b: number) => each(t, (c) => {
  const i = at(t, a), j = at(t, b), out = new Float32Array(c.length - (j - i));
  out.set(c.subarray(0, i));
  out.set(c.subarray(j), i);
  return out;
});
/** Multiplie la sélection par un gain qui dépend de la position (0 → 1) dans la sélection. */
const gain = (t: Track, a: number, b: number, g: (x: number) => number) => each(t, (c) => {
  const i = at(t, a), j = at(t, b), out = c.slice();
  for (let k = i; k < j; k++) out[k] = Math.max(-1, Math.min(1, out[k] * g((k - i) / Math.max(1, j - i - 1))));
  return out;
});
export const silence = (t: Track, a: number, b: number) => gain(t, a, b, () => 0);
export const fadeIn = (t: Track, a: number, b: number) => gain(t, a, b, (x) => x);
export const fadeOut = (t: Track, a: number, b: number) => gain(t, a, b, (x) => 1 - x);
export const volume = (t: Track, a: number, b: number, factor: number) => gain(t, a, b, () => factor);

/** WAV PCM 16 bits. */
export function wav(t: Track): ArrayBuffer {
  const n = t.channels[0].length, ch = t.channels.length, buf = new ArrayBuffer(44 + n * ch * 2), v = new DataView(buf);
  const tag = (o: number, s: string) => [...s].forEach((c, i) => v.setUint8(o + i, c.charCodeAt(0)));
  tag(0, "RIFF"); v.setUint32(4, 36 + n * ch * 2, true); tag(8, "WAVE"); tag(12, "fmt ");
  v.setUint32(16, 16, true); v.setUint16(20, 1, true); v.setUint16(22, ch, true); v.setUint32(24, t.rate, true);
  v.setUint32(28, t.rate * ch * 2, true); v.setUint16(32, ch * 2, true); v.setUint16(34, 16, true); tag(36, "data"); v.setUint32(40, n * ch * 2, true);
  let o = 44;
  for (let i = 0; i < n; i++) for (let c = 0; c < ch; c++, o += 2) { const s = Math.max(-1, Math.min(1, t.channels[c][i])); v.setInt16(o, s < 0 ? s * 0x8000 : s * 0x7fff, true); }
  return buf;
}
