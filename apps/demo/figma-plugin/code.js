// Module Figma : écrit la sélection (sinon la page ouverte) dans un fichier .figacrom qu'Acrom sait importer.
// Rien n'est envoyé sur le réseau : le fichier est téléchargé sur l'ordinateur.
const round = (n) => Math.round(n * 100) / 100;
const hex = (c) => "#" + [c.r, c.g, c.b].map((v) => Math.round(v * 255).toString(16).padStart(2, "0")).join("");
const BLENDS = { MULTIPLY: "multiply", SCREEN: "screen", OVERLAY: "overlay", DARKEN: "darken", LIGHTEN: "lighten", DIFFERENCE: "difference" };
const BOARDS = ["FRAME", "COMPONENT", "COMPONENT_SET", "INSTANCE", "SECTION"];
const SHAPES = ["VECTOR", "BOOLEAN_OPERATION", "STAR", "POLYGON"];

const topPaint = (paints) => (Array.isArray(paints) ? paints.filter((p) => p.visible !== false).pop() : undefined);
function colorOf(paint) {
  if (!paint) return { color: "none" };
  if (paint.type === "SOLID") return { color: hex(paint.color), opacity: paint.opacity };
  // Dégradé : première couleur.
  const stop = paint.gradientStops && paint.gradientStops[0];
  return stop ? { color: hex(stop.color), opacity: stop.color.a } : { color: "none" };
}
const weightOf = (style) => (/black|heavy|bold/i.test(style) ? (/semi/i.test(style) ? 600 : 700) : /medium/i.test(style) ? 500 : 400);

