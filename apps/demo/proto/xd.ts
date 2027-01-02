// Lecture d'un fichier Adobe XD (.xd) : une archive ZIP de JSON. On en tire les planches, formes, tracés,
// textes et images, au format du canevas Acrom. Ce qui n'a pas d'équivalent est compté dans `skipped`.
import { strFromU8, unzipSync } from "fflate";

export type XdNode = Record<string, any> & { id: string; type: string; x: number; y: number; w: number; h: number };
export type XdResult = { nodes: XdNode[]; assets: Record<string, { bytes: Uint8Array; ext: string }>; boards: number; skipped: number };
type M = [number, number, number, number, number, number];

const ID: M = [1, 0, 0, 1, 0, 0];
const mul = (p: M, c: M): M => [p[0] * c[0] + p[2] * c[1], p[1] * c[0] + p[3] * c[1], p[0] * c[2] + p[2] * c[3], p[1] * c[2] + p[3] * c[3], p[0] * c[4] + p[2] * c[5] + p[4], p[1] * c[4] + p[3] * c[5] + p[5]];
const matrix = (t: any): M => (t ? [t.a ?? 1, t.b ?? 0, t.c ?? 0, t.d ?? 1, t.tx ?? 0, t.ty ?? 0] : ID);
const apply = (m: M, x: number, y: number) => ({ x: m[0] * x + m[2] * y + m[4], y: m[1] * x + m[3] * y + m[5] });
const round = (n: number) => Math.round(n * 100) / 100;

/** Rectangle englobant d'un tracé SVG (points de contrôle compris : suffisant pour placer et redimensionner). */
export function pathBox(d: string): [number, number, number, number] {
  const xs: number[] = [], ys: number[] = [];
  let x = 0, y = 0, sx = 0, sy = 0;
  for (const [, cmd, rest] of d.matchAll(/([MLHVCSQTAZ])([^MLHVCSQTAZ]*)/gi)) {
    const n = (rest!.match(/-?(\d*\.\d+|\d+\.?)(e[-+]?\d+)?/gi) ?? []).map(Number);
    const c = cmd!.toUpperCase(), rel = cmd !== c;
    if (c === "Z") { x = sx; y = sy; continue; }
    const step = ({ M: 2, L: 2, T: 2, H: 1, V: 1, S: 4, Q: 4, C: 6, A: 7 } as Record<string, number>)[c]!;
    for (let i = 0; i + step <= n.length; i += step) {
      const bx = rel ? x : 0, by = rel ? y : 0;
      if (c === "H") x = bx + n[i]!;
      else if (c === "V") y = by + n[i]!;
      else {
        if (c !== "A") for (let k = 0; k < step - 2; k += 2) { xs.push(bx + n[i + k]!); ys.push(by + n[i + k + 1]!); }
        x = bx + n[i + step - 2]!; y = by + n[i + step - 1]!;
      }
      xs.push(x); ys.push(y);
      if (c === "M" && i === 0) { sx = x; sy = y; }
    }
  }
  if (!xs.length) return [0, 0, 1, 1];
  const left = Math.min(...xs), top = Math.min(...ys);
  return [round(left), round(top), round(Math.max(...xs) - left) || 1, round(Math.max(...ys) - top) || 1];
}

function extension(b: Uint8Array) {
  if (b[0] === 0x89 && b[1] === 0x50) return "png";
  if (b[0] === 0xff && b[1] === 0xd8) return "jpg";
  if (b[0] === 0x47 && b[1] === 0x49) return "gif";
  if (b[0] === 0x52 && b[1] === 0x49) return "webp";
  return /<svg/i.test(strFromU8(b.subarray(0, 300))) ? "svg" : "";
}
const hex = (c: any) => {
  const v = c?.value;
  return v ? "#" + [v.r, v.g, v.b].map((n: number) => Math.max(0, Math.min(255, Math.round(n ?? 0))).toString(16).padStart(2, "0")).join("") : undefined;
};
const BLENDS = ["multiply", "screen", "overlay", "darken", "lighten", "difference"];

