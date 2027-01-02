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

/** Le mode de fusion de Photoshop, dans les mots du navigateur ; « normal » quand il n'a pas d'équivalent. */
const BLENDS = ["multiply", "screen", "overlay", "darken", "lighten", "color-dodge", "color-burn", "hard-light", "soft-light", "difference", "exclusion", "hue", "saturation", "color", "luminosity"];
export function blend(mode = "normal"): string {
  const m = mode.replace(/ /g, "-");
  return m === "linear-dodge" ? "lighter" : BLENDS.includes(m) ? m : "source-over";
}