async function exportNodes(roots) {
  const nodes = [], assets = {};
  let skipped = 0, boards = 0, serial = 0;

  async function asset(hash) {
    if (!assets[hash]) {
      const image = figma.getImageByHash(hash);
      if (!image) return null;
      assets[hash] = figma.base64Encode(await image.getBytesAsync());
    }
    return hash;
  }

  async function visit(node, alpha, hidden, top) {
    const off = hidden || node.visible === false;
    const opacity = alpha * ("opacity" in node ? node.opacity : 1);
    if (node.isMask) return void skipped++;
    if (node.type === "GROUP") {
      for (const child of node.children) await visit(child, opacity, off, top);
      return;
    }
    const m = node.absoluteTransform; // [[a, c, tx], [b, d, ty]]
    const at = (x, y) => ({ x: round(m[0][0] * x + m[0][1] * y + m[0][2]), y: round(m[1][0] * x + m[1][1] * y + m[1][2]) });
    const rotation = round((Math.atan2(m[1][0], m[0][0]) * 180) / Math.PI);
    const base = Object.assign({ id: "fig" + serial++, name: node.name, w: round(node.width), h: round(node.height) }, at(0, 0));
    if (rotation) base.rotation = rotation;
    if (opacity < 1) base.opacity = round(opacity);
    if (off) base.hidden = true;
    if (BLENDS[node.blendMode]) base.blend = BLENDS[node.blendMode];

    const fill = topPaint(node.fills), stroke = topPaint(node.strokes), paint = {};
    const f = colorOf(fill);
    paint.fill = f.color;
    if (f.opacity !== undefined && f.opacity < 1) paint.fillOpacity = round(f.opacity);
    if (stroke) { paint.stroke = colorOf(stroke).color; paint.strokeWidth = typeof node.strokeWeight === "number" ? node.strokeWeight : 1; }
    const effects = (node.effects || []).filter((e) => e.visible !== false);
    const shadow = effects.find((e) => e.type === "DROP_SHADOW"), blur = effects.find((e) => e.type === "LAYER_BLUR");
    if (shadow) paint.shadow = { color: hex(shadow.color), opacity: round(shadow.color.a), x: shadow.offset.x, y: shadow.offset.y, blur: shadow.radius };
    if (blur) paint.blur = blur.radius;
    const radius = typeof node.cornerRadius === "number" ? node.cornerRadius : node.topLeftRadius || 0;
    if (radius) base.radius = radius;

    if (top && BOARDS.includes(node.type)) {
      boards++;
      nodes.push(Object.assign(base, { type: "frame", fill: paint.fill === "none" ? "#ffffff" : paint.fill }));
    } else if (fill && fill.type === "IMAGE" && fill.imageHash && (await asset(fill.imageHash))) {
      nodes.push(Object.assign(base, { type: "image", asset: fill.imageHash, stroke: paint.stroke, strokeWidth: paint.strokeWidth, shadow: paint.shadow }));
      if (!("children" in node)) return;
    } else if (node.type === "TEXT") {
      const first = node.getStyledTextSegments(["fontName", "fontSize", "fills", "lineHeight", "letterSpacing", "textCase"])[0];
      if (!first) return;
      const color = colorOf(topPaint(first.fills)), line = first.lineHeight, space = first.letterSpacing;
      nodes.push(Object.assign(base, paint, {
        type: "text", text: node.characters, fontSize: first.fontSize, font: first.fontName.family, weight: weightOf(first.fontName.style), w: base.w + 2,
        lineHeight: line.unit === "PIXELS" ? round(line.value / first.fontSize) : line.unit === "PERCENT" ? round(line.value / 100) : 1.2,
        letterSpacing: space.unit === "PERCENT" ? round((space.value * first.fontSize) / 100) : space.value,
        align: { CENTER: "center", RIGHT: "right", JUSTIFIED: "justify" }[node.textAlignHorizontal] || "left",
        case: { UPPER: "upper", LOWER: "lower", TITLE: "title" }[first.textCase],
        fill: color.color === "none" ? "#000000" : color.color,
      }));
      return;
    } else if (node.type === "LINE") {
      const a = at(0, 0), b = at(node.width, 0);
      nodes.push(Object.assign(base, paint, { type: "line", rotation: 0, x: a.x, y: a.y, w: Math.max(1, Math.abs(b.x - a.x)), h: Math.max(1, Math.abs(b.y - a.y)), points: [0, 0, round(b.x - a.x), round(b.y - a.y)], stroke: paint.stroke || "#000000" }));
      return;
    } else if (SHAPES.includes(node.type)) {
      const geometry = node.fillGeometry && node.fillGeometry.length ? node.fillGeometry : node.vectorPaths;
      if (!geometry || !geometry.length) return void skipped++;
      nodes.push(Object.assign(base, paint, { type: "path", d: geometry.map((g) => g.data).join(" "), m: [m[0][0], m[1][0], m[0][1], m[1][1], m[0][2], m[1][2]] }));
      return;
    } else if (node.type === "ELLIPSE") {
      nodes.push(Object.assign(base, paint, { type: "ellipse" }));
      return;
    } else if (node.type === "RECTANGLE" || "children" in node) {
      // Un cadre imbriqué sans fond ni contour ne se voit pas : seul son contenu est repris.
      if (node.type === "RECTANGLE" || paint.fill !== "none" || paint.stroke) nodes.push(Object.assign(base, paint, { type: "rect" }));
    } else return void skipped++;

    if ("children" in node) for (const child of node.children) await visit(child, opacity, off, false);
  }

  for (const root of roots) await visit(root, 1, false, true);
  return { format: "acrom-figma", version: 1, boards, skipped, nodes, assets };
}

if (typeof figma !== "undefined" && figma.showUI) {
  figma.showUI(__html__, { width: 320, height: 150 });
  const selection = figma.currentPage.selection;
  exportNodes(selection.length ? selection : figma.currentPage.children).then(
    (data) => figma.ui.postMessage({ name: figma.root.name, scope: selection.length ? "la sélection" : "la page", data }),
    (e) => figma.ui.postMessage({ error: String((e && e.message) || e) }),
  );
  figma.ui.onmessage = () => figma.closePlugin();
}
