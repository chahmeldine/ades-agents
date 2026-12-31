type Point = { x: number; y: number };

/** La zone choisie en glissant, en pixels entiers et dans l'image ; null si c'est un simple clic. */
export function cropBox(a: Point, b: Point, width: number, height: number) {
  const inside = (v: number, max: number) => Math.round(Math.min(max, Math.max(0, v)));
  const x = inside(Math.min(a.x, b.x), width), y = inside(Math.min(a.y, b.y), height);
  const w = inside(Math.max(a.x, b.x), width) - x, h = inside(Math.max(a.y, b.y), height) - y;
  return w > 4 && h > 4 ? { x, y, w, h } : null;
}
