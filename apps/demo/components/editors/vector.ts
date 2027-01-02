// Le dessin vectoriel du plan : points et poignées d'un tracé, formes combinées, gomme, polygones et étoiles,
// SVG ouvert en formes modifiables. Les calculs de courbes sont ceux de Paper.js.
import paper from "paper/dist/paper-core";
import { uid, type Box } from "./design";

export type Pt = { x: number; y: number; in?: [number, number]; out?: [number, number] };
export type Sub = { pts: Pt[]; closed: boolean };
type Form = Box & { type: string; rotation?: number; radius?: number; d?: string; view?: number[]; points?: number[] };
export type Mix = "unite" | "subtract" | "intersect" | "exclude";

let ready = false;
function setup() { if (!ready) { paper.setup(new paper.Size(1, 1)); paper.settings.insertItems = false; ready = true; } }
const n2 = (v: number) => Math.round(v * 100) / 100 || 0;
const turn = (x: number, y: number, deg = 0) => { const a = (deg * Math.PI) / 180, c = Math.cos(a), s = Math.sin(a); return { x: x * c - y * s, y: x * s + y * c }; };

export function parsePath(d: string): Sub[] {
  setup();
  const c = new paper.CompoundPath(d);
  return (c.children as paper.Path[]).map((p) => ({ closed: p.closed, pts: p.segments.map((s) => ({ x: n2(s.point.x), y: n2(s.point.y), ...(s.handleIn.isZero() ? {} : { in: [n2(s.handleIn.x), n2(s.handleIn.y)] as [number, number] }), ...(s.handleOut.isZero() ? {} : { out: [n2(s.handleOut.x), n2(s.handleOut.y)] as [number, number] }) })) }));
}
export function writePath(subs: Sub[]): string {
  return subs.filter((s) => s.pts.length).map((s) => {
    const step = (a: Pt, b: Pt) => (a.out || b.in ? `C${n2(a.x + (a.out?.[0] ?? 0))} ${n2(a.y + (a.out?.[1] ?? 0))} ${n2(b.x + (b.in?.[0] ?? 0))} ${n2(b.y + (b.in?.[1] ?? 0))} ${n2(b.x)} ${n2(b.y)}` : `L${n2(b.x)} ${n2(b.y)}`);
    const first = s.pts[0]!, last = s.pts.at(-1)!;
    return `M${n2(first.x)} ${n2(first.y)}${s.pts.slice(1).map((p, i) => step(s.pts[i]!, p)).join("")}${s.closed ? `${last.out || first.in ? step(last, first) : ""}Z` : ""}`;
  }).join("");
}
export function pathBox(d: string): Box { setup(); const b = new paper.CompoundPath(d).bounds; return { x: n2(b.x), y: n2(b.y), w: n2(b.width), h: n2(b.height) }; }

/** Le contour d'une forme dans son propre repère. Une ellipse y est centrée sur zéro, comme à l'écran. */
export function outline(n: Form): string {
  if (n.type === "path") return n.d ?? "";
  if (n.type === "line") { const p = n.points ?? [0, 0, n.w, n.h]; return p.reduce((s, v, i) => s + (i % 2 ? ` ${n2(v)}` : `${i ? "L" : "M"}${n2(v)}`), ""); }
  const { w, h } = n;
  if (n.type === "ellipse") return `M${-w / 2} 0A${w / 2} ${h / 2} 0 0 1 ${w / 2} 0A${w / 2} ${h / 2} 0 0 1 ${-w / 2} 0Z`;
  const r = Math.min(n.radius ?? 0, w / 2, h / 2);
  return r ? `M${r} 0H${w - r}A${r} ${r} 0 0 1 ${w} ${r}V${h - r}A${r} ${r} 0 0 1 ${w - r} ${h}H${r}A${r} ${r} 0 0 1 0 ${h - r}V${r}A${r} ${r} 0 0 1 ${r} 0Z` : `M0 0H${w}V${h}H0Z`;
}
/** Le rectangle que l'élément occupe dans ce repère. */
export const viewOf = (n: Form): number[] => n.type === "path" ? n.view! : n.type === "ellipse" ? [-n.w / 2, -n.h / 2, n.w, n.h] : [0, 0, n.w, n.h];

