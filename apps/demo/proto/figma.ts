// Un fichier Figma lu par son lien (API de Figma), remis au format du module Figma « Exporter vers ADÈS » :
// `readFigma` s'occupe du reste. Les pages du fichier sont posées côte à côte.
import { readFigma, type XdResult } from "./xd";

const BOARDS = ["FRAME", "COMPONENT", "COMPONENT_SET", "INSTANCE", "SECTION"];
const SHAPES = ["VECTOR", "BOOLEAN_OPERATION", "STAR", "REGULAR_POLYGON"];
const BLENDS: Record<string, string> = { MULTIPLY: "multiply", SCREEN: "screen", OVERLAY: "overlay", DARKEN: "darken", LIGHTEN: "lighten", DIFFERENCE: "difference" };
const GAP = 400;
const round = (n: number) => Math.round(n * 100) / 100;
const hex = (c: any) => "#" + [c.r, c.g, c.b].map((v: number) => Math.round(v * 255).toString(16).padStart(2, "0")).join("");
const top = (paints: any) => (Array.isArray(paints) ? paints.filter((p) => p.visible !== false).pop() : undefined);
function colorOf(paint: any): { color: string; opacity?: number } {
  if (paint?.type === "SOLID") return { color: hex(paint.color), opacity: (paint.opacity ?? 1) * (paint.color.a ?? 1) };
  const stop = paint?.gradientStops?.[0]; // dégradé : première couleur
  return stop ? { color: hex(stop.color), opacity: stop.color.a } : { color: "none" };
}
type L = [number, number, number, number];

