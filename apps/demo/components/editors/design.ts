// Les calculs du plan de design, sans écran : sélection, groupes, copies, alignement, repères et dégradés.
export type Box = { x: number; y: number; w: number; h: number };
export type Stop = { at: number; color: string; opacity?: number };
/** Les points vont de 0 à 1 dans l'élément : le dégradé suit quand on l'agrandit. */
export type Gradient = { type: "linear" | "radial"; from: [number, number]; to: [number, number]; stops: Stop[] };
/** Réglages d'une image, de -100 à 100 ; zéro ne change rien. La teinte est en degrés. */
export type Adjust = { light?: number; contrast?: number; color?: number; hue?: number; grey?: number; sepia?: number; invert?: number };
type Item = Box & { id: string; type: string; group?: string; locked?: boolean; hidden?: boolean };
export const uid = () => Math.random().toString(36).slice(2, 9);
export const MARK = "ades-design";

export const bounds = (list: Box[]): Box => { const x = Math.min(...list.map((n) => n.x)), y = Math.min(...list.map((n) => n.y)); return { x, y, w: Math.max(...list.map((n) => n.x + n.w)) - x, h: Math.max(...list.map((n) => n.y + n.h)) - y }; };
/** Cliquer un élément groupé prend tout son groupe. */
export const withGroup = <T extends Item>(nodes: T[], ids: string[]) => { const groups = new Set(nodes.filter((n) => ids.includes(n.id) && n.group).map((n) => n.group)); return [...new Set([...nodes.filter((n) => n.group && groups.has(n.group)).map((n) => n.id).filter((id) => !ids.includes(id)), ...ids])]; };
/** Des copies décalées, avec leurs propres identifiants et leurs propres groupes ; un lien vers une planche copiée suit la copie. */
export function copies<T extends Item & { link?: string; clip?: string }>(list: T[], dx = 0, dy = 0): T[] {
  const ids = new Map(list.map((n) => [n.id, uid()])), groups = new Map<string, string>();
  return list.map((n) => {
    const c: T = { ...JSON.parse(JSON.stringify(n)), id: ids.get(n.id)!, x: n.x + dx, y: n.y + dy };
    if (n.group) { if (!groups.has(n.group)) groups.set(n.group, uid()); c.group = groups.get(n.group); }
    if (n.link && ids.has(n.link)) c.link = ids.get(n.link);
    if (n.clip && ids.has(n.clip)) c.clip = ids.get(n.clip);
    return c;
  });
}
/** Monte ou descend la sélection dans l'ordre des calques, en gardant son ordre à elle. */
export function restack<T extends Item>(nodes: T[], ids: string[], to: "up" | "down" | "top" | "bottom"): T[] {
  const mine = nodes.filter((n) => ids.includes(n.id)), rest = nodes.filter((n) => !ids.includes(n.id));
  if (to === "top") return [...rest, ...mine];
  if (to === "bottom") return [...mine, ...rest];
  const out = [...nodes], step = to === "up" ? 1 : -1;
  for (const n of to === "up" ? mine.reverse() : mine) { const i = out.indexOf(n), j = i + step; if (out[j] && !ids.includes(out[j]!.id)) [out[i], out[j]] = [out[j]!, out[i]!]; }
  return out;
}
/** Espaces égaux entre les éléments ; le premier et le dernier ne bougent pas. */
export function spread(list: Box[], axis: "x" | "y") {
  const size = axis === "x" ? "w" : "h", s = [...list].sort((a, b) => a[axis] - b[axis]);
  if (s.length < 3) return;
  const last = s.at(-1)!, gap = (last[axis] + last[size] - s[0]![axis] - s.reduce((t, n) => t + n[size], 0)) / (s.length - 1);
  let at = s[0]![axis];
  for (const n of s) { if (n !== last) n[axis] = Math.round(at); at += n[size] + gap; }
}
/** Repères : le décalage à ajouter pour tomber sur un bord ou un milieu voisin, et les lignes à montrer. */
export function snap(box: Box, others: Box[], reach: number) {
  const out = { dx: 0, dy: 0, x: undefined as number | undefined, y: undefined as number | undefined };
  for (const [axis, size, d] of [["x", "w", "dx"], ["y", "h", "dy"]] as const) {
    let best = reach;
    for (const o of others) for (const k of [0, 0.5, 1]) for (const m of [0, 0.5, 1]) {
      const line = o[axis] + o[size] * k, gap = line - (box[axis] + box[size] * m);
      if (Math.abs(gap) < best) { best = Math.abs(gap); out[d] = gap; out[axis] = line; }
    }
  }
  return out;
}