/** Donne à l'élément un nouveau tracé, écrit dans son repère : il reste exactement où il était à l'écran. */
export function setPath<T extends Form>(n: T, d: string): T {
  const v = n.type === "line" ? [0, 0, 1, 1] : viewOf(n), sx = n.type === "line" ? 1 : n.w / v[2]!, sy = n.type === "line" ? 1 : n.h / v[3]!, b = pathBox(d);
  const p = turn((b.x - v[0]!) * sx, (b.y - v[1]!) * sy, n.rotation), w = Math.max(b.w, 1), h = Math.max(b.h, 1);
  Object.assign(n, { type: "path", d, view: [b.x, b.y, w, h], x: n2(n.x + p.x), y: n2(n.y + p.y), w: n2(w * sx), h: n2(h * sy) });
  delete n.points; delete n.radius; delete (n as any).star;
  return n;
}
/** Le tracé à la taille affichée, depuis le coin de l'élément. */
export function scaled(n: Form): string {
  const [x, y, w, h] = n.view as [number, number, number, number], kx = n.w / w, ky = n.h / h, k = (q?: [number, number]) => q && ([q[0] * kx, q[1] * ky] as [number, number]);
  return writePath(parsePath(n.d!).map((s) => ({ ...s, pts: s.pts.map((p) => ({ x: (p.x - x) * kx, y: (p.y - y) * ky, in: k(p.in), out: k(p.out) })) })));
}
/** Un tracé posé sur le plan, aux dimensions qu'il a. */
export function fromPath(d: string): { type: "path"; d: string; view: number[] } & Box {
  const b = pathBox(d), w = Math.max(b.w, 1), h = Math.max(b.h, 1);
  return { type: "path", d, view: [b.x, b.y, w, h], x: b.x, y: b.y, w, h };
}
function onPlan(n: Form) {
  setup();
  const c = new paper.CompoundPath(outline(n)), v = viewOf(n);
  const m = new paper.Matrix().translate(n.x, n.y).rotate(n.rotation ?? 0, new paper.Point(0, 0));
  if (n.type !== "line") m.scale(n.w / v[2]!, n.h / v[3]!, new paper.Point(0, 0)).translate(-v[0]!, -v[1]!);
  c.transform(m);
  for (const p of c.children as paper.Path[]) p.closed = true;
  return c as paper.PathItem;
}
const written = (p: paper.PathItem) => writePath(parsePath(p.pathData));
/** Réunit, retire, garde le commun ou exclut. La première forme est celle du dessous ; le résultat est écrit sur le plan. */
export function combine(list: Form[], op: Mix): string {
  const all = list.map(onPlan);
  return written(all.slice(1).reduce((a, b) => a[op](b) as paper.PathItem, all[0]!));
}
/** Retire d'une forme le passage de la gomme, donné en coordonnées du plan. */
export function rub(n: Form, points: number[], size: number): string {
  let brush: paper.PathItem | null = null;
  const r = size / 2, add = (p: paper.PathItem) => { brush = brush ? (brush.unite(p) as paper.PathItem) : p; };
  let last: [number, number] | null = null;
  for (let i = 0; i < points.length; i += 2) {
    const p: [number, number] = [points[i]!, points[i + 1]!], far = last ? Math.hypot(p[0] - last[0], p[1] - last[1]) : Infinity;
    if (last && far < r / 2 && i < points.length - 2) continue;
    setup();
    add(new paper.Path.Circle(new paper.Point(p), r));
    if (last && far > 0.01) { const nx = (-(p[1] - last[1]) / far) * r, ny = ((p[0] - last[0]) / far) * r; add(new paper.Path({ segments: [[last[0] + nx, last[1] + ny], [p[0] + nx, p[1] + ny], [p[0] - nx, p[1] - ny], [last[0] - nx, last[1] - ny]], closed: true })); }
    last = p;
  }
  const from = onPlan(n);
  return written(brush ? (from.subtract(brush) as paper.PathItem) : from);
}
/** Un trait à main levée devient une courbe lisse avec peu de points. */
export function smooth(points: number[], tolerance = 2.5): string {
  setup();
  const p = new paper.Path({ segments: Array.from({ length: points.length / 2 }, (_, i) => [points[2 * i]!, points[2 * i + 1]!]) });
  if (p.segments.length > 2) p.simplify(tolerance);
  return writePath(parsePath(p.pathData));
}
/** Ajoute un point sur le tracé, à l'endroit le plus proche : la courbe ne change pas. */
export function insertAt(d: string, x: number, y: number): string {
  setup();
  const c = new paper.CompoundPath(d), at = c.getNearestLocation(new paper.Point(x, y));
  if (at) at.path.divideAt(at);
  return writePath(parsePath(c.pathData));
}
/** Un polygone (creux : 0) ou une étoile, qui remplit un carré de 100. */
export function starPath(sides: number, hollow: number): string {
  const n = Math.max(3, Math.min(60, Math.round(sides) || 5)), k = Math.min(95, Math.max(0, hollow)), pts: [number, number][] = [];
  for (let i = 0; i < n * (k ? 2 : 1); i++) { const r = k && i % 2 ? 1 - k / 100 : 1, a = -Math.PI / 2 + (i * Math.PI * 2) / (n * (k ? 2 : 1)); pts.push([r * Math.cos(a), r * Math.sin(a)]); }
  const xs = pts.map((p) => p[0]), ys = pts.map((p) => p[1]), x = Math.min(...xs), y = Math.min(...ys), w = Math.max(...xs) - x, h = Math.max(...ys) - y;
  return writePath([{ closed: true, pts: pts.map((p) => ({ x: ((p[0] - x) / w) * 100, y: ((p[1] - y) / h) * 100 })) }]);
}
/** Retourne la sélection sur elle-même, à gauche-droite (x) ou de haut en bas (y). Un texte change de place mais reste lisible. */
export function flip(list: (Form & { gradient?: any; flipX?: boolean; flipY?: boolean })[], axis: "x" | "y") {
  const mid = (n: Form) => { const c = turn(n.w / 2, n.h / 2, n.rotation); return { x: n.x + c.x, y: n.y + c.y }; };
  const centers = list.map(mid), around = { x: (Math.min(...list.map((n, i) => centers[i]!.x - n.w / 2)) + Math.max(...list.map((n, i) => centers[i]!.x + n.w / 2))) / 2, y: (Math.min(...list.map((n, i) => centers[i]!.y - n.h / 2)) + Math.max(...list.map((n, i) => centers[i]!.y + n.h / 2))) / 2 };
  list.forEach((n, i) => {
    const c = centers[i]!;
    c[axis] = 2 * around[axis] - c[axis];
    if (n.rotation) n.rotation = -n.rotation;
    if (n.type === "path") {
      const v = n.view!, back = (p: Pt): Pt => axis === "x" ? { ...p, x: 2 * v[0]! + v[2]! - p.x, ...(p.in ? { in: [-p.in[0], p.in[1]] } : {}), ...(p.out ? { out: [-p.out[0], p.out[1]] } : {}) } : { ...p, y: 2 * v[1]! + v[3]! - p.y, ...(p.in ? { in: [p.in[0], -p.in[1]] } : {}), ...(p.out ? { out: [p.out[0], -p.out[1]] } : {}) };
      n.d = writePath(parsePath(n.d!).map((s) => ({ ...s, pts: s.pts.map(back) })));
    } else if (n.type === "line") n.points = (n.points ?? [0, 0, n.w, n.h]).map((p, k) => (k % 2 === (axis === "x" ? 0 : 1) ? (axis === "x" ? n.w : n.h) - p : p));
    else if (n.type === "image") { const k = axis === "x" ? "flipX" : "flipY"; n[k] = !n[k]; }
    if (n.gradient) for (const end of ["from", "to"]) { const q = [...n.gradient[end]]; q[axis === "x" ? 0 : 1] = 1 - q[axis === "x" ? 0 : 1]; n.gradient = { ...n.gradient, [end]: q }; }
    const o = turn(n.w / 2, n.h / 2, n.rotation);
    n.x = n2(c.x - o.x); n.y = n2(c.y - o.y);
  });
}