export function fromFigma(file: { document: any; images?: Record<string, string> }): XdResult {
  const nodes: any[] = [], images = file.images ?? {};
  let boards = 0, skipped = 0, serial = 0;

  function visit(node: any, alpha: number, hidden: boolean, parent: L, first: boolean, dx: number) {
    const off = hidden || node.visible === false, opacity = alpha * (node.opacity ?? 1);
    if (node.isMask) return void skipped++;
    const t = node.relativeTransform, own: L = t ? [t[0][0], t[1][0], t[0][1], t[1][1]] : [1, 0, 0, 1];
    const l: L = [parent[0] * own[0] + parent[2] * own[1], parent[1] * own[0] + parent[3] * own[1], parent[0] * own[2] + parent[2] * own[3], parent[1] * own[2] + parent[3] * own[3]];
    const inside = () => { for (const child of node.children ?? []) visit(child, opacity, off, l, false, dx); };
    if (node.type === "GROUP") return inside();
    const box = node.absoluteBoundingBox;
    if (!box) return void skipped++;
    const w = node.size?.x ?? box.width, h = node.size?.y ?? box.height;
    // Tourné ou non, un élément garde le centre de son rectangle englobant.
    const ox = box.x + box.width / 2 - (l[0] * w + l[2] * h) / 2 + dx, oy = box.y + box.height / 2 - (l[1] * w + l[3] * h) / 2;
    const at = (x: number, y: number) => ({ x: round(l[0] * x + l[2] * y + ox), y: round(l[1] * x + l[3] * y + oy) });
    const base: any = { id: "fig" + serial++, name: node.name, w: round(w), h: round(h), ...at(0, 0) };
    const rotation = round((Math.atan2(l[1], l[0]) * 180) / Math.PI);
    if (rotation) base.rotation = rotation;
    if (opacity < 1) base.opacity = round(opacity);
    if (off) base.hidden = true;
    if (BLENDS[node.blendMode]) base.blend = BLENDS[node.blendMode];
    const fill = top(node.fills), stroke = top(node.strokes), f = colorOf(fill), paint: any = { fill: f.color };
    if (f.opacity !== undefined && f.opacity < 1) paint.fillOpacity = round(f.opacity);
    if (/^GRADIENT_(LINEAR|RADIAL)$/.test(fill?.type) && fill.gradientHandlePositions?.length > 1) {
      const [a, b] = fill.gradientHandlePositions, see = fill.opacity ?? 1;
      paint.gradient = { type: fill.type === "GRADIENT_RADIAL" ? "radial" : "linear", from: [round(a.x), round(a.y)], to: [round(b.x), round(b.y)], stops: fill.gradientStops.map((s: any) => ({ at: round(s.position), color: hex(s.color), opacity: round((s.color.a ?? 1) * see) })) };
    }
    if (stroke) { paint.stroke = colorOf(stroke).color; paint.strokeWidth = node.strokeWeight ?? 1; }
    const effects = (node.effects ?? []).filter((e: any) => e.visible !== false);
    const shadow = effects.find((e: any) => e.type === "DROP_SHADOW"), blur = effects.find((e: any) => e.type === "LAYER_BLUR");
    if (shadow) paint.shadow = { color: hex(shadow.color), opacity: round(shadow.color.a), x: shadow.offset.x, y: shadow.offset.y, blur: shadow.radius };
    if (blur) paint.blur = blur.radius;
    const radius = node.cornerRadius ?? node.rectangleCornerRadii?.[0] ?? 0;
    if (radius) base.radius = radius;

    if (first && BOARDS.includes(node.type)) {
      boards++;
      nodes.push({ ...base, type: "frame", fill: paint.fill === "none" ? "#ffffff" : paint.fill, ...(paint.gradient ? { gradient: paint.gradient } : {}) });
    } else if (fill?.type === "IMAGE" && images[fill.imageRef]) {
      nodes.push({ ...base, type: "image", asset: fill.imageRef, stroke: paint.stroke, strokeWidth: paint.strokeWidth, shadow: paint.shadow });
    } else if (node.type === "TEXT") {
      const s = node.style ?? {}, size = s.fontSize ?? 14;
      return void nodes.push({ ...base, ...paint, type: "text", text: node.characters ?? "", fontSize: size, font: s.fontFamily, weight: s.fontWeight ?? 400, w: base.w + 2, lineHeight: s.lineHeightPx ? round(s.lineHeightPx / size) : 1.2, letterSpacing: s.letterSpacing ?? 0,
        align: ({ CENTER: "center", RIGHT: "right", JUSTIFIED: "justify" } as any)[s.textAlignHorizontal] ?? "left", case: ({ UPPER: "upper", LOWER: "lower", TITLE: "title" } as any)[s.textCase], fill: paint.fill === "none" ? "#000000" : paint.fill });
    } else if (node.type === "LINE") {
      const a = at(0, 0), b = at(w, 0), x = round(b.x - a.x), y = round(b.y - a.y);
      return void nodes.push({ ...base, ...paint, type: "line", rotation: 0, w: Math.max(1, Math.abs(x)), h: Math.max(1, Math.abs(y)), points: [0, 0, x, y], stroke: paint.stroke ?? "#000000" });
    } else if (SHAPES.includes(node.type)) {
      const filled = node.fillGeometry?.length, shape = filled ? node.fillGeometry : node.strokeGeometry;
      if (!shape?.length) return void skipped++;
      // Un trait sans fond est donné par son contour : on le remplit de la couleur du trait.
      const look = filled ? paint : { ...paint, fill: paint.stroke ?? "#000000", stroke: undefined, strokeWidth: undefined };
      return void nodes.push({ ...base, ...look, type: "path", d: shape.map((g: any) => g.path).join(" "), m: [...l, ox, oy] });
    } else if (node.type === "ELLIPSE") {
      return void nodes.push({ ...base, ...paint, type: "ellipse" });
    } else if (node.type === "RECTANGLE" || node.children) {
      // Un cadre imbriqué sans fond ni contour ne se voit pas : seul son contenu est repris.
      if (node.type === "RECTANGLE" || paint.fill !== "none" || paint.stroke) nodes.push({ ...base, ...paint, type: "rect" });
    } else return void skipped++;
    inside();
  }

  const doc = file.document;
  const pages = doc.type === "DOCUMENT" ? doc.children ?? [] : doc.type === "CANVAS" ? [doc] : [{ children: [doc] }];
  let right = 0;
  for (const page of pages) {
    const boxes = (page.children ?? []).map((n: any) => n.absoluteBoundingBox).filter(Boolean);
    if (!boxes.length) continue;
    const left = Math.min(...boxes.map((b: any) => b.x));
    for (const node of page.children) visit(node, 1, false, [1, 0, 0, 1], true, right - left);
    right += Math.max(...boxes.map((b: any) => b.x + b.width)) - left + GAP;
  }
  if (!nodes.length) throw new Error("ce fichier Figma est vide");
  return readFigma(JSON.stringify({ format: "acrom-figma", boards, skipped, nodes, assets: images }));
}
