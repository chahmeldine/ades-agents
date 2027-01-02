type Point = { x: number; y: number };

/** La zone choisie en glissant, en pixels entiers et dans l'image ; null si c'est un simple clic. */
export function cropBox(a: Point, b: Point, width: number, height: number) {
  const inside = (v: number, max: number) => Math.round(Math.min(max, Math.max(0, v)));
  const x = inside(Math.min(a.x, b.x), width), y = inside(Math.min(a.y, b.y), height);
  const w = inside(Math.max(a.x, b.x), width) - x, h = inside(Math.max(a.y, b.y), height) - y;
  return w > 4 && h > 4 ? { x, y, w, h } : null;
}

/** La place d'un calque dans l'image : ses bords peuvent en dépasser. */
export type Spot = { left: number; top: number; w: number; h: number };
/** Après un quart de tour à droite d'une image haute de « height ». */
export const turned = (s: Spot, height: number): Spot => ({ left: height - s.top - s.h, top: s.left, w: s.h, h: s.w });
/** Après un retournement de gauche à droite d'une image large de « width ». */
export const mirrored = (s: Spot, width: number): Spot => ({ ...s, left: width - s.left - s.w });
/** Après un retournement de haut en bas d'une image haute de « height ». */
export const upended = (s: Spot, height: number): Spot => ({ ...s, top: height - s.top - s.h });

/** Le mode de fusion de Photoshop, dans les mots du navigateur ; « normal » quand il n'a pas d'équivalent. */
const BLENDS = ["multiply", "screen", "overlay", "darken", "lighten", "color-dodge", "color-burn", "hard-light", "soft-light", "difference", "exclusion", "hue", "saturation", "color", "luminosity"];
export function blend(mode = "normal"): string {
  const m = mode.replace(/ /g, "-");
  return m === "linear-dodge" ? "lighter" : BLENDS.includes(m) ? m : "source-over";
}

/** Les réglages d'une image, de -100 à 100 ; zéro ne change rien. */
export const NEUTRAL = { temperature: 0, tint: 0, brightness: 0, contrast: 0, highlights: 0, shadows: 0, whites: 0, blacks: 0, saturation: 0, vibrance: 0, sharpness: 0, blur: 0, vignette: 0, grain: 0, mono: 0 };
export type Tune = typeof NEUTRAL;
export const isNeutral = (t: Tune) => Object.values(t).every((v) => !v);
/** La vue entière dans laquelle se place un calque : le vignettage part du centre de l'image, pas du calque. */
export type View = { left: number; top: number; width: number; height: number };