export const rgba = (hex: string, a = 1) => (/^#[0-9a-f]{6}$/i.test(hex) ? `rgba(${[1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)).join(",")},${a})` : hex);
export const ordered = (g: Gradient) => [...g.stops].sort((a, b) => a.at - b.at);
export const newGradient = (color = "#7B6EF6"): Gradient => ({ type: "linear", from: [0.5, 0], to: [0.5, 1], stops: [{ at: 0, color, opacity: 1 }, { at: 1, color, opacity: 0 }] });
/** Les réglages Konva du dégradé ; « area » est le rectangle de l'élément dans son propre repère. */
export function konvaFill(g: Gradient, area: Box) {
  const p = (q: [number, number]) => ({ x: area.x + q[0] * area.w, y: area.y + q[1] * area.h }), a = p(g.from), b = p(g.to), stops = ordered(g).flatMap((s) => [Math.min(1, Math.max(0, s.at)), rgba(s.color, s.opacity ?? 1)]);
  return g.type === "radial"
    ? { fillPriority: "radial-gradient", fillRadialGradientStartPoint: a, fillRadialGradientEndPoint: a, fillRadialGradientStartRadius: 0, fillRadialGradientEndRadius: Math.max(0.01, Math.hypot(b.x - a.x, b.y - a.y)), fillRadialGradientColorStops: stops }
    : { fillPriority: "linear-gradient", fillLinearGradientStartPoint: a, fillLinearGradientEndPoint: b, fillLinearGradientColorStops: stops };
}
/** Les réglages d'une image, écrits comme un filtre CSS. */
export function filterOf(a?: Adjust): string {
  if (!a) return "";
  const k = (v: number) => Math.round((1 + v / 100) * 100) / 100;
  return [a.light && `brightness(${k(a.light)})`, a.contrast && `contrast(${k(a.contrast)})`, a.color && `saturate(${k(a.color)})`, a.hue && `hue-rotate(${a.hue}deg)`, a.grey && `grayscale(${a.grey / 100})`, a.sepia && `sepia(${a.sepia / 100})`, a.invert && `invert(${a.invert / 100})`].filter(Boolean).join(" ");
}
/** Tirets ou points, à la mesure de l'épaisseur du contour. */
export const dashOf = (kind: string | undefined, width = 1) => (kind === "dash" ? [width * 4, width * 3] : kind === "dot" ? [0, width * 2.5] : undefined);
const n2 = (v: number) => Math.round(v * 100) / 100;
export function svgFill(g: Gradient, id: string, area: Box) {
  const [a, b] = [g.from, g.to].map((q) => [n2(area.x + q[0] * area.w), n2(area.y + q[1] * area.h)]) as [number[], number[]];
  const stops = ordered(g).map((s) => `<stop offset="${n2(s.at)}" stop-color="${s.color.replace(/[<>&"]/g, "")}" stop-opacity="${s.opacity ?? 1}"/>`).join("");
  return g.type === "radial" ? `<radialGradient id="${id}" gradientUnits="userSpaceOnUse" cx="${a[0]}" cy="${a[1]}" r="${n2(Math.hypot(b[0]! - a[0]!, b[1]! - a[1]!))}">${stops}</radialGradient>` : `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${a[0]}" y1="${a[1]}" x2="${b[0]}" y2="${b[1]}">${stops}</linearGradient>`;
}
/** Le même dégradé en CSS : les positions sont reportées sur la ligne de dégradé du navigateur. */
export function cssFill(g: Gradient, w: number, h: number) {
  const a = [g.from[0] * w, g.from[1] * h], b = [g.to[0] * w, g.to[1] * h], dx = b[0]! - a[0]!, dy = b[1]! - a[1]!, len = Math.hypot(dx, dy) || 1;
  const list = (f: (at: number) => string) => ordered(g).map((s) => `${rgba(s.color, s.opacity ?? 1)} ${f(s.at)}`).join(", ");
  if (g.type === "radial") return `radial-gradient(circle ${n2(len)}px at ${n2(a[0]!)}px ${n2(a[1]!)}px, ${list((t) => `${n2(t * 100)}%`)})`;
  const ux = dx / len, uy = dy / len, line = Math.abs(w * ux) + Math.abs(h * uy), start = (a[0]! - w / 2) * ux + (a[1]! - h / 2) * uy + line / 2;
  return `linear-gradient(${n2((Math.atan2(dy, dx) * 180) / Math.PI + 90)}deg, ${list((t) => `${n2(((start + t * len) / line) * 100)}%`)})`;
}