export function readXd(bytes: Uint8Array, measure: (text: string, size: number, font: string, weight: number) => number = (t, s) => t.length * s * 0.55): XdResult {
  const zip = unzipSync(bytes, { filter: (f) => f.originalSize < 60 * 1024 * 1024 });
  const json = (name: string) => (zip[name] ? JSON.parse(strFromU8(zip[name]!)) : null);
  const manifest = json("manifest");
  if (!manifest) throw new Error("Ce fichier n'est pas un document Adobe XD");
  const resources = json("resources/graphics/graphicContent.agc") ?? {};
  const infos: Record<string, any> = {};
  const walkManifest = (node: any) => { if (node?.path) infos[node.path] = node; node?.children?.forEach(walkManifest); };
  walkManifest(manifest);

  const out: XdResult = { nodes: [], assets: {}, boards: 0, skipped: 0 };
  let serial = 0;
  const id = () => `xd${Date.now().toString(36)}${(serial++).toString(36)}`;

  function leaf(src: any, m: M, alpha: number, hidden: boolean): XdNode | null {
    const style = src.style ?? {};
    const scaleX = Math.hypot(m[0], m[1]) || 1, det = m[0] * m[3] - m[1] * m[2], scaleY = det / scaleX || 1;
    const base: any = { id: id(), name: src.name || undefined, rotation: round((Math.atan2(m[1], m[0]) * 180) / Math.PI) || undefined };
    const opacity = alpha * (style.opacity ?? 1);
    if (opacity < 1) base.opacity = round(opacity);
    if (hidden) base.hidden = true;
    if (BLENDS.includes(style.blendMode)) base.blend = style.blendMode;
    const fill = style.fill;
    let color: string | undefined = "none", fillOpacity: number | undefined, gradient: any;
    if (fill?.type === "solid") { color = hex(fill.color) ?? "none"; fillOpacity = fill.color?.alpha; }
    if (fill?.type === "gradient") {
      // Un dégradé droit est repris tel quel ; les autres gardent leur première couleur.
      const stops = resources.resources?.gradients?.[fill.gradient?.ref]?.stops ?? [], stop = stops[0], { x1, y1, x2, y2, units } = fill.gradient ?? {};
      if (stops.length > 1 && [x1, y1, x2, y2].every(Number.isFinite) && units === "objectBoundingBox") gradient = { type: "linear", from: [round(x1), round(y1)], to: [round(x2), round(y2)], stops: stops.map((s: any) => ({ at: s.offset ?? 0, color: hex(s.color) ?? "#b1b2b5", opacity: s.color?.alpha ?? 1 })) };
      color = hex(stop?.color) ?? "#b1b2b5"; fillOpacity = stop?.color?.alpha;
    }
    const paint: any = { fill: color, ...(gradient ? { gradient } : {}), ...(fillOpacity !== undefined && fillOpacity < 1 ? { fillOpacity } : {}) };
    if (style.stroke?.type === "solid") Object.assign(paint, { stroke: hex(style.stroke.color), strokeWidth: round((style.stroke.width ?? 1) * scaleX) });
    const drop = style.filters?.find((f: any) => /dropShadow/i.test(f.type) && f.visible !== false)?.params?.dropShadows?.[0];
    if (drop) paint.shadow = { color: hex(drop.color) ?? "#000000", opacity: drop.color?.alpha ?? 0.16, x: drop.dx ?? 0, y: drop.dy ?? 0, blur: drop.r ?? 0 };

    if (src.type === "text") {
      const lines: any[][] = (src.text?.paragraphs ?? []).flatMap((p: any) => p.lines ?? []);
      const raw: string = src.text?.rawText ?? "";
      const rows = lines.length ? lines.map((l) => l.map((r) => raw.slice(r.from, r.to)).join("").replace(/\n$/, "")) : raw.split("\n");
      const font = style.font ?? {}, size = (font.size ?? 14) * scaleY, family = font.family ?? "DM Sans";
      const weight = /bold|black|heavy/i.test(font.style ?? "") ? 700 : /semi/i.test(font.style ?? "") ? 600 : /medium/i.test(font.style ?? "") ? 500 : 400;
      const attrs = style.textAttributes ?? {}, align = attrs.paragraphAlign === "center" || attrs.paragraphAlign === "right" ? attrs.paragraphAlign : "left";
      const lineHeight = attrs.lineHeight ? round((attrs.lineHeight * scaleY) / size) : 1.2;
      const area = src.text?.frame?.type === "area" ? src.text.frame : null;
      const width = area ? area.width * scaleX : Math.max(1, ...rows.map((r) => measure(r, size, family, weight)));
      const first = lines[0]?.[0];
      // Texte « point » : l'origine est la ligne de base de la première ligne ; texte « zone » : le coin du cadre.
      const dx = area ? 0 : align === "center" ? -width / 2 : align === "right" ? -width : 0;
      const dy = area ? 0 : ((first?.y ?? 0) * scaleY - size * 0.95) / scaleY;
      const at = apply(m, dx / scaleX, dy);
      return { ...base, type: "text", x: round(at.x), y: round(at.y), w: round(width), h: round(area ? area.height * scaleY : rows.length * size * lineHeight), text: rows.join("\n"), fontSize: round(size), font: family, weight, lineHeight, align, ...(area ? {} : { auto: true }), ...paint, fill: color === "none" ? "#000000" : color };
    }

    const s = src.shape;
    if (!s) return null;
    if (s.type === "line") {
      const a = apply(m, s.x1 ?? 0, s.y1 ?? 0), b = apply(m, s.x2 ?? 0, s.y2 ?? 0);
      return { ...base, rotation: undefined, type: "line", x: round(a.x), y: round(a.y), w: Math.max(1, round(Math.abs(b.x - a.x))), h: Math.max(1, round(Math.abs(b.y - a.y))), points: [0, 0, round(b.x - a.x), round(b.y - a.y)], stroke: paint.stroke ?? "#000000", strokeWidth: paint.strokeWidth ?? 1, shadow: paint.shadow };
    }
    const box = (x: number, y: number, w: number, h: number) => { const at = apply(m, x, y); return { x: round(at.x), y: round(at.y), w: round(Math.abs(w * scaleX)), h: round(Math.abs(h * scaleY)) }; };
    const image = () => {
      const uid = fill?.type === "pattern" ? fill.pattern?.meta?.ux?.uid : null, data = uid ? zip[`resources/${uid}`] : null, ext = data ? extension(data) : "";
      if (!data || !ext) return null;
      out.assets[uid] = { bytes: data, ext };
      return uid as string;
    };
    if (s.type === "rect") {
      const asset = image(), radius = round((Array.isArray(s.r) ? s.r[0] ?? 0 : s.r ?? 0) * scaleX);
      const b = box(s.x ?? 0, s.y ?? 0, s.width ?? 0, s.height ?? 0);
      return { ...base, ...b, ...(asset ? { type: "image", asset, stroke: paint.stroke, strokeWidth: paint.strokeWidth, shadow: paint.shadow } : { type: "rect", ...paint }), ...(radius ? { radius } : {}) };
    }
    if (s.type === "circle" || s.type === "ellipse") {
      const rx = s.rx ?? s.r ?? 0, ry = s.ry ?? s.r ?? 0;
      return { ...base, ...box((s.cx ?? 0) - rx, (s.cy ?? 0) - ry, rx * 2, ry * 2), type: "ellipse", ...paint };
    }
    const d: string | undefined = s.path ?? (s.points ? "M" + s.points.map((p: any) => `${p.x} ${p.y}`).join(" L") + " Z" : undefined);
    if (!d) return null;
    const view = pathBox(d);
    return { ...base, ...box(view[0], view[1], view[2], view[3]), type: "path", d, view, ...paint };
  }

  function walk(list: any[], m: M, alpha: number, hidden: boolean, into: XdNode[]) {
    for (const src of list ?? []) {
      const next = mul(m, matrix(src.transform)), off = hidden || src.visible === false;
      if (src.type === "group") walk(src.group?.children, next, alpha * (src.style?.opacity ?? 1), off, into);
      else {
        const node = leaf(src, next, alpha, off);
        if (node) into.push(node); else out.skipped++;
      }
    }
  }

  for (const file of Object.keys(zip).filter((k) => /^artwork\/[^/]+\/graphics\/graphicContent\.agc$/.test(k))) {
    const dir = file.split("/")[1]!, content = json(file), info = infos[dir] ?? {};
    const wrapper = content?.children?.find((c: any) => c.type === "artboard");
    const found: XdNode[] = [];
    walk(wrapper ? wrapper.artboard?.children : content?.children, ID, 1, false, found);
    if (!wrapper) { out.nodes.push(...found); continue; }
    const bounds = info["uxdesign#bounds"] ?? Object.values<any>(resources.artboards ?? {}).find((a) => a.name === info.name) ?? { x: 0, y: 0, width: 1080, height: 1080 };
    // Selon les versions, le contenu d'une planche est en coordonnées du document ou de la planche.
    const within = (x0: number, y0: number) => found.filter((n) => { const cx = n.x + n.w / 2, cy = n.y + n.h / 2; return cx >= x0 && cx <= x0 + bounds.width && cy >= y0 && cy <= y0 + bounds.height; }).length;
    if (within(0, 0) > within(bounds.x, bounds.y)) for (const n of found) { n.x = round(n.x + bounds.x); n.y = round(n.y + bounds.y); }
    const fill = wrapper.style?.fill;
    out.boards++;
    out.nodes.push({ id: id(), type: "frame", name: info.name || `Planche ${out.boards}`, x: bounds.x, y: bounds.y, w: bounds.width, h: bounds.height, fill: (fill?.type === "solid" && hex(fill.color)) || "#ffffff" }, ...found);
  }
  if (!out.nodes.length) throw new Error("Aucune planche lisible dans ce fichier XD");
  return out;
}

/** Fichier écrit par le module Figma « Exporter vers Acrom » (figma-plugin/). */
export function readFigma(text: string): XdResult {
  let data: any;
  try { data = JSON.parse(text); } catch { data = null; }
  if (data?.format !== "acrom-figma" || !data.nodes?.length) throw new Error("Ce fichier ne vient pas du module Figma d'Acrom, ou il est vide");
  const assets: XdResult["assets"] = {};
  for (const [key, b64] of Object.entries<string>(data.assets ?? {})) {
    const bytes = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0)), ext = extension(bytes);
    if (ext) assets[key] = { bytes, ext };
  }
  const stamp = Date.now().toString(36);
  const nodes = (data.nodes as any[]).map(({ m, ...n }, i): XdNode => {
    const node = { ...n, id: `${stamp}${i}` };
    if (n.type !== "path") return node;
    // Un tracé est placé par le coin de son rectangle englobant.
    const view = pathBox(n.d), at = apply(m as M, view[0], view[1]);
    return { ...node, view, x: round(at.x), y: round(at.y), w: view[2], h: view[3] };
  });
  return { nodes, assets, boards: data.boards ?? 0, skipped: data.skipped ?? 0 };
}