const ramp = (from: number, to: number, v: number) => { const t = Math.min(1, Math.max(0, (v - from) / (to - from))); return t * t * (3 - 2 * t); };
/** La lumière d'un point, de 0 à 255 : chaque réglage agit sur sa part, des noirs aux blancs. */
export function curve(t: Tune): Uint8ClampedArray {
  const out = new Uint8ClampedArray(256), gain = t.contrast < 0 ? 1 + t.contrast / 160 : 1 + t.contrast / 80;
  for (let i = 0; i < 256; i++) {
    let v = i / 255;
    v = v ** (2 ** (-t.brightness / 100));
    v = (v - 0.5) * gain + 0.5;
    v += (t.shadows / 100) * 0.28 * (1 - ramp(0.05, 0.6, v)) * ramp(-0.02, 0.18, v) + (t.highlights / 100) * 0.28 * ramp(0.4, 0.95, v) * (1 - ramp(0.9, 1.05, v) * 0.6);
    v += (t.blacks / 100) * 0.2 * (1 - ramp(0, 0.35, v)) + (t.whites / 100) * 0.2 * ramp(0.65, 1, v);
    out[i] = v * 255;
  }
  return out;
}
/** Applique les réglages aux points d'une image, sur place. Le flou et la netteté se font à part : ils regardent les voisins. */
export function develop(data: Uint8ClampedArray, w: number, h: number, t: Tune, view: View = { left: 0, top: 0, width: w, height: h }) {
  const light = curve(t), warm = t.temperature * 0.32, green = t.tint * 0.24, sat = 1 + t.saturation / 100, vib = t.vibrance / 100, mono = t.mono / 100;
  const cx = view.width / 2 - view.left, cy = view.height / 2 - view.top, reach = Math.hypot(view.width, view.height) / 2, dim = t.vignette / 100, grain = Math.abs(t.grain) * 0.45;
  for (let y = 0, i = 0; y < h; y++) for (let x = 0; x < w; x++, i += 4) {
    if (!data[i + 3]) continue;
    let r = light[Math.min(255, Math.max(0, Math.round(data[i]! + warm)))]!, g = light[Math.min(255, Math.max(0, Math.round(data[i + 1]! - green)))]!, b = light[Math.min(255, Math.max(0, Math.round(data[i + 2]! - warm)))]!;
    const grey = r * 0.299 + g * 0.587 + b * 0.114;
    // L'éclat touche surtout les couleurs ternes ; la saturation, toutes.
    const k = (sat + vib * (1 - (Math.max(r, g, b) - Math.min(r, g, b)) / 255)) * (1 - mono);
    if (k !== 1) { const keep = Math.max(0, k); r = grey + (r - grey) * keep; g = grey + (g - grey) * keep; b = grey + (b - grey) * keep; }
    if (dim) { const f = 1 - dim * 0.85 * ramp(0.35, 1.05, Math.hypot(x - cx, y - cy) / reach); r *= f; g *= f; b *= f; }
    // Un grain toujours pareil au même endroit : l'image ne scintille pas quand on bouge un curseur.
    if (grain) { const n = Math.sin((x + view.left) * 12.9898 + (y + view.top) * 78.233) * 43758.5453, d = (n - Math.floor(n) - 0.5) * grain; r += d; g += d; b += d; }
    data[i] = r; data[i + 1] = g; data[i + 2] = b;
  }
}
/** Renforce les contours : chaque point s'écarte de la version floue de l'image. */
export function sharpen(data: Uint8ClampedArray, soft: Uint8ClampedArray, amount: number) {
  const k = amount / 50;
  for (let i = 0; i < data.length; i += 4) for (let c = 0; c < 3; c++) data[i + c] = data[i + c]! + (data[i + c]! - soft[i + c]!) * k;
}
/** Les réglages qu'une image demande : des noirs noirs, des blancs blancs, et un gris sans couleur. */
export function autoTune(data: Uint8ClampedArray): Partial<Tune> {
  const count = new Uint32Array(256), sum = [0, 0, 0];
  let n = 0;
  for (let i = 0; i < data.length; i += 4) { if (data[i + 3]! < 128) continue; n++; for (let c = 0; c < 3; c++) sum[c]! += data[i + c]!; count[Math.round(data[i]! * 0.299 + data[i + 1]! * 0.587 + data[i + 2]! * 0.114)]!++; }
  if (!n) return {};
  const at = (share: number) => { let seen = 0; for (let v = 0; v < 256; v++) if ((seen += count[v]!) >= n * share) return v; return 255; };
  const low = at(0.01), mid = at(0.5), high = at(0.99), r = sum[0]! / n, g = sum[1]! / n, b = sum[2]! / n, lim = (v: number, m: number) => Math.round(Math.max(-m, Math.min(m, v)));
  return { blacks: lim(-low * 0.9, 45), whites: lim((255 - high) * 0.7, 45), brightness: lim((112 - mid) * 0.35, 28), contrast: lim((190 - (high - low)) * 0.25, 30), temperature: lim((b - r) * 0.55, 28), tint: lim((g - (r + b) / 2) * 0.6, 22), vibrance: 14 };
}
/** Les ambiances toutes faites : des réglages, rien d'autre, donc toujours modifiables. */
export const LOOKS: [string, string, Partial<Tune>][] = [
  ["none", "Original", {}], ["pop", "Éclatant", { contrast: 18, vibrance: 45, saturation: 8, whites: 10 }], ["warm", "Chaud", { temperature: 38, brightness: 5, shadows: 12, vibrance: 12 }], ["cold", "Froid", { temperature: -40, tint: 6, contrast: 10, highlights: -10 }],
  ["film", "Film", { contrast: -8, blacks: 34, shadows: 10, highlights: -18, temperature: 12, saturation: -14, grain: 34 }], ["night", "Nuit", { brightness: -16, contrast: 26, temperature: -24, vibrance: 30, vignette: 46 }],
  ["soft", "Doux", { contrast: -22, shadows: 26, highlights: 8, blur: 4, saturation: -6 }], ["mono", "Noir et blanc", { mono: 100, contrast: 20 }], ["drama", "Contrasté", { contrast: 48, highlights: -24, shadows: -10, sharpness: 30, vignette: 32 }],
];