// ---- un SVG ouvert en formes
const SAFE = new Set("svg g path rect circle ellipse line polyline polygon text tspan defs linearGradient radialGradient stop clipPath use symbol title desc style".split(" ").map((t) => t.toLowerCase()));
/** Un SVG vient de n'importe où : on n'en garde que le dessin. Ni script, ni image, ni adresse à charger. */
export function cleanSvg(text: string): SVGElement | null {
  const root = new DOMParser().parseFromString(text, "image/svg+xml").documentElement;
  if (root.localName !== "svg") return null;
  for (const e of [root, ...root.querySelectorAll("*")]) {
    if (!SAFE.has(e.localName.toLowerCase())) { e.remove(); continue; }
    for (const a of [...e.attributes]) if (/^on/i.test(a.name) || (/href$/i.test(a.name) && !a.value.startsWith("#")) || /url\(\s*["']?(?!#)/i.test(a.value)) e.removeAttributeNode(a);
    if (e.localName === "style" && /@import|url\(\s*["']?(?!#)|\\/i.test(e.textContent ?? "")) e.remove();
  }
  return root as unknown as SVGElement;
}
/** Les formes d'un SVG, à la taille et à la place de l'image qu'il remplace. */
export function shapesOf(text: string, box: Box): any[] {
  const root = cleanSvg(text);
  if (!root) return [];
  setup();
  const item = paper.project.importSVG(root, { expandShapes: true, insert: false, applyMatrix: true }) as paper.Item | null;
  if (!item) return [];
  const view = (root.getAttribute("viewBox") ?? "").split(/[\s,]+/).map(Number), num = (v: string | null) => parseFloat(v ?? "") || 0;
  const w = num(root.getAttribute("width")) || view[2] || item.bounds.width || 1, h = num(root.getAttribute("height")) || view[3] || item.bounds.height || 1;
  const kx = box.w / w, ky = box.h / h, group = uid(), out: any[] = [];
  const paint = (c: paper.Color | null): any => {
    if (!c) return {};
    if (!c.gradient) return { color: c.toCSS(true), alpha: c.alpha };
    return { gradient: c };
  };
  const walk = (it: paper.Item, alpha: number) => {
    const o = alpha * it.opacity;
    if (!it.visible || (it as any).clipMask) return;
    if (it instanceof paper.PointText) return void out.push({ id: uid(), type: "text", text: it.content, auto: true, x: n2(box.x + it.bounds.x * kx), y: n2(box.y + it.bounds.y * ky), w: n2(Math.max(1, it.bounds.width * kx)), h: n2(it.bounds.height * ky), fontSize: n2(Number(it.fontSize) * ky), fill: it.fillColor?.toCSS(true) ?? "#000000", group });
    if (it instanceof paper.PathItem) {
      const made = fromPath(writePath(parsePath(it.pathData)));
      if (!made.d) return;
      const f = paint(it.fillColor), b = it.bounds, at = (p: paper.Point): [number, number] => [n2((p.x - b.x) / (b.width || 1)), n2((p.y - b.y) / (b.height || 1))];
      const g = f.gradient as paper.Color | undefined;
      return void out.push({ ...made, id: uid(), group, x: n2(box.x + made.x * kx), y: n2(box.y + made.y * ky), w: n2(made.w * kx), h: n2(made.h * ky), fill: f.color ?? (g ? "#7B6EF6" : "none"), ...(f.alpha < 1 ? { fillOpacity: n2(f.alpha) } : {}), ...(o < 1 ? { opacity: n2(o) } : {}),
        ...(g ? { gradient: { type: g.gradient!.radial ? "radial" : "linear", from: at((g as any).origin), to: at((g as any).destination), stops: g.gradient!.stops.map((s, i, all) => ({ at: n2(s.offset ?? i / Math.max(1, all.length - 1)), color: s.color.toCSS(true), opacity: n2(s.color.alpha) })) } } : {}),
        ...(it.strokeColor && it.strokeWidth ? { stroke: it.strokeColor.toCSS(true), strokeWidth: n2(it.strokeWidth * (kx + ky) / 2), cap: it.strokeCap, join: it.strokeJoin } : {}) });
    }
    for (const c of it.children ?? []) walk(c, o);
  };
  walk(item, 1);
  return out;
}
