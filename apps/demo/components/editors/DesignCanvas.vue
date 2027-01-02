<script setup lang="ts">
// Design à la manière de Penpot / Adobe XD : planches sur un plan libre, barre d'outils flottante,
// règles, et une barre en haut pour l'élément choisi ou le mode prototype. Le chat de THREE est à droite : pas de second
// panneau. Les calques sont listés par l'explorateur.
import { toBase64, toPdf, toSvg } from "~/proto/export";
import ImportFrom from "./ImportFrom.vue";
import Ico from "./Ico.vue";
import { bounds, copies, cssFill, dashOf, filterOf, konvaFill, MARK, newGradient, restack, rgba, snap, spread, uid, withGroup, type Adjust, type Box, type Gradient, type Stop } from "./design";
import { combine, flip, fromPath, insertAt, outline, parsePath, rub, setPath, shapesOf, smooth, starPath, writePath, type Mix, type Pt } from "./vector";
import Konva from "konva";
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch, watchEffect } from "vue";

const props = defineProps<{ text: string; ws: any; name: string }>();
const emit = defineEmits<{ change: [content: string] }>();

type Shadow = { color: string; x: number; y: number; blur: number; opacity: number };
type Node = {
  id: string; type: "frame" | "rect" | "ellipse" | "text" | "line" | "image" | "path"; d?: string; view?: number[]; auto?: boolean; name?: string; hidden?: boolean; locked?: boolean;
  x: number; y: number; w: number; h: number; rotation?: number; radius?: number; opacity?: number; blend?: string; ratio?: boolean;
  group?: string; gradient?: Gradient; fill?: string; fillOpacity?: number; stroke?: string; strokeWidth?: number; shadow?: Shadow; blur?: number; points?: number[]; src?: string; link?: string;
  text?: string; fontSize?: number; font?: string; weight?: number; lineHeight?: number; letterSpacing?: number; align?: string; case?: string;
  // Dessin : polygone ou étoile, contour, masque (« mask » est la forme, « clip » ce qu'elle découpe).
  star?: { sides: number; hollow: number }; dash?: string; cap?: string; join?: string; mask?: boolean; clip?: string;
  // Image : la partie gardée (de 0 à 1), les réglages et les passages de gomme. Le fichier, lui, ne change jamais.
  crop?: Box; flipX?: boolean; flipY?: boolean; adjust?: Adjust; rubs?: { size: number; points: number[] }[];
};
function parse() {
  let d: any = {};
  try { d = JSON.parse(props.text); } catch { /* fichier vide */ }
  const nodes = (d.nodes || []) as Node[];
  const out = { w: d.w || 800, h: d.h || 600, bg: d.bg || "#ffffff", nodes };
  // Ancien format (un seul plan de travail) : il devient la première planche.
  if (!d.boards) nodes.unshift({ id: "board", type: "frame", name: "Board", x: 0, y: 0, w: out.w, h: out.h, fill: out.bg });
  return { ...out, boards: true, seen: (d.seen || []) as string[] };
}
const doc = ref(parse());
// La sélection : un ou plusieurs éléments ; le dernier choisi est celui que montrent les réglages.
const chosen = ref<string[]>([]), selected = computed({ get: () => chosen.value.at(-1) ?? "", set: (id: string) => (chosen.value = id ? [id] : []) });
const tool = ref("select"), zoom = ref(1), spacing = ref(false), dropping = ref(false);
const proto = ref(false), more = ref(false), editing = ref(false), playing = ref(""), shots = ref<Record<string, string>>({});
const sel = computed(() => doc.value.nodes.find((n) => n.id === selected.value));
const many = computed(() => doc.value.nodes.filter((n) => chosen.value.includes(n.id)));
const frames = computed(() => doc.value.nodes.filter((n) => n.type === "frame"));
const inFrame = (n: Node, f: Node) => n !== f && n.type !== "frame" && n.x + n.w / 2 >= f.x && n.x + n.w / 2 <= f.x + f.w && n.y + n.h / 2 >= f.y && n.y + n.h / 2 <= f.y + f.h;
const parentOf = (n: Node) => [...frames.value].reverse().find((f) => inFrame(n, f));

const host = ref<HTMLElement>(), top = ref<HTMLCanvasElement>(), left = ref<HTMLCanvasElement>(), editor = ref<HTMLTextAreaElement>();
let stage: Konva.Stage, layer: Konva.Layer, tr: Konva.Transformer, badge: Konva.Label, observer: ResizeObserver;
const images = new Map<string, HTMLImageElement>();
const past: string[] = [], future: string[] = [];
let last = JSON.stringify(doc.value);
const save = () => emit("change", JSON.stringify(doc.value, null, 1));

function commit() {
  const next = JSON.stringify(doc.value);
  if (next === last) return;
  past.push(last); future.length = 0; last = next;
  save(); draw();
}
function travel(from: string[], to: string[]) {
  const s = from.pop();
  if (!s) return;
  to.push(last); last = s; doc.value = JSON.parse(s);
  chosen.value = chosen.value.filter((id) => doc.value.nodes.some((n) => n.id === id));
  save(); draw();
}
function add(n: Partial<Node> & { type: Node["type"] }) {
  const node = { id: uid(), x: 60, y: 60, w: 200, h: 140, ...n } as Node;
  doc.value.nodes.push(node);
  selected.value = node.id; tool.value = "select";
  commit();
}
const LABEL = { frame: "Board", rect: "Rectangle", ellipse: "Ellipse", text: "Texte", line: "Trait", image: "Image", path: "Tracé" };
const label = (n: Node) => n.name || (n.type === "text" ? n.text?.slice(0, 24) : n.type === "image" ? n.src?.split("/").pop() : "") || LABEL[n.type];
const boardName = () => (frames.value.length ? `Board ${frames.value.length + 1}` : "Board");

/** Nouvelle planche à droite des autres, aux dimensions de la planche sélectionnée. */
function addBoard() {
  const model = sel.value?.type === "frame" ? sel.value : frames.value.at(-1);
  const list = doc.value.nodes;
  add({ type: "frame", name: boardName(), fill: "#ffffff", w: model?.w ?? 800, h: model?.h ?? 600, x: list.length ? Math.round(Math.max(...list.map((n) => n.x + n.w)) + 80) : 0, y: model?.y ?? 0 });
  show(sel.value);
}

const DESIGN = /\.(xd|figacrom)$/i;

// ---- images
function image(src: string) {
  let img = images.get(src);
  if (!img) { img = new Image(); img.onload = () => redraw(); img.src = props.ws.raw(src); images.set(src, img); }
  return img;
}
/** L'image telle qu'elle se montre : recadrée, retournée, réglée et gommée, sans toucher au fichier. */
const pictures = new Map<string, { key: string; canvas: HTMLCanvasElement }>();
function picture(n: Node, slot = n.id): HTMLImageElement | HTMLCanvasElement {
  const img = image(n.src!), css = filterOf(n.adjust);
  if (!img.naturalWidth || !(css || n.crop || n.flipX || n.flipY || n.rubs?.length)) return img;
  const c = n.crop ?? { x: 0, y: 0, w: 1, h: 1 }, svg = /\.svg$/i.test(n.src!), most = 4096;
  const k = Math.min(Math.max(1, svg ? (n.w * 2) / (img.naturalWidth * c.w) : 1), most / (img.naturalWidth * c.w), most / (img.naturalHeight * c.h));
  const w = Math.max(1, Math.round(img.naturalWidth * c.w * k)), h = Math.max(1, Math.round(img.naturalHeight * c.h * k)), key = JSON.stringify([n.src, img.src, c, n.flipX, n.flipY, css, n.rubs, w, h]);
  const had = pictures.get(slot);
  if (had?.key === key) return had.canvas;
  const canvas = Object.assign(document.createElement("canvas"), { width: w, height: h }), g = canvas.getContext("2d")!;
  g.setTransform(n.flipX ? -1 : 1, 0, 0, n.flipY ? -1 : 1, n.flipX ? w : 0, n.flipY ? h : 0);
  const fw = w / c.w, fh = h / c.h;
  g.filter = css || "none";
  g.drawImage(img, -c.x * fw, -c.y * fh, fw, fh);
  g.filter = "none"; g.globalCompositeOperation = "destination-out"; g.lineCap = g.lineJoin = "round";
  for (const r of n.rubs ?? []) {
    g.lineWidth = r.size * fw; g.beginPath();
    for (let i = 0; i < r.points.length; i += 2) g.lineTo((r.points[i]! - c.x) * fw, (r.points[i + 1]! - c.y) * fh);
    if (r.points.length === 2) g.lineTo((r.points[0]! - c.x) * fw + 0.01, (r.points[1]! - c.y) * fh);
    g.stroke();
  }
  pictures.set(slot, { key, canvas });
  return canvas;
}
let pendingDraw: any;
const redraw = () => { clearTimeout(pendingDraw); pendingDraw = setTimeout(draw, 120); };
/** Pose une image du Space dans la planche visée, à la bonne proportion. */
function place(src: string, at?: { x: number; y: number }) {
  if (DESIGN.test(src)) return void fetch(props.ws.raw(src)).then((r) => r.arrayBuffer()).then((b) => importDesign(new Uint8Array(b), src.split("/").pop()!));
  if (!doc.value.seen.includes(src)) doc.value.seen.push(src);
  const img = new Image();
  img.onload = () => {
    const f = frames.value.find((x) => at && at.x >= x.x && at.x <= x.x + x.w && at.y >= x.y && at.y <= x.y + x.h) ?? (sel.value?.type === "frame" ? sel.value : frames.value[0]);
    const box = f ?? { x: 0, y: 0, w: 800, h: 600 };
    const w0 = img.naturalWidth || 600, h0 = img.naturalHeight || 600, k = Math.min(/\.svg$/i.test(src) ? Infinity : 1, (box.w * 0.5) / w0, (box.h * 0.5) / h0);
    const w = Math.round(w0 * k), h = Math.round(h0 * k);
    images.set(src, img);
    add({ type: "image", src, w, h, x: Math.round(at ? at.x - w / 2 : box.x + (box.w - w) / 2), y: Math.round(at ? at.y - h / 2 : box.y + (box.h - h) / 2) });
  };
  img.onerror = () => props.ws.toast(`Image illisible : ${src}`);
  img.src = props.ws.raw(src);
}
/** Ajoute les planches d'un fichier Adobe XD ou Figma à droite du contenu existant. */
async function importDesign(bytes: Uint8Array | object, file: string) {
  try {
    const { readXd, readFigma } = await import("~/proto/xd");
    const g = document.createElement("canvas").getContext("2d")!;
    const r = !(bytes instanceof Uint8Array) ? (await import("~/proto/figma")).fromFigma(bytes as any) : /\.figacrom$/i.test(file) ? readFigma(new TextDecoder().decode(bytes)) : readXd(bytes, (t, size, font, weight) => { g.font = `${weight} ${size}px "${font}", sans-serif`; return Math.ceil(g.measureText(t).width) + 2; });
    const base = file.replace(DESIGN, ""), stamp = Date.now().toString(36);
    const files = Object.entries(r.assets).map(([uid, a]) => new File([a.bytes as BlobPart], `${stamp}-${uid.slice(0, 12)}.${a.ext}`, { type: a.ext === "svg" ? "image/svg+xml" : `image/${a.ext === "jpg" ? "jpeg" : a.ext}` }));
    const folder = props.name.slice(0, Math.max(0, props.name.lastIndexOf("/")));
    const sources: Record<string, string> = {};
    if (files.length) {
      const paths: string[] = await props.ws.upload(files, `${folder ? folder + "/" : ""}${base} (images)`, undefined, false);
      Object.keys(r.assets).forEach((uid) => { const p = paths.find((x) => x.split("/").pop()!.startsWith(`${stamp}-${uid.slice(0, 12)}`)); if (p) sources[uid] = p; });
    }
    const list = doc.value.nodes;
    const dx = (list.length ? Math.max(...list.map((n) => n.x + n.w)) + 160 : 0) - Math.min(...r.nodes.map((n) => n.x)), dy = -Math.min(...r.nodes.map((n) => n.y));
    for (const { asset, ...n } of r.nodes) {
      if (asset && !sources[asset]) continue;
      list.push({ ...n, ...(asset ? { src: sources[asset] } : {}), x: Math.round(n.x + dx), y: Math.round(n.y + dy) } as Node);
    }
    selected.value = "";
    commit(); show();
    props.ws.toast(`« ${base} » importé : ${r.boards} planche(s), ${r.nodes.length - r.boards} élément(s)${r.skipped ? `, ${r.skipped} non repris` : ""}`);
  } catch (e: any) { props.ws.toast(`Import impossible : ${e.message}`); }
}
const importing = ref(false);
async function importFiles(files: File[], at?: { x: number; y: number }) {
  const xd = files.filter((f) => DESIGN.test(f.name));
  for (const f of xd) await importDesign(new Uint8Array(await f.arrayBuffer()), f.name);
  if (files.some((f) => /\.fig$/i.test(f.name))) props.ws.toast("Un .fig ne s'ouvre pas ici : exporte-le avec le module Figma « Exporter vers ADES SYSTEM »");
  if (xd.length && files.length === xd.length) return;
  const pics = files.filter((f) => /^image\//.test(f.type));
  if (!pics.length) return props.ws.toast("Formats acceptés : PNG, JPG, GIF, WebP, SVG");
  const folder = props.name.slice(0, Math.max(0, props.name.lastIndexOf("/")));
  for (const path of await props.ws.upload(pics, folder, undefined, false)) place(path, at);
}
/** Toutes les images du dossier sont sur le plan : celles qui manquent sont posées en rangée sous les planches. */
async function gatherImages() {
  const folder = (p: string) => p.slice(0, Math.max(0, p.lastIndexOf("/")));
  const known = () => new Set([...doc.value.seen, ...doc.value.nodes.map((n) => n.src)]);
  const missing = props.ws.entries.filter((e: any) => !e.folder && /\.(png|jpe?g|gif|webp|svg)$/i.test(e.path) && folder(e.path) === folder(props.name) && !known().has(e.path)).map((e: any) => e.path as string);
  if (!missing.length) return;
  const loadedImages = await Promise.all(missing.map((src: string) => new Promise<[string, HTMLImageElement | null]>((done) => { const img = new Image(); img.onload = () => done([src, img]); img.onerror = () => done([src, null]); img.src = props.ws.raw(src); })));
  const list = doc.value.nodes;
  let x = Math.min(0, ...list.map((n) => n.x));
  const y = list.length ? Math.max(...list.map((n) => n.y + n.h)) + 80 : 0;
  for (const [src, img] of loadedImages) {
    if (!img || known().has(src)) continue;
    const w0 = img.naturalWidth || 400, h0 = img.naturalHeight || 400, k = Math.min(/\.svg$/i.test(src) ? Infinity : 1, 400 / w0, 400 / h0);
    const w = Math.round(w0 * k), h = Math.round(h0 * k);
    images.set(src, img);
    doc.value.seen.push(src);
    list.push({ id: uid(), type: "image", src, x, y, w, h });
    x += w + 60;
  }
  commit();
}
let gathering: any;
watch(() => props.ws.entries.map((e: any) => e.path).join("|"), () => { clearTimeout(gathering); gathering = setTimeout(gatherImages, 800); });
onBeforeUnmount(() => clearTimeout(gathering));
function drop(e: DragEvent) {
  dropping.value = false;
  stage.setPointersPositions(e);
  importFiles([...(e.dataTransfer?.files ?? [])], stage.getRelativePointerPosition()!);
}
// Copier, couper, coller passent par le presse-papiers : on colle aussi d'un plan à l'autre.
const typing = (e: Event) => (e.target as HTMLElement).closest?.("input, textarea, select, [contenteditable]");
/** La sélection, avec ce que contiennent les planches choisies. */
const whole = () => doc.value.nodes.filter((n) => chosen.value.includes(n.id) || many.value.some((f) => f.type === "frame" && inFrame(n, f)));
function toClip(e: ClipboardEvent) {
  if (typing(e) || !chosen.value.length || String(getSelection())) return;
  e.preventDefault();
  e.clipboardData!.setData("text/plain", JSON.stringify({ [MARK]: whole() }));
  if (e.type === "cut") erase();
}
let pasted = { text: "", times: 0 }, inPlace = false;
function put(list: Node[], dx: number, dy: number) {
  const made = copies(list, dx, dy);
  doc.value.nodes.push(...made);
  chosen.value = made.filter((n) => n.type === "frame" || !made.some((f) => f.type === "frame" && inFrame(n, f))).map((n) => n.id);
  tool.value = "select";
  commit();
}
function paste(e: ClipboardEvent) {
  const files = [...(e.clipboardData?.files ?? [])], text = e.clipboardData?.getData("text/plain") ?? "";
  if (!typing(e) && !files.length && text.trim()) {
    e.preventDefault();
    let list: Node[] | undefined;
    try { list = JSON.parse(text)[MARK]; } catch { /* du texte ordinaire devient un texte sur le plan */ }
    if (!Array.isArray(list)) { const c = stage.getAbsoluteTransform().copy().invert().point({ x: stage.width() / 2, y: stage.height() / 2 }); return add({ type: "text", text, auto: true, x: Math.round(c.x), y: Math.round(c.y), w: 160, h: 20 * text.split("\n").length, fontSize: 14, fill: "#1A1830" }); }
    if (!list.length) return;
    pasted = { text, times: inPlace ? 0 : pasted.text === text ? pasted.times + 1 : 1 };
    const d = list.some((n) => n.type === "frame") && !inPlace ? { x: Math.max(...doc.value.nodes.map((n) => n.x + n.w), 0) + 80 - bounds(list).x, y: 0 } : { x: 20 * pasted.times, y: 20 * pasted.times };
    return put(list, Math.round(d.x), d.y);
  }
  if (files.length && !(e.target as HTMLElement).matches("input, textarea, [contenteditable]")) { e.preventDefault(); importFiles(files.map((f) => new File([f], `collage-${Date.now()}.png`, { type: f.type }))); }
}
watch(() => props.ws.placing.length, () => { while (props.ws.placing.length) place(props.ws.placing.shift()); });

// ---- dessin
const paint = (n: Node, fallback?: string) => { const c = n.fill ?? fallback; return c && c !== "none" ? rgba(c, n.fillOpacity ?? 1) : "rgba(0,0,0,0.001)"; };
const cased = (n: Node) => { const t = n.text ?? ""; return n.case === "upper" ? t.toUpperCase() : n.case === "lower" ? t.toLowerCase() : n.case === "title" ? t.replace(/(^|\s)\p{L}/gu, (c) => c.toUpperCase()) : t; };
/** Le rectangle de l'élément dans son propre repère, où se posent les dégradés. */
const own = (n: Node) => (n.type === "ellipse" ? { x: -n.w / 2, y: -n.h / 2, w: n.w, h: n.h } : { x: 0, y: 0, w: n.w, h: n.h });
/** Une planche remplie ne se déplace qu'une fois choisie : sinon, glisser dessus entoure des éléments. */
const fixed = (n: Node) => n.type === "frame" && !chosen.value.includes(n.id) && doc.value.nodes.some((c) => inFrame(c, n));
/** Passe du repère du tracé à celui du plan. */
function inner(n: Node, s: any): Konva.Transform {
  const t = s.getTransform().copy();
  if (n.type === "path") { t.scale(n.w / n.view![2]!, n.h / n.view![3]!); t.translate(-n.view![0]!, -n.view![1]!); }
  return t;
}
function tracePath(n: Node, common: any) {
  let key = "", path: Path2D;
  const s: any = new Konva.Shape({ ...common, width: n.w, height: n.h, fill: paint(n), sceneFunc: (c: any, me: any) => c.fillStrokeShape(me), hitFunc: (c: any, me: any) => c.fillStrokeShape(me) });
  const now = () => { const d = s.live ?? n.d, k = `${d}|${n.w}|${n.h}`; if (k !== key) { key = k; const [x, y, w, h] = n.view as [number, number, number, number], kx = n.w / w, ky = n.h / h; path = new Path2D(); path.addPath(new Path2D(d), new DOMMatrix([kx, 0, 0, ky, -x * kx, -y * ky])); } return path; };
  s._fillFunc = s._fillFuncHit = (c: any) => c._context.fill(now());
  s._strokeFunc = s._strokeFuncHit = (c: any) => c._context.stroke(now());
  return s as Konva.Shape;
}
/** Ce qui dépasse de la forme du masque ne se voit pas et ne se clique pas. */
function clipped(s: any, id: string) {
  for (const how of ["drawScene", "drawHit"]) {
    const plain = s[how].bind(s);
    s[how] = (can: any, top: any, ...rest: any[]) => {
      const m = layer.findOne(`#${id}`), n = doc.value.nodes.find((x) => x.id === id);
      if (!m || !n) return plain(can, top, ...rest);
      const c = (can ?? (how === "drawHit" ? layer.hitCanvas : layer.getCanvas())).getContext(), t = layer.getAbsoluteTransform(top).copy().multiply(inner(n, m));
      c.save(); c.transform(...t.m); c._context.clip(new Path2D(outline(n))); c.transform(...t.copy().invert().m);
      plain(can, top, ...rest);
      c.restore();
      return s;
    };
  }
}
function shape(node: Node): Konva.Shape {
  const n: Node = node.mask ? { ...node, fill: "none", stroke: undefined, gradient: undefined, shadow: undefined, blur: undefined } : node;
  const sh = n.shadow;
  const common: any = {
    id: n.id, x: n.x, y: n.y, rotation: n.rotation ?? 0, opacity: n.opacity ?? 1, globalCompositeOperation: n.blend || "source-over",
    draggable: tool.value === "select" && !spacing.value && !n.locked && !fixed(n), stroke: n.stroke, strokeWidth: n.stroke ? n.strokeWidth ?? 1 : 0, dash: dashOf(n.dash, n.strokeWidth ?? (n.type === "line" ? 2 : 1)), lineCap: n.dash === "dot" ? "round" : n.cap ?? "butt", lineJoin: n.join ?? "miter",
    ...(sh ? { shadowColor: sh.color, shadowOffsetX: sh.x, shadowOffsetY: sh.y, shadowBlur: sh.blur, shadowOpacity: sh.opacity } : {}),
  };
  let s: Konva.Shape;
  if (n.type === "ellipse") s = new Konva.Ellipse({ ...common, radiusX: n.w / 2, radiusY: n.h / 2, offsetX: -n.w / 2, offsetY: -n.h / 2, fill: paint(n) });
  else if (n.type === "path") s = tracePath(n, common);
  else if (n.type === "text") s = new Konva.Text({ ...common, ...(n.auto ? {} : { width: n.w }), text: cased(n), fontSize: n.fontSize ?? 14, fontFamily: n.font ?? "DM Sans", fontStyle: String(n.weight ?? 400), lineHeight: n.lineHeight ?? 1.2, letterSpacing: n.letterSpacing ?? 0, align: n.align ?? "left", fill: paint(n, "#1A1830") });
  else if (n.type === "line") s = new Konva.Line({ ...common, points: n.points ?? [0, 0, n.w, n.h], stroke: n.stroke ?? "#1A1830", strokeWidth: n.strokeWidth ?? 2, lineCap: "round", lineJoin: "round", hitStrokeWidth: 14, tension: (n.points?.length ?? 0) > 4 ? 0.4 : 0 });
  else if (n.type === "image") s = new Konva.Image({ ...common, width: n.w, height: n.h, image: picture(n), cornerRadius: n.radius ?? 0 });
  else s = new Konva.Rect({ ...common, width: n.w, height: n.h, fill: paint(n, n.type === "frame" ? "#ffffff" : undefined), cornerRadius: n.radius ?? 0 });
  if (n.gradient) s.setAttrs(konvaFill(n.gradient, own(n)));
  if (n.blur) { s.cache(); s.filters([Konva.Filters.Blur]); (s as any).blurRadius(n.blur); }
  if (n.clip) clipped(s, n.clip);
  return s;
}
function draw() {
  if (!stage) return;
  layer.destroyChildren();
  const list = doc.value.nodes.filter((n) => !n.hidden);
  // Les planches d'abord : leur contenu reste au-dessus.
  for (const n of [...list.filter((n) => n.type === "frame"), ...list.filter((n) => n.type !== "frame")]) {
    if (n.type === "frame") layer.add(new Konva.Text({ name: "hint", x: n.x, y: n.y - 18 / zoom.value, text: label(n), fontSize: 12 / zoom.value, fontFamily: "DM Sans", fill: chosen.value.includes(n.id) ? "#7B6EF6" : "#8C8E98" }).on("mousedown", (e) => { if (tool.value === "select" && !spacing.value) { e.cancelBubble = true; choose(n, e.evt.shiftKey); } }));
    const s = shape(n);
    s.on("mousedown", (e) => { if (tool.value === "select" && !spacing.value && e.evt.button === 0 && !fixed(n)) choose(n, e.evt.shiftKey); });
    s.on("click", (e) => { if (tool.value === "select" && !e.evt.shiftKey && !fixed(n) && chosen.value.length > 1 && !(n.group && chosen.value.every((id) => withGroup(doc.value.nodes, [n.id]).includes(id)))) { chosen.value = withGroup(doc.value.nodes, [n.id]); attach(); rulers(); } });
    s.on("dblclick", () => { if (n.group && chosen.value.length > 1) { selected.value = n.id; attach(); rulers(); } else if (n.type === "text") edit(); else if (n.type === "image" && /\.svg$/i.test(n.src ?? "")) props.ws.openFile(n.src, true); else if (pointsOf.value === n.id) addPoint(n, s); else if (n.type === "path" || n.type === "line") startPoints(); else if (ROUNDED.includes(n.type) && !n.locked) { rounding = n.id; attach(); } });
    // Glisser déplace toute la sélection ; une planche emporte ce qu'elle contient.
    // Konva fait glisser chaque élément choisi : le premier mène, les autres suivent son décalage.
    s.on("dragstart", () => {
      if (moving) return;
      const list = chosen.value.includes(n.id) ? whole() : [n], f = parentOf(n);
      const near = [...(f && !list.includes(f) ? [f] : []), ...doc.value.nodes.filter((c) => !c.hidden && !c.rotation && !list.includes(c) && (n.type === "frame" ? c.type === "frame" : f ? inFrame(c, f) : c.type !== "frame"))].slice(0, 400);
      moving = { lead: n.id, x: s.x(), y: s.y(), dx: 0, dy: 0, near, carried: list.filter((c) => !c.locked || c === n).map((c) => ({ node: c, shape: layer.findOne(`#${c.id}`), x: c.x, y: c.y })) };
    });
    s.on("dragmove", (e) => {
      if (!moving) return;
      if (moving.lead === n.id) {
        let dx = s.x() - moving.x, dy = s.y() - moving.y;
        if (e.evt?.shiftKey) { if (Math.abs(dx) > Math.abs(dy)) dy = 0; else dx = 0; }
        const b = bounds(moving.carried.map((c) => c.node)), g = snap({ ...b, x: b.x + dx, y: b.y + dy }, moving.near, 5 / zoom.value);
        moving.dx = dx + g.dx; moving.dy = dy + g.dy;
        guide(g.x, g.y);
      }
      for (const c of moving.carried) c.shape?.position({ x: c.x + moving.dx, y: c.y + moving.dy });
      mark();
    });
    s.on("dragend", (e) => {
      if (moving?.lead !== n.id) return;
      const { carried } = moving, dx = Math.round(moving.dx), dy = Math.round(moving.dy), copy = e.evt?.ctrlKey || e.evt?.metaKey || e.evt?.altKey;
      // Après la fin du glisser de tous les éléments : redessiner les remplace.
      setTimeout(() => {
        moving = null;
        guide();
        // Ctrl, Alt ou les deux + glisser : les originaux restent en place, les copies vont là où on lâche.
        if (copy && (dx || dy)) put(carried.map((c) => c.node), dx, dy);
        else if (dx || dy) for (const c of carried) { c.node.x = c.x + dx; c.node.y = c.y + dy; }
        commit(); draw();
      });
    });
    s.on("transformend", () => {
      const sx = s.scaleX(), sy = s.scaleY();
      n.x = Math.round(s.x()); n.y = Math.round(s.y()); n.rotation = Math.round(s.rotation());
      if (n.type === "line") n.points = (n.points ?? [0, 0, n.w, n.h]).map((p, i) => p * (i % 2 ? sy : sx));
      n.w = Math.max(1, Math.round(n.w * sx)); n.h = Math.max(1, Math.round(n.h * sy));
      // Plusieurs éléments finissent ensemble : un seul enregistrement, une fois tous lus.
      clearTimeout(resizing); resizing = setTimeout(commit);
    });
    layer.add(s);
  }
  tr = new Konva.Transformer({ rotateEnabled: true, borderStroke: "#7B6EF6", anchorStroke: "#7B6EF6", anchorFill: "#fff", anchorSize: 8, anchorCornerRadius: 4 });
  badge = new Konva.Label({ name: "hint", listening: false });
  badge.add(new Konva.Tag({ fill: "#7B6EF6", cornerRadius: 3 }), new Konva.Text({ padding: 4, fontSize: 11, fontFamily: "DM Sans", fill: "#fff" }));
  layer.add(tr, badge);
  attach(); rulers();
}
type Move = { lead: string; x: number; y: number; dx: number; dy: number; near: Node[]; carried: { node: Node; shape: any; x: number; y: number }[] };
let resizing: any, moving: Move | null = null;
/** Choisit un élément et son groupe ; avec Maj, l'ajoute ou le retire. */
function choose(n: Node, more = false) {
  const mine = withGroup(doc.value.nodes, [n.id]);
  if (more) chosen.value = chosen.value.includes(n.id) ? chosen.value.filter((id) => !mine.includes(id)) : [...chosen.value.filter((id) => !mine.includes(id)), ...mine];
  else if (!chosen.value.includes(n.id)) chosen.value = mine;
  attach(); rulers();
}
/** Les lignes violettes qui montrent sur quoi l'élément vient de se caler. */
function guide(x?: number, y?: number) {
  layer.find(".guide").forEach((g) => g.destroy());
  const z = zoom.value, at = { x: -stage.x() / z, y: -stage.y() / z, w: stage.width() / z, h: stage.height() / z }, look = { name: "hint guide", stroke: "#A79EFA", strokeWidth: 1 / z, listening: false };
  if (x !== undefined) layer.add(new Konva.Line({ ...look, points: [x, at.y, x, at.y + at.h] }));
  if (y !== undefined) layer.add(new Konva.Line({ ...look, points: [at.x, y, at.x + at.w, y] }));
}
/** Étiquette de dimensions sous la sélection. */
function mark() {
  const s = selected.value ? layer.findOne(`#${selected.value}`) : null, n = sel.value;
  if (!badge) return;
  badge.visible(!!s && !!n);
  if (!s || !n) return;
  const all = many.value.map((c) => layer.findOne(`#${c.id}`)?.getClientRect({ relativeTo: layer, skipShadow: true })).filter((c): c is any => !!c).map((c) => ({ x: c.x, y: c.y, w: c.width, h: c.height }));
  const b = bounds(all), r = { x: b.x, y: b.y, width: b.w, height: b.h }, one = chosen.value.length === 1;
  (badge.getChildren()[1] as Konva.Text).text(one ? `${Math.round(n.w)} × ${Math.round(n.h)}${n.locked ? " · verrouillé" : ""}` : `${chosen.value.length} éléments · ${Math.round(b.w)} × ${Math.round(b.h)}${n.locked ? " · verrouillés" : ""}`);
  badge.scale({ x: 1 / zoom.value, y: 1 / zoom.value });
  badge.position({ x: r.x + r.width / 2 - badge.width() / 2 / zoom.value, y: r.y + r.height + 8 / zoom.value });
}
function attach() {
  if (pointsOf.value && (chosen.value.length !== 1 || selected.value !== pointsOf.value)) { pointsOf.value = ""; grip = null; }
  if (cropping.value && selected.value !== cropping.value) cropping.value = "";
  tr?.nodes(many.value.filter((n) => !n.locked && n.id !== pointsOf.value && n.id !== cropping.value).map((n) => layer.findOne(`#${n.id}`)).filter((s): s is Konva.Shape => !!s));
  if (tool.value === "select" && !spacing.value) for (const f of frames.value) layer.findOne(`#${f.id}`)?.draggable(!f.locked && !fixed(f));
  corners(); slope(); dots(); frameCrop();
  mark();
  layer.batchDraw();
}
/** Le dégradé de l'élément choisi se règle aussi sur le plan : un point par bout, à tirer. */
function slope() {
  layer.find(".slope").forEach((c) => c.destroy());
  const n = sel.value, s = n && (layer.findOne(`#${n.id}`) as any);
  if (!n?.gradient || !s || !more.value || proto.value || chosen.value.length > 1 || n.locked) return;
  const z = zoom.value, o = own(n), g = n.gradient, spot = (q: [number, number]) => s.getTransform().point({ x: o.x + q[0] * o.w , y: o.y + q[1] * o.h });
  const line = new Konva.Line({ name: "hint slope", stroke: "#fff", strokeWidth: 2 / z, shadowColor: "#000", shadowBlur: 3, shadowOpacity: 0.6, listening: false, points: [] });
  const fit = () => { const a = spot(g.from), b = spot(g.to); line.points([a.x, a.y, b.x, b.y]); };
  fit();
  layer.add(line);
  for (const [end, i] of [["from", 0], ["to", -1]] as const) {
    const c = new Konva.Circle({ name: "hint slope", radius: 7 / z, fill: [...g.stops].sort((a, b) => a.at - b.at).at(i)?.color, stroke: "#fff", strokeWidth: 2.5 / z, shadowColor: "#000", shadowBlur: 3, shadowOpacity: 0.6, draggable: true, ...spot(g[end]) });
    c.on("dragmove", () => { const p = s.getTransform().copy().invert().point(c.position()); g[end] = [Math.round(((p.x - o.x) / o.w) * 100) / 100, Math.round(((p.y - o.y) / o.h) * 100) / 100]; s.setAttrs(konvaFill(g, o)); fit(); });
    c.on("dragend", () => commit());
    layer.add(c);
  }
}
// ---- points d'un tracé : carrés sur la courbe, ronds pour les poignées
const pointsOf = ref(""), cropping = ref("");
let grip: { s: number; i: number } | null = null;
const TRACED = ["rect", "ellipse", "path", "line"], MIXED = ["rect", "ellipse", "path"];
const trace = (n: Node) => (n.type === "line" && (n.points?.length ?? 0) > 4 ? smooth(n.points!) : outline(n));
function startPoints() { const n = sel.value; if (!n || chosen.value.length > 1 || n.locked || !TRACED.includes(n.type)) return; tool.value = "select"; rounding = ""; grip = null; pointsOf.value = n.id; draw(); }
function endPoints() { pointsOf.value = ""; grip = null; draw(); }
function dots() {
  layer.find(".dot").forEach((c) => c.destroy());
  const n = sel.value, s = n && pointsOf.value === n.id && (layer.findOne(`#${n.id}`) as any);
  if (!n || !s) return;
  s.draggable(false);
  const z = zoom.value, subs = parsePath(trace(n)), t = inner(n, s), back = t.copy().invert(), look = { name: "hint dot", stroke: "#7B6EF6", strokeWidth: 1.5 / z };
  const path = new Konva.Shape({ ...look, listening: false, sceneFunc: (c, me) => { const p = new Path2D(); p.addPath(new Path2D(writePath(subs)), new DOMMatrix(t.m)); (me as any)._strokeFunc = (x: any) => x._context.stroke(p); c.fillStrokeShape(me); } });
  layer.add(path);
  const live = () => { if (n.type === "path") s.live = writePath(subs); layer.batchDraw(); };
  const keep = () => { setPath(n, writePath(subs)); commit(); };
  const marks: (() => void)[] = [], settle = () => marks.forEach((f) => f());
  subs.forEach((sub, si) => sub.pts.forEach((p, i) => {
    const mine = grip?.s === si && grip.i === i;
    if (mine) for (const side of ["in", "out"] as const) {
      const h = p[side];
      if (!h) continue;
      const line = new Konva.Line({ ...look, listening: false, points: [] }), c = new Konva.Circle({ ...look, radius: 4.5 / z, fill: "#fff", hitStrokeWidth: 10 / z, draggable: true });
      const fit = () => { const a = t.point(p), b = t.point({ x: p.x + p[side]![0], y: p.y + p[side]![1] }); line.points([a.x, a.y, b.x, b.y]); c.position(b); };
      c.on("dragmove", (e) => {
        const q = back.point(c.position()), other = side === "in" ? "out" : "in", o = p[other], v: [number, number] = [q.x - p.x, q.y - p.y];
        // Les deux poignées restent alignées ; Alt les sépare pour faire un angle.
        if (o && !e.evt.altKey && Math.abs(Math.atan2(o[0] * h[1] - o[1] * h[0], -(o[0] * h[0] + o[1] * h[1]))) < 0.05) { const k = Math.hypot(...o) / (Math.hypot(...v) || 1); p[other] = [-v[0] * k, -v[1] * k]; }
        h[0] = v[0]; h[1] = v[1]; settle(); live();
      });
      c.on("dragend", keep);
      marks.push(fit); layer.add(line, c);
    }
    const a = 7 / z, square = new Konva.Rect({ ...look, width: a, height: a, offsetX: a / 2, offsetY: a / 2, fill: mine ? "#7B6EF6" : "#fff", hitStrokeWidth: 10 / z, draggable: true });
    marks.push(() => square.position(t.point(p)));
    square.on("mousedown", (e) => { e.cancelBubble = true; if (e.evt.altKey) { round(sub.pts, sub.closed, i); grip = { s: si, i }; keep(); } });
    square.on("click", () => { if (grip?.s !== si || grip.i !== i) { grip = { s: si, i }; dots(); layer.batchDraw(); } });
    square.on("dragstart", () => { grip = { s: si, i }; });
    square.on("dragmove", () => { const q = back.point(square.position()); p.x = q.x; p.y = q.y; settle(); live(); });
    square.on("dragend", keep);
    layer.add(square);
  }));
  settle();
}
/** Alt + clic sur un point : l'angle devient courbe, la courbe redevient angle. */
function round(pts: Pt[], closed: boolean, i: number) {
  const p = pts[i]!;
  if (p.in || p.out) { delete p.in; delete p.out; return; }
  const a = pts[i - 1] ?? (closed ? pts.at(-1)! : p), b = pts[i + 1] ?? (closed ? pts[0]! : p), dx = (b.x - a.x) / 6, dy = (b.y - a.y) / 6;
  if (dx || dy) { p.in = [-dx, -dy]; p.out = [dx, dy]; }
}
function addPoint(n: Node, s: any) { const p = inner(n, s).copy().invert().point(stage.getRelativePointerPosition()!); setPath(n, insertAt(trace(n), p.x, p.y)); commit(); }
function dropPoint() {
  const n = sel.value!;
  if (!grip) return;
  const subs = parsePath(trace(n)), sub = subs[grip.s];
  sub?.pts.splice(grip.i, 1);
  grip = null;
  const left = subs.filter((x) => x.pts.length > 1);
  if (!left.length) return erase();
  setPath(n, writePath(left)); commit();
}

// ---- recadrer une image : l'image entière en transparence, le cadre à tirer par-dessus
let cropBox: Konva.Rect | null = null;
/** La partie gardée, telle qu'on la voit (une image retournée se lit à l'envers). */
const seen = (n: Node, c = n.crop ?? { x: 0, y: 0, w: 1, h: 1 }) => ({ ...c, x: n.flipX ? 1 - c.x - c.w : c.x, y: n.flipY ? 1 - c.y - c.h : c.y });
function frameCrop() {
  layer.find(".cropping").forEach((c) => c.destroy());
  cropBox = null;
  const n = sel.value, s = n && layer.findOne(`#${n.id}`);
  if (!n || !s || cropping.value !== n.id) return;
  const c = seen(n), fw = n.w / c.w, fh = n.h / c.h, whole = picture({ ...n, crop: undefined, w: fw, h: fh }, "crop"), z = zoom.value;
  s.hide();
  const g = new Konva.Group({ name: "hint cropping", x: n.x, y: n.y, rotation: n.rotation ?? 0 }), full = { x: -c.x * fw, y: -c.y * fh, width: fw, height: fh, image: whole, listening: false };
  const box = new Konva.Rect({ width: n.w, height: n.h, stroke: "#7B6EF6", strokeWidth: 1 / z, fill: "rgba(0,0,0,0.001)", draggable: true });
  const bright = new Konva.Group({ listening: false, clipFunc: (k) => k.rect(box.x(), box.y(), box.width() * box.scaleX(), box.height() * box.scaleY()) });
  bright.add(new Konva.Image(full));
  const grips = new Konva.Transformer({ nodes: [box], rotateEnabled: false, keepRatio: false, flipEnabled: false, borderStroke: "#7B6EF6", anchorStroke: "#7B6EF6", anchorFill: "#fff", anchorSize: 9 });
  g.add(new Konva.Image({ ...full, opacity: 0.3 }), bright, box, grips);
  layer.add(g);
  cropBox = box;
}
function startCrop() { more.value = false; cropping.value = selected.value; attach(); }
function endCrop(keep = true) {
  const n = sel.value, b = cropBox;
  if (keep && n && b) {
    const c = seen(n), fw = n.w / c.w, fh = n.h / c.h, hold = (v: number, top: number) => Math.min(top, Math.max(0, v));
    const x0 = hold(c.x + b.x() / fw, 0.99), y0 = hold(c.y + b.y() / fh, 0.99), x1 = hold(c.x + (b.x() + b.width() * b.scaleX()) / fw, 1), y1 = hold(c.y + (b.y() + b.height() * b.scaleY()) / fh, 1);
    const next = { x: x0, y: y0, w: Math.max(0.01, x1 - x0), h: Math.max(0.01, y1 - y0) }, at = b.getParent()!.getTransform().point({ x: (x0 - c.x) * fw, y: (y0 - c.y) * fh }), r = (v: number) => Math.round(v * 1e4) / 1e4, kept = seen({ ...n, crop: undefined }, next);
    n.x = Math.round(at.x); n.y = Math.round(at.y); n.w = Math.max(1, Math.round(next.w * fw)); n.h = Math.max(1, Math.round(next.h * fh));
    if (next.w > 0.999 && next.h > 0.999) delete n.crop; else n.crop = { x: r(kept.x), y: r(kept.y), w: r(kept.w), h: r(kept.h) };
  }
  cropping.value = "";
  commit(); draw();
}
/** Double-clic sur une forme : une poignée dans chaque coin, à tirer pour arrondir (comme dans Adobe XD). */
const ROUNDED = ["rect", "image", "frame"];
let rounding = "";
function corners() {
  layer.find(".corner").forEach((c) => c.destroy());
  const n = sel.value;
  if (!n || rounding !== n.id) return void (rounding = "");
  const s = layer.findOne(`#${n.id}`) as any;
  if (!s) return;
  const z = zoom.value, max = Math.min(n.w, n.h) / 2;
  const inset = () => Math.min(max, Math.max(n.radius ?? 0, Math.min(16 / z, max * 0.6)));
  const spot = (sx: number, sy: number) => s.getTransform().point({ x: sx ? n.w - inset() : inset(), y: sy ? n.h - inset() : inset() });
  const handles = [[0, 0], [1, 0], [0, 1], [1, 1]].map(([sx, sy]) => {
    const c = new Konva.Circle({ name: "hint corner", radius: 5 / z, fill: "#fff", stroke: "#7B6EF6", strokeWidth: 2 / z, hitStrokeWidth: 8 / z, draggable: true, ...spot(sx!, sy!) });
    c.on("dragmove", () => {
      const p = s.getTransform().copy().invert().point(c.position());
      n.radius = Math.round(Math.min(max, Math.max(0, ((sx ? n.w - p.x : p.x) + (sy ? n.h - p.y : p.y)) / 2)));
      s.cornerRadius(n.radius);
      handles.forEach((h, i) => h.position(spot(i % 2, i > 1 ? 1 : 0)));
      mark();
      (badge.getChildren()[1] as Konva.Text).text(`Arrondi ${n.radius}`);
    });
    c.on("dragend", () => commit());
    return c;
  });
  layer.add(...handles);
}
function rulers() {
  const n = sel.value, z = zoom.value, steps = [10, 20, 50, 100, 200, 500, 1000, 2000], step = steps.find((s) => s * z >= 45) ?? 5000;
  for (const [el, axis] of [[top.value, "x"], [left.value, "y"]] as const) {
    if (!el) continue;
    const w = el.clientWidth, h = el.clientHeight, g = el.getContext("2d")!, across = axis === "x", len = across ? w : h, off = across ? stage.x() : stage.y();
    el.width = w; el.height = h;
    g.fillStyle = "#151423"; g.fillRect(0, 0, w, h);
    if (n) { const a = off + n[axis] * z, size = (across ? n.w : n.h) * z; g.fillStyle = "rgba(123,110,246,.35)"; across ? g.fillRect(a, 0, size, h) : g.fillRect(0, a, w, size); }
    g.fillStyle = "#9A97B5"; g.strokeStyle = "#4A4766"; g.font = "9px DM Mono, monospace";
    for (let v = Math.floor(-off / z / step) * step; v * z + off < len; v += step) {
      const p = Math.round(v * z + off) + 0.5;
      g.beginPath(); across ? (g.moveTo(p, h - 4), g.lineTo(p, h)) : (g.moveTo(w - 4, p), g.lineTo(w, p)); g.stroke();
      if (across) g.fillText(String(v), p + 2, 10);
      else { g.save(); g.translate(10, p - 2); g.rotate(-Math.PI / 2); g.fillText(String(v), 0, 0); g.restore(); }
    }
  }
}
const pick = (id: string) => { selected.value = id; tool.value = "select"; draw(); };

// ---- vue : déplacement et zoom
const panning = () => tool.value === "hand" || spacing.value;
function setZoom(z: number, center = { x: stage.width() / 2, y: stage.height() / 2 }) {
  const next = Math.min(8, Math.max(0.02, z)), world = { x: (center.x - stage.x()) / zoom.value, y: (center.y - stage.y()) / zoom.value };
  zoom.value = next;
  stage.scale({ x: next, y: next });
  stage.position({ x: center.x - world.x * next, y: center.y - world.y * next });
  // Reconstruire des milliers d'éléments à chaque cran bloquerait la molette.
  rulers();
  clearTimeout(settling); settling = setTimeout(draw, 160);
}
let settling: any;
/** Montre une planche entière, au plus en taille réelle (100 %), la première par défaut. */
function show(board = [...frames.value].sort((a, b) => a.y - b.y || a.x - b.x)[0]) {
  if (!board) return fit();
  // À droite de la barre d'outils, et sous le titre de la planche.
  const z = Math.max(0.05, Math.min(1, (stage.width() - 100) / board.w, (stage.height() - 90) / board.h));
  zoom.value = z;
  stage.scale({ x: z, y: z });
  stage.position({ x: Math.max(60, (stage.width() - board.w * z) / 2) - board.x * z, y: 40 - board.y * z });
  draw();
}
function fit() {
  const f = doc.value.nodes;
  const x = Math.min(0, ...f.map((n) => n.x)), y = Math.min(0, ...f.map((n) => n.y)), w = Math.max(100, ...f.map((n) => n.x + n.w)) - x, h = Math.max(100, ...f.map((n) => n.y + n.h)) - y;
  zoom.value = Math.min(1, (stage.width() - 60) / w, (stage.height() - 110) / h);
  stage.scale({ x: zoom.value, y: zoom.value });
  stage.position({ x: (stage.width() - w * zoom.value) / 2 - x * zoom.value, y: (stage.height() - h * zoom.value) / 2 - y * zoom.value + 20 });
  draw();
}
/** Ouvre ou ferme les réglages. La vue glisse s'il le faut, pour que le panneau ne cache pas ce que l'on règle. */
function settings() {
  more.value = !more.value;
  if (!more.value || !many.value.length) return;
  const z = zoom.value, left = Math.min(...many.value.map((n) => n.x)) * z + stage.x(), right = Math.max(...many.value.map((n) => n.x + n.w)) * z + stage.x();
  const by = Math.min(right + 20 - (stage.width() - 260), left - 70);
  if (by > 0) { stage.x(stage.x() - by); draw(); }
}
function wheel(e: any) {
  e.evt.preventDefault();
  const { deltaX, deltaY, deltaMode, shiftKey, ctrlKey, metaKey } = e.evt, step = deltaMode === 1 ? 33 : 1;
  // La molette zoome sur le pointeur. Maj + molette (ou un balayage horizontal) déplace la vue.
  if (!ctrlKey && !metaKey && (shiftKey || Math.abs(deltaX) > Math.abs(deltaY))) { stage.position({ x: stage.x() - (deltaX || deltaY) * step, y: stage.y() - (shiftKey && deltaX ? deltaY * step : 0) }); rulers(); }
  else setZoom(zoom.value * Math.exp(-Math.max(-300, Math.min(300, deltaY * step)) * (ctrlKey ? 0.006 : 0.002)), stage.getPointerPosition()!);
}

const point = () => { const p = stage.getRelativePointerPosition()!; return { x: Math.round(p.x), y: Math.round(p.y) }; };
let band: { x: number; y: number; rect: Konva.Rect; keep: string[]; board?: Node } | null = null, drawing: { node: Node; shape: any; x: number; y: number } | null = null, pan: { x: number; y: number } | null = null;
function down(e: any) {
  editing.value = false;
  if (panning() || e.evt.button === 1) { e.evt.preventDefault(); pan = { x: e.evt.clientX - stage.x(), y: e.evt.clientY - stage.y() }; return; }
  if (cropping.value && e.target.getParent?.()?.name?.() !== "hint cropping" && !(e.target.getParent?.() instanceof Konva.Transformer)) endCrop();
  if (tool.value === "pen") return penDown(e);
  if (tool.value === "dropper") return probe();
  if (tool.value === "eraser") { const q = stage.getRelativePointerPosition()!; rubbing = { points: [q.x, q.y], line: new Konva.Line({ name: "hint", points: [q.x, q.y, q.x + 0.01, q.y], stroke: "rgba(123,110,246,.45)", strokeWidth: width.value, lineCap: "round", lineJoin: "round", listening: false }) }; layer.add(rubbing.line); return; }
  if (tool.value === "select") {
    const board = e.evt.button === 0 ? doc.value.nodes.find((n) => n.id === e.target.id?.() && fixed(n)) : undefined;
    if ((e.target !== stage && !board) || e.evt.button !== 0) return;
    const keep = e.evt.shiftKey ? chosen.value : [];
    if (!keep.length && chosen.value.length) { chosen.value = []; attach(); rulers(); }
    const rect = new Konva.Rect({ name: "hint", ...point(), stroke: "#7B6EF6", strokeWidth: 1 / zoom.value, fill: "rgba(123,110,246,.15)", listening: false });
    layer.add(rect);
    band = { ...point(), rect, keep, board };
    return;
  }
  const p = point();
  if (tool.value === "text") { add({ type: "text", ...p, w: 160, h: 20, text: "Texte", fontSize: 14, fill: "#1A1830" }); return void nextTick(edit); }
  const type = ({ brush: "line", star: "path" }[tool.value] ?? tool.value) as Node["type"];
  const node: Node = { id: uid(), type, ...p, w: 1, h: 1, ...(tool.value === "brush" ? { points: [0, 0], stroke: ink.value, strokeWidth: width.value } : type === "line" ? { points: [0, 0], stroke: "#1A1830", strokeWidth: 2 } : type === "path" ? { d: starPath(star.value.sides, star.value.hollow), view: [0, 0, 100, 100], star: { ...star.value }, fill: "#B1B2B5" } : type === "frame" ? { name: boardName(), fill: "#ffffff" } : { fill: "#B1B2B5" }) };
  const s = shape(node);
  layer.add(s);
  drawing = { node, shape: s, ...p };
}
function moveTo(e: any) {
  if (pan) { stage.position({ x: e.evt.clientX - pan.x, y: e.evt.clientY - pan.y }); return rulers(); }
  if (band) { const p = point(); band.rect.setAttrs({ x: Math.min(p.x, band.x), y: Math.min(p.y, band.y), width: Math.abs(p.x - band.x), height: Math.abs(p.y - band.y) }); layer.batchDraw(); return; }
  if (pen) return penMove(e);
  if (rubbing) { const q = stage.getRelativePointerPosition()!; rubbing.points.push(q.x, q.y); rubbing.line.points(rubbing.points); layer.batchDraw(); return; }
  if (!drawing) return;
  const p = point(), { node, shape: s } = drawing;
  // Maj : un carré, un rond, ou un trait droit tous les 45 degrés.
  if (e.evt.shiftKey && tool.value !== "brush") Object.assign(p, straight(drawing, p, node.type !== "line"));
  const dx = p.x - drawing.x, dy = p.y - drawing.y;
  if (tool.value === "brush") node.points!.push(dx, dy);
  else if (node.type === "line") node.points = [0, 0, dx, dy];
  else { node.x = Math.min(p.x, drawing.x); node.y = Math.min(p.y, drawing.y); }
  node.w = Math.max(1, Math.abs(dx)); node.h = Math.max(1, Math.abs(dy));
  if (node.type === "line") s.points(node.points);
  else if (node.type === "ellipse") s.setAttrs({ x: node.x, y: node.y, radiusX: node.w / 2, radiusY: node.h / 2, offsetX: -node.w / 2, offsetY: -node.h / 2 });
  else s.setAttrs({ x: node.x, y: node.y, width: node.w, height: node.h });
  layer.batchDraw();
}
const ink = ref("#1A1830"), width = ref(4), star = ref({ sides: 5, hollow: 50 });
let pen: { pts: Pt[]; at?: { x: number; y: number }; pull: boolean } | null = null, rubbing: { points: number[]; line: Konva.Line } | null = null;
function straight(a: { x: number; y: number }, p: { x: number; y: number }, square = false) {
  const dx = p.x - a.x, dy = p.y - a.y;
  if (square) { const m = Math.max(Math.abs(dx), Math.abs(dy)); return { x: a.x + (dx < 0 ? -m : m), y: a.y + (dy < 0 ? -m : m) }; }
  const k = Math.round(Math.atan2(dy, dx) / (Math.PI / 4)) * (Math.PI / 4), l = Math.hypot(dx, dy);
  return { x: Math.round(a.x + Math.cos(k) * l), y: Math.round(a.y + Math.sin(k) * l) };
}
// La plume : un clic pose un angle, un clic glissé une courbe ; cliquer le premier point ferme la forme.
function penDown(e: any) {
  let p = point();
  const near = (q?: Pt) => !!q && Math.hypot(q.x - p.x, q.y - p.y) * zoom.value < 8;
  if (pen && pen.pts.length > 1 && near(pen.pts[0])) return penEnd(true);
  if (pen && near(pen.pts.at(-1))) return penEnd(false);
  pen ??= { pts: [], pull: false };
  if (e.evt.shiftKey && pen.pts.length) p = straight(pen.pts.at(-1)!, p);
  pen.pts.push({ ...p }); pen.pull = true; pen.at = undefined;
  penDraw();
}
function penMove(e: any) {
  const p = point(), last = pen!.pts.at(-1)!;
  if (pen!.pull) { const q = e.evt.shiftKey ? straight(last, p) : p, dx = q.x - last.x, dy = q.y - last.y; if (Math.hypot(dx, dy) * zoom.value > 3) { last.out = [dx, dy]; last.in = [-dx, -dy]; } else { delete last.in; delete last.out; } }
  else pen!.at = e.evt.shiftKey ? straight(last, p) : p;
  penDraw();
}
function penDraw() {
  layer.find(".penning").forEach((c) => c.destroy());
  if (!pen) return void layer.batchDraw();
  const z = zoom.value, look = { name: "hint penning", stroke: "#7B6EF6", strokeWidth: 1.5 / z, listening: false }, last = pen.pts.at(-1)!;
  layer.add(new Konva.Path({ ...look, data: writePath([{ closed: false, pts: [...pen.pts, ...(pen.at ? [pen.at] : [])] }]) }));
  if (last.out) { const h = last.out; layer.add(new Konva.Line({ ...look, strokeWidth: 1 / z, points: [last.x - h[0], last.y - h[1], last.x + h[0], last.y + h[1]] })); for (const k of [-1, 1]) layer.add(new Konva.Circle({ ...look, x: last.x + k * h[0], y: last.y + k * h[1], radius: 4 / z, fill: "#fff" })); }
  pen.pts.forEach((p, i) => layer.add(new Konva.Rect({ ...look, x: p.x, y: p.y, width: 7 / z, height: 7 / z, offsetX: 3.5 / z, offsetY: 3.5 / z, fill: i ? "#fff" : "#7B6EF6" })));
  layer.batchDraw();
}
function penEnd(closed: boolean) {
  const pts = pen?.pts ?? [];
  pen = null; penDraw();
  if (pts.length > 1) add({ ...fromPath(writePath([{ closed, pts }])), ...(closed ? { fill: ink.value } : { fill: "none", stroke: ink.value, strokeWidth: width.value, cap: "round", join: "round" }) });
}
/** La pipette prend la couleur vue sous le pointeur ; elle va sur la sélection, sinon elle sert à dessiner. */
function probe() {
  const hints = layer.find(".hint").filter((h) => h.visible()), held = tr.nodes(), p = stage.getPointerPosition()!, c = layer.getCanvas(), k = c.getPixelRatio();
  hints.forEach((h) => h.hide()); tr.nodes([]); layer.draw();
  const [r, g, b, a] = c.getContext()._context.getImageData(Math.round(p.x * k), Math.round(p.y * k), 1, 1).data as unknown as [number, number, number, number];
  hints.forEach((h) => h.show()); tr.nodes(held); layer.batchDraw();
  if (!a) return;
  const color = `#${[r, g, b].map((v) => v.toString(16).padStart(2, "0")).join("")}`, list = many.value.filter((n) => n.type !== "image" && !n.locked);
  ink.value = color;
  if (!list.length) return;
  for (const n of list) { if (n.type === "line" || (n.type === "path" && n.fill === "none")) n.stroke = color; else { n.fill = color; delete n.gradient; } }
  tool.value = "select"; commit(); draw();
}
/** La gomme découpe une forme, ou efface un morceau d'image sans toucher au fichier. */
function rubEnd() {
  const { points, line } = rubbing!;
  rubbing = null; line.destroy();
  const under = (n: Node) => { const s = layer.findOne(`#${n.id}`) as any; if (!s || n.locked || n.type === "frame" || n.mask) return false; const t = s.getTransform().copy().invert(), o = own(n); return points.some((_, i) => { if (i % 2) return false; const q = t.point({ x: points[i]!, y: points[i + 1]! }), m = width.value / 2; return q.x > o.x - m && q.x < o.x + o.w + m && q.y > o.y - m && q.y < o.y + o.h + m; }); };
  const n = many.value.find(under) ?? [...doc.value.nodes].reverse().find((x) => !x.hidden && under(x));
  if (!n) return void layer.batchDraw();
  if (n.type === "image") {
    const t = (layer.findOne(`#${n.id}`) as any).getTransform().copy().invert(), c = n.crop ?? { x: 0, y: 0, w: 1, h: 1 }, r = (v: number) => Math.round(v * 1e4) / 1e4, out: number[] = [];
    for (let i = 0; i < points.length; i += 2) { const q = t.point({ x: points[i]!, y: points[i + 1]! }), fx = q.x / n.w, fy = q.y / n.h; out.push(r(c.x + (n.flipX ? 1 - fx : fx) * c.w), r(c.y + (n.flipY ? 1 - fy : fy) * c.h)); }
    (n.rubs ??= []).push({ size: r((width.value / n.w) * c.w), points: out });
  } else if (MIXED.includes(n.type)) {
    const d = rub(n, points, width.value);
    if (!d) doc.value.nodes = doc.value.nodes.filter((x) => x !== n);
    else Object.assign(n, { rotation: 0, star: undefined, radius: undefined }, fromPath(d));
  } else { layer.batchDraw(); return props.ws.toast("La gomme agit sur une forme ou une image"); }
  commit();
}
function up() {
  pan = null;
  if (pen) { pen.pull = false; return; }
  if (rubbing) return rubEnd();
  if (band) {
    const { rect, keep, board } = band, b = { x: rect.x(), y: rect.y(), w: rect.width(), h: rect.height() };
    band = null; rect.destroy();
    if (b.w * zoom.value < 4 && b.h * zoom.value < 4) { if (board) choose(board, keep.length > 0); else attach(); return; }
    const hit = doc.value.nodes.filter((n) => !n.hidden && !n.locked && (n.type === "frame" ? n.x >= b.x && n.y >= b.y && n.x + n.w <= b.x + b.w && n.y + n.h <= b.y + b.h : n.x < b.x + b.w && n.x + n.w > b.x && n.y < b.y + b.h && n.y + n.h > b.y));
    const out = hit.filter((n) => !hit.some((f) => f.type === "frame" && inFrame(n, f)));
    chosen.value = [...new Set([...keep, ...withGroup(doc.value.nodes, out.map((n) => n.id))])];
    attach(); rulers();
    return;
  }
  if (!drawing) return;
  const { node } = drawing;
  drawing = null;
  if (tool.value === "brush") {
    if (node.points!.length < 6) return draw();
    const made = fromPath(smooth(node.points!, 2 / Math.min(1, zoom.value)));
    // Le pinceau reste en main, pour enchaîner les traits.
    doc.value.nodes.push({ id: node.id, ...made, x: node.x + made.x, y: node.y + made.y, fill: "none", stroke: ink.value, strokeWidth: width.value, cap: "round", join: "round" });
    return commit();
  }
  if (node.w < 4 && node.h < 4) { if (node.type === "line") return draw(); node.w = node.type === "frame" ? 390 : 120; node.h = node.type === "frame" ? 844 : 80; }
  doc.value.nodes.push(node);
  selected.value = node.id; tool.value = "select";
  commit();
}

// ---- actions
const remove = (id = selected.value) => { doc.value.nodes = doc.value.nodes.filter((n) => n.id !== id); if (id === selected.value) selected.value = ""; commit(); draw(); };
/** Supprime la sélection ; une planche part avec ce qu'elle contient, comme à la copie. */
function erase() { const gone = new Set(whole().map((n) => n.id)); if (!gone.size) return; doc.value.nodes = doc.value.nodes.filter((n) => !gone.has(n.id)); for (const n of doc.value.nodes) if (n.clip && gone.has(n.clip)) delete n.clip; chosen.value = []; commit(); }
const duplicate = () => { const list = whole(); if (list.length) put(list, list.some((n) => n.type === "frame") ? Math.round(bounds(many.value).w + 80) : 20, list.some((n) => n.type === "frame") ? 0 : 20); };
const stack = (to: "up" | "down" | "top" | "bottom") => { if (chosen.value.length) { doc.value.nodes = restack(doc.value.nodes, chosen.value, to); commit(); } };
function group() { const list = many.value.filter((n) => n.type !== "frame"); if (list.length < 2) return; const id = uid(); for (const n of list) n.group = id; doc.value.nodes = restack(doc.value.nodes, list.map((n) => n.id), "top"); commit(); }
// Combiner, masquer, retourner : ce que font les logiciels de dessin vectoriel.
const mixable = computed(() => doc.value.nodes.filter((n) => chosen.value.includes(n.id) && MIXED.includes(n.type) && !n.locked && !n.mask));
function mix(op: Mix) {
  const list = mixable.value, base = list[0]!, d = combine(list, op);
  if (!d) return props.ws.toast("Il ne resterait rien : ces formes ne se touchent pas");
  const { rotation: _r, radius: _a, star: _s, group: _g, ...look } = base, made = { ...look, ...fromPath(d), id: uid() } as Node;
  doc.value.nodes = doc.value.nodes.flatMap((n) => (n === base ? [made] : list.includes(n) ? [] : [n]));
  chosen.value = [made.id]; commit(); draw();
}
const masked = computed(() => many.value.find((n) => n.clip || n.mask));
function maskIt() {
  const list = doc.value.nodes.filter((n) => chosen.value.includes(n.id) && n.type !== "frame"), top = list.at(-1);
  if (list.length < 2 || !top || !MIXED.includes(top.type)) return props.ws.toast("Pose une forme au-dessus, puis choisis-la avec ce qu'elle doit découper");
  const group = uid();
  for (const n of list) { n.group = group; if (n !== top) n.clip = top.id; }
  top.mask = true; commit(); draw();
}
function unmask() { const id = masked.value?.clip ?? masked.value?.id; for (const n of doc.value.nodes) { if (n.clip === id) delete n.clip; if (n.id === id) delete n.mask; } commit(); draw(); }
function mirror(axis: "x" | "y") { flip(whole().filter((n) => !n.locked && n.type !== "frame"), axis); commit(); draw(); }
function reshape(key: "sides" | "hollow", v: number) { star.value = { ...star.value, ...sel.value?.star, [key]: v }; const n = sel.value; if (n?.star) { n.star = { ...star.value }; n.d = starPath(n.star.sides, n.star.hollow); n.view = [0, 0, 100, 100]; commit(); } }
/** Retouche d'image : on voit l'effet en glissant, il s'enregistre quand on lâche. */
const TUNES = [["light", "Lumière", -100, 100], ["contrast", "Contraste", -100, 100], ["color", "Couleur", -100, 100], ["hue", "Teinte", -180, 180], ["grey", "Gris", 0, 100], ["sepia", "Sépia", 0, 100], ["invert", "Négatif", 0, 100]] as const;
function tune(key: keyof Adjust, v: number) { for (const n of many.value) if (n.type === "image") { n.adjust = { ...n.adjust, [key]: v || undefined }; (layer.findOne(`#${n.id}`) as any)?.image(picture(n)); } layer.batchDraw(); }
/** Un SVG posé comme image devient des formes, chacune modifiable. */
async function openShapes() {
  const n = sel.value!;
  const list = shapesOf(await fetch(props.ws.raw(n.src!)).then((r) => r.text()).catch(() => ""), n) as Node[];
  if (!list.length) return props.ws.toast("Ce SVG n'a pas de forme à modifier");
  if (n.rotation) { const a = (n.rotation * Math.PI) / 180; for (const c of list) { const x = c.x - n.x, y = c.y - n.y; c.x = n.x + x * Math.cos(a) - y * Math.sin(a); c.y = n.y + x * Math.sin(a) + y * Math.cos(a); c.rotation = n.rotation; } }
  doc.value.nodes = doc.value.nodes.flatMap((x) => (x.id === n.id ? list : [x]));
  chosen.value = list.map((c) => c.id); commit(); draw();
}
function ungroup() { for (const n of many.value) delete n.group; commit(); }
function nudge(dx: number, dy: number) { for (const n of whole()) if (!n.locked) { n.x += dx; n.y += dy; } commit(); }
/** Un réglage vaut pour toute la sélection ; la position, pour l'ensemble ; le nom, le texte et le lien, pour un seul. */
function set(key: keyof Node, value: any) {
  const n = sel.value;
  if (!n) return;
  if (key === "x" || key === "y") { const d = value - n[key]; return nudge(key === "x" ? d : 0, key === "y" ? d : 0); }
  const list = ["text", "name", "link"].includes(key) ? [n] : many.value;
  for (const c of list) { if (["fontSize", "font", "weight", "lineHeight", "letterSpacing", "align", "case"].includes(key) && c.type !== "text") continue; if (value === undefined) delete (c as any)[key]; else (c as any)[key] = typeof value === "object" ? JSON.parse(JSON.stringify(value)) : value; if (key === "fill") delete c.gradient; }
  commit();
}
function size(key: "w" | "h", v: number) {
  const n = sel.value!;
  if (key === "w") n.auto = false;
  const next = Math.max(1, v), k = next / (n[key] || 1);
  if (n.ratio) { n.w = Math.round(n.w * k); n.h = Math.round(n.h * k); }
  n[key] = next;
  commit();
}
/** Un élément s'aligne sur sa planche ; plusieurs s'alignent entre eux. */
function align(axis: "x" | "y", at: number) {
  const list = many.value.filter((n) => !n.locked), size = axis === "x" ? "w" : "h", f = list.length > 1 ? bounds(list) : list[0] && parentOf(list[0]);
  if (!f) return;
  for (const n of list) { const d = Math.round(f[axis] + (f[size] - n[size]) * at) - n[axis]; for (const c of n.type === "frame" ? [n, ...doc.value.nodes.filter((k) => inFrame(k, n))] : [n]) c[axis] += d; }
  commit();
}
const share = (axis: "x" | "y") => { spread(many.value.filter((n) => !n.locked && n.type !== "frame"), axis); commit(); };
const toggle = (key: "hidden" | "locked" | "ratio") => { const on = !sel.value?.[key]; for (const n of many.value) n[key] = on; commit(); };
// Dégradé : ses couleurs et leurs positions.
const gradient = computed(() => sel.value?.gradient);
function filling(kind: string) { const n = sel.value!; if (kind === "flat") set("fill", gradient.value?.stops[0]?.color ?? n.fill); else set("gradient", gradient.value ? { ...gradient.value, type: kind } : { ...newGradient(hex(n.fill ?? "#7B6EF6")), type: kind, ...(kind === "radial" ? { from: [0.5, 0.5], to: [1, 0.5] } : {}) }); }
const stop = (i: number, change: Partial<Stop>) => set("gradient", { ...gradient.value!, stops: gradient.value!.stops.map((s, k) => (k === i ? { ...s, ...change } : s)) });
const addStop = () => { const s = [...gradient.value!.stops].sort((a, b) => a.at - b.at), k = s.length - 1; set("gradient", { ...gradient.value!, stops: [...s.slice(0, k), { ...s[k - 1]!, at: Math.round(((s[k - 1]!.at + s[k]!.at) / 2) * 100) / 100 }, s[k]!] }); };
/** Les couleurs déjà utilisées dans ce plan, à reprendre d'un clic. */
const palette = computed(() => [...new Set(doc.value.nodes.flatMap((n) => [n.fill, n.stroke, ...(n.gradient?.stops.map((g) => g.color) ?? [])]).filter((c): c is string => /^#[0-9a-f]{6}$/i.test(c ?? "")).map((c) => c.toLowerCase()))].slice(-16));
async function edit() { editing.value = true; await nextTick(); editor.value?.focus(); editor.value?.select(); }
const editorBox = computed(() => {
  const n = sel.value;
  if (!editing.value || !n || n.type !== "text" || !stage) return null;
  const z = zoom.value;
  return { left: `${stage.x() + n.x * z + 18}px`, top: `${stage.y() + n.y * z + 18}px`, width: `${Math.max(60, n.w * z)}px`, height: `${Math.max(24, (n.fontSize ?? 14) * (n.lineHeight ?? 1.2) * z * (n.text?.split("\n").length ?? 1) + 6)}px`, font: `${n.weight ?? 400} ${(n.fontSize ?? 14) * z}px ${n.font ?? "DM Sans"}` };
});

const FORMATS = [["iPhone 14", 390, 844], ["Android", 360, 800], ["iPad", 768, 1024], ["Web 1440", 1440, 900], ["Carré 1080", 1080, 1080], ["Story", 1080, 1920], ["Bannière", 1920, 1080], ["Logo 512", 512, 512]] as const;
function format(e: Event) { const f = FORMATS[Number((e.target as HTMLSelectElement).value)]; if (f && sel.value) { sel.value.w = f[1]; sel.value.h = f[2]; commit(); } }
function orient(portrait: boolean) { const n = sel.value!; if (n.w > n.h === portrait) { [n.w, n.h] = [n.h, n.w]; commit(); } }
/** Couleurs utilisées dans la planche sélectionnée : en changer une la change partout. */
const colors = computed(() => { const n = sel.value; if (n?.type !== "frame") return []; return [...new Set([n, ...doc.value.nodes.filter((c) => inFrame(c, n))].map((c) => c.fill).filter((c): c is string => !!c && c !== "none"))]; });
function recolor(from: string, to: string) { const n = sel.value!; for (const c of [n, ...doc.value.nodes.filter((c) => inFrame(c, n))]) if (c.fill === from) c.fill = to; commit(); }

// ---- exports et lecture du prototype
function snapshot(area: { x: number; y: number; w: number; h: number }, ratio = 1, type = "image/png") {
  const view = { position: stage.position(), scale: stage.scale()! };
  tr.nodes([]); layer.find(".hint").forEach((h) => h.hide());
  stage.scale({ x: 1, y: 1 }); stage.position({ x: 0, y: 0 });
  const url = layer.toDataURL({ x: area.x, y: area.y, width: area.w, height: area.h, pixelRatio: ratio, mimeType: type });
  stage.scale(view.scale); stage.position(view.position); draw();
  return url;
}
const scale = ref(1), kind = ref("png");
const EXPORTS = ["png", "jpg", "jpeg", "svg", "pdf"];
/** L'image d'un élément, embarquée dans le SVG pour qu'il se suffise à lui-même. */
function dataUrl(n: Node) {
  const img = picture(n);
  if (img instanceof HTMLCanvasElement) return img.toDataURL("image/png");
  if (!img.naturalWidth) return "";
  const c = document.createElement("canvas");
  c.width = img.naturalWidth; c.height = img.naturalHeight;
  c.getContext("2d")!.drawImage(img, 0, 0);
  return c.toDataURL("image/png");
}
function svgOf(area: Node) {
  const list = doc.value.nodes.filter((n) => !n.hidden && (n === area || (n.x < area.x + area.w && n.x + n.w > area.x && n.y < area.y + area.h && n.y + n.h > area.y)));
  const ordered = [...list.filter((n) => n.type === "frame"), ...list.filter((n) => n.type !== "frame")];
  return toSvg(ordered, area, { paint, href: dataUrl, lines: (n) => (layer.findOne(`#${n.id}`) as any)?.textArr?.map((l: any) => l.text) ?? cased(n).split("\n") }, scale.value);
}
async function exportImage() {
  const n = sel.value ?? frames.value[0];
  if (!n) return props.ws.toast("Rien à exporter : dessine une planche");
  const ext = kind.value;
  let content: string, href: string;
  if (ext === "svg") {
    const bytes = new TextEncoder().encode(svgOf(n));
    content = toBase64(bytes); href = `data:image/svg+xml;base64,${content}`;
  } else if (ext === "pdf") {
    const ratio = Math.max(2, scale.value), jpeg = snapshot(n, ratio, "image/jpeg").split(",")[1]!;
    const pdf = toPdf(Uint8Array.from(atob(jpeg), (c) => c.charCodeAt(0)), { w: Math.round(n.w * ratio), h: Math.round(n.h * ratio) }, { w: Math.round(n.w * 0.75), h: Math.round(n.h * 0.75) });
    content = toBase64(pdf); href = `data:application/pdf;base64,${content}`;
  } else {
    href = snapshot(n, scale.value, ext === "png" ? "image/png" : "image/jpeg"); content = href.split(",")[1]!;
  }
  const base = (n.name || props.name.split("/").pop()!.replace(/(\.canvas\.json|\.acrom)$/, "")).replace(/[\\/:*?"<>|]/g, " ");
  const folder = props.name.slice(0, props.name.lastIndexOf("/") + 1);
  const r = await props.ws.post("write", { path: `${folder}${base}${scale.value > 1 && ext !== "pdf" ? `@${scale.value}x` : ""}.${ext}`, content, base64: true, fresh: true });
  if (!r) return;
  doc.value.seen.push(r.path); commit(); // un export ne revient pas se poser sur le plan
  const a = document.createElement("a");
  a.href = href; a.download = r.path.split("/").pop(); a.click();
  props.ws.toast(`Exporté : ${r.path}`);
}
function play() {
  const start = sel.value?.type === "frame" ? sel.value : sel.value ? parentOf(sel.value) : frames.value[0];
  if (!start) return props.ws.toast("Dessine une planche pour lancer le prototype");
  shots.value = Object.fromEntries(frames.value.map((f) => [f.id, snapshot(f)]));
  playing.value = start.id;
}
const shown = computed(() => frames.value.find((f) => f.id === playing.value));
const spots = computed(() => { const f = shown.value; if (!f) return []; return doc.value.nodes.filter((n) => n.link && inFrame(n, f)).map((n) => ({ id: n.id, to: n.link!, style: { left: `${((n.x - f.x) / f.w) * 100}%`, top: `${((n.y - f.y) / f.h) * 100}%`, width: `${(n.w / f.w) * 100}%`, height: `${(n.h / f.h) * 100}%` } })); });

// ---- Inspecter
const css = computed(() => {
  const n = sel.value;
  if (!n) return "";
  const f = parentOf(n), out = [`width: ${Math.round(n.w)}px;`, `height: ${Math.round(n.h)}px;`, `left: ${Math.round(n.x - (f?.x ?? 0))}px;`, `top: ${Math.round(n.y - (f?.y ?? 0))}px;`];
  if (n.type === "text") out.push(`color: ${n.fill ?? "#1A1830"};`, `font-family: "${n.font ?? "DM Sans"}";`, `font-size: ${n.fontSize ?? 14}px;`, `font-weight: ${n.weight ?? 400};`, `line-height: ${n.lineHeight ?? 1.2};`, `letter-spacing: ${n.letterSpacing ?? 0}px;`, `text-align: ${n.align ?? "left"};`);
  else if (n.gradient) out.push(`background: ${cssFill(n.gradient, n.w, n.h)};`);
  else if (n.fill && n.fill !== "none") out.push(`background: ${rgba(n.fill, n.fillOpacity ?? 1)};`);
  if (n.type === "ellipse") out.push("border-radius: 50%;"); else if (n.radius) out.push(`border-radius: ${n.radius}px;`);
  if (n.stroke) out.push(`border: ${n.strokeWidth ?? 1}px solid ${n.stroke};`);
  if (n.shadow) out.push(`box-shadow: ${n.shadow.x}px ${n.shadow.y}px ${n.shadow.blur}px ${rgba(n.shadow.color, n.shadow.opacity)};`);
  const filter = [filterOf(n.adjust), n.blur && `blur(${n.blur}px)`].filter(Boolean).join(" ");
  if (filter) out.push(`filter: ${filter};`);
  if (n.opacity !== undefined && n.opacity < 1) out.push(`opacity: ${n.opacity};`);
  if (n.rotation) out.push(`transform: rotate(${n.rotation}deg);`);
  return out.join("\n");
});
const copy = () => navigator.clipboard.writeText(css.value).then(() => props.ws.toast("CSS copié"));

// Les calques sont montrés par l'explorateur de gauche : planches, puis leur contenu en retrait.
watchEffect(() => {
  const nodes = doc.value.nodes, boards = frames.value;
  const children = new Map<Node | undefined, Node[]>();
  for (let i = nodes.length - 1; i >= 0; i--) {
    const n = nodes[i]!;
    if (n.type === "frame") continue;
    const f = parentOf(n), list = children.get(f);
    if (list) list.push(n); else children.set(f, [n]);
  }
  const inside = (f?: Node) => children.get(f) ?? [];
  // Un gros import compte des milliers de calques : on ne détaille alors que la planche de la sélection.
  const big = nodes.length > 300, current = sel.value, open = current?.type === "frame" ? current : current && parentOf(current);
  const ordered = [...[...boards].reverse().flatMap((f) => [{ n: f, depth: 0 }, ...(!big || f === open ? inside(f).map((n) => ({ n, depth: 1 })) : [])]), ...(big && inside(undefined).length > 100 ? inside(undefined).filter((n) => n === current) : inside(undefined)).map((n) => ({ n, depth: 0 }))];
  props.ws.canvas = { path: props.name, selected: selected.value, chosen: chosen.value, layers: ordered.map(({ n, depth }) => ({ id: n.id, type: n.type, depth, label: label(n)!, hidden: n.hidden, src: n.src })), pick, remove };
});
onBeforeUnmount(() => { if (props.ws.canvas?.path === props.name) props.ws.canvas = null; });
watch(selected, () => { editing.value = false; });
watch([more, proto], () => stage && attach());
// Élément modifié par un agent : sélectionné et montré à l'écran.
watch(() => props.ws.reveal?.at, reveal);
function reveal() {
  const r = props.ws.reveal, n = r?.path === props.name && r.node ? doc.value.nodes.find((x) => x.id === r.node) : undefined;
  if (!n || !stage) return;
  selected.value = n.id;
  show(n.type === "frame" ? n : parentOf(n) ?? n);
  attach();
}

function key(e: KeyboardEvent) {
  if ((e.target as HTMLElement).matches("input, textarea, select, [contenteditable]")) return;
  if (playing.value) { if (e.key === "Escape") playing.value = ""; return; }
  if (e.code === "Space") { e.preventDefault(); if (!spacing.value) { spacing.value = true; draw(); } return; }
  if (pen) { const undo = (e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z"; if (undo || e.key === "Backspace") { e.preventDefault(); pen.pts.pop(); if (!pen.pts.length) pen = null; return penDraw(); } if (e.key === "Enter" || e.key === "Escape") { e.preventDefault(); return penEnd(false); } }
  if (cropping.value && ["Enter", "Escape"].includes(e.key)) { e.preventDefault(); return endCrop(e.key === "Enter"); }
  if (pointsOf.value && ["Delete", "Backspace"].includes(e.key)) { e.preventDefault(); return dropPoint(); }
  if (pointsOf.value && ["Enter", "Escape"].includes(e.key)) { e.preventDefault(); return endPoints(); }
  const c = e.ctrlKey || e.metaKey, m = e.shiftKey, k = e.key.toLowerCase(), far = m ? 10 : 1, some = chosen.value.length > 0;
  // Les raccourcis habituels des logiciels de dessin. Ctrl+C, X et V passent par le presse-papiers (voir plus haut).
  if (c && k === "v") { inPlace = m; setTimeout(() => (inPlace = false)); return; }
  const act: Record<string, () => void> = c && !e.altKey ? {
    z: () => (m ? travel(future, past) : travel(past, future)), y: () => travel(future, past), d: duplicate, a: all, g: m ? ungroup : group, l: () => toggle("locked"), h: () => toggle("hidden"), s: () => {},
    b: () => set("weight", (sel.value?.weight ?? 400) >= 700 ? 400 : 700), "0": () => setZoom(1), "1": fit, "7": () => (masked.value ? unmask() : maskIt()), "2": () => { if (chosen.value.length) show(bounds(many.value) as Node); }, "+": () => setZoom(zoom.value * 1.2), "=": () => setZoom(zoom.value * 1.2), "-": () => setZoom(zoom.value / 1.2),
    arrowup: () => stack(m ? "top" : "up"), arrowdown: () => stack(m ? "bottom" : "down"), "]": () => stack(m ? "top" : "up"), "[": () => stack(m ? "bottom" : "down"),
  } : c ? { d: duplicate } : e.altKey ? { a: () => align("x", 0), h: () => align("x", 0.5), d: () => align("x", 1), w: () => align("y", 0), v: () => align("y", 0.5), s: () => align("y", 1) } : {
    delete: erase, backspace: erase, escape: () => { chosen.value = []; rounding = ""; tool.value = "select"; draw(); }, enter: () => { if (sel.value?.type === "text") edit(); }, tab: () => next(m ? -1 : 1),
    arrowleft: () => nudge(-far, 0), arrowright: () => nudge(far, 0), arrowup: () => nudge(0, -far), arrowdown: () => nudge(0, far),
  };
  const needs = ["delete", "backspace", "enter", "tab", "arrowleft", "arrowright", "arrowup", "arrowdown"].includes(k) && !c;
  if (act[k] && (some || !needs) && !(k === "7" && !some)) { e.preventDefault(); act[k]!(); return; }
  if (c || e.altKey) return;
  // Un chiffre règle l'opacité de la sélection : 5 donne 50 %, 0 donne 100 %.
  if (some && /^Digit|^Numpad\d/.test(e.code) && /^\d$/.test(e.key)) { e.preventDefault(); return set("opacity", +e.key ? +e.key / 10 : 1); }
  if (k === "a") return startPoints();
  const t = TOOLS.find((x) => x[3] === k); if (t) pickTool(t[0]);
}
/** Tout prendre : le contenu de la planche en cours, sinon tout le plan. */
function all() {
  const n = sel.value, f = n?.type === "frame" ? n : n && parentOf(n), inside = f ? doc.value.nodes.filter((c) => inFrame(c, f)) : [];
  const list = inside.length && !inside.every((c) => chosen.value.includes(c.id)) ? inside : doc.value.nodes.filter((c) => c.type === "frame" || !parentOf(c));
  chosen.value = list.filter((c) => !c.hidden && !c.locked).map((c) => c.id);
  attach(); rulers();
}
function next(step: number) { const list = doc.value.nodes.filter((n) => !n.hidden), i = list.findIndex((n) => n.id === selected.value); selected.value = list[(i + step + list.length) % list.length]!.id; attach(); rulers(); }
const keyUp = (e: KeyboardEvent) => { if (e.code === "Space") { spacing.value = false; draw(); } };
function pickTool(t: string) { if (t === "picture") return props.ws.pickFiles((f: File[]) => importFiles(f)); if (pen) penEnd(false); if (cropping.value) endCrop(); tool.value = t; if (!["select", "eraser", "dropper"].includes(t)) selected.value = ""; pointsOf.value = ""; draw(); }

onMounted(async () => {
  await nextTick();
  stage = new Konva.Stage({ container: host.value!, width: host.value!.clientWidth, height: host.value!.clientHeight });
  layer = new Konva.Layer();
  stage.add(layer);
  stage.on("mousedown", down); stage.on("mousemove", moveTo); stage.on("mouseup", up); stage.on("wheel", wheel);
  window.addEventListener("keydown", key); window.addEventListener("keyup", keyUp); window.addEventListener("paste", paste); window.addEventListener("copy", toClip); window.addEventListener("cut", toClip); window.addEventListener("mouseup", up);
  let first = true;
  observer = new ResizeObserver(() => { if (!host.value?.clientWidth) return; stage.size({ width: host.value.clientWidth, height: host.value.clientHeight }); if (first) { first = false; show(); reveal(); gathering = setTimeout(gatherImages, 300); } else rulers(); });
  observer.observe(host.value!);
  while (props.ws.placing.length) place(props.ws.placing.shift());
});
onBeforeUnmount(() => { window.removeEventListener("keydown", key); window.removeEventListener("keyup", keyUp); window.removeEventListener("paste", paste); window.removeEventListener("copy", toClip); window.removeEventListener("cut", toClip); window.removeEventListener("mouseup", up); observer?.disconnect(); stage?.destroy(); });

const TOOLS = [
  ["select", "Sélection", "M5 3l14 8-6 2-3 6z", "v"], ["frame", "Planche", "M8 3v18M16 3v18M3 8h18M3 16h18", "b"], ["rect", "Rectangle", "M4 5h16v14H4z", "r"], ["ellipse", "Ellipse", "M12 4a8 8 0 1 0 .1 0z", "o"],
  ["text", "Texte", "M5 6V4h14v2M12 4v16M9 20h6", "t"], ["picture", "Image", "M4 4h16v16H4zM4 16l5-5 4 4 3-3 4 4M15 8h.01", "k"], ["star", "Polygone ou étoile", "M12 3l2.700 6 6.300.600-4.800 4.300 1.400 6.300L12 17l-5.600 3.200 1.400-6.300L3 9.600 9.300 9z", "y"], ["pen", "Plume", "M12 3l6 9-4 8h-4l-4-8zM12 3v9M12 14.500a1.500 1.500 0 100-3 1.500 1.500 0 000 3z", "p"], ["brush", "Pinceau", "M20 4L10 14M10 14c-2-1-5 0-5 3 0 2-1 3-2 3 4 1 9 0 9-4 0-1-1-2-2-2z", "n"], ["eraser", "Gomme", "M9 20l-5-5a1.500 1.500 0 010-2l9-9 7 7-9 9zM8.500 8.500l7 7M9 20h11", "e"], ["dropper", "Pipette", "M14 6l4 4M12 8l4 4-8 8H4v-4zM14 6l2-2a2.800 2.800 0 014 4l-2 2", "i"], ["line", "Trait", "M5 19L19 5", "l"], ["hand", "Main", "M8 13V6a1.500 1.500 0 013 0v5V4.500a1.500 1.500 0 013 0V11V6a1.500 1.500 0 013 0v8c0 4-2.500 7-6 7-3 0-4-1.500-7-6 0-2 2-2 3-1z", "h"],
] as const;
const FONTS = ["DM Sans", "Syne", "DM Mono", "Arial", "Georgia", "Times New Roman", "Courier New", "Verdana"];
const BLENDS = [["source-over", "Normal"], ["multiply", "Produit"], ["screen", "Écran"], ["overlay", "Incrustation"], ["darken", "Obscurcir"], ["lighten", "Éclaircir"], ["difference", "Différence"]] as const;
const ALIGN = [["x", 0, "Aligner à gauche", "M4 3v18M8 8h10v8H8z"], ["x", 0.5, "Centrer horizontalement", "M12 3v18M6 9h12v6H6z"], ["x", 1, "Aligner à droite", "M20 3v18M6 8h10v8H6z"], ["y", 0, "Aligner en haut", "M3 4h18M8 8h8v10H8z"], ["y", 0.5, "Centrer verticalement", "M3 12h18M9 6h6v12H9z"], ["y", 1, "Aligner en bas", "M3 20h18M8 6h8v10H8z"]] as const;
/** Les quatre façons de combiner : ce qui reste est plein, le contour rappelle les deux formes. */
const MIXES: [Mix, string, [string, string]][] = [
  ["unite", "Unir", ["M4 4h11v5h5v11H9v-5H4z", "M4 4h11v5h5v11H9v-5H4z"]], ["subtract", "Retirer la forme du dessus", ["M4 4h11v5H9v6H4z", "M4 4h11v11H4zM9 9h11v11H9z"]],
  ["intersect", "Garder la partie commune", ["M9 9h6v6H9z", "M4 4h11v11H4zM9 9h11v11H9z"]], ["exclude", "Retirer la partie commune", ["M4 4h11v11H4zM9 9h11v11H9z", "M4 4h11v11H4zM9 9h11v11H9z"]],
];
const newShadow = (): Shadow => ({ color: "#000000", x: 4, y: 4, blur: 8, opacity: 0.25 });
const shadow = (k: keyof Shadow, v: any) => set("shadow", { ...sel.value!.shadow!, [k]: v });
const hex = (c?: string) => (/^#[0-9a-f]{6}$/i.test(c ?? "") ? c! : "#000000");
const val = (e: Event) => (e.target as HTMLInputElement).value;
const num = (e: Event) => Number(val(e)) || 0;
</script>
<template>
  <div class="design">
    <ImportFrom v-if="importing" :ws="ws" mode="design" @close="importing = false" @files="(f) => { importing = false; importFiles(f); }" @figma="(d) => { importing = false; importDesign(d, d.name || 'Figma'); }" />
    <div class="area">
      <div class="corner"></div>
      <canvas ref="top" class="ruler h"></canvas>
      <canvas ref="left" class="ruler v"></canvas>
      <div ref="host" :class="['plane', { draws: !['select', 'hand'].includes(tool), hand: tool === 'hand' || spacing, dropping }]" @dragover.prevent="dropping = true" @dragleave="dropping = false" @drop.prevent="drop"></div>
      <div class="float tools" role="toolbar" aria-label="Outils">
        <button v-for="[id, title, d, k] in TOOLS" :key="id" type="button" :title="`${title} (${k.toUpperCase()})`" :aria-label="title" :aria-pressed="tool === id" :class="{ on: tool === id }" @click="pickTool(id)"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path :d="d" /></svg></button>
        <span class="sep" aria-hidden="true"></span>
        <button type="button" title="Ajouter une planche à ce plan" aria-label="Ajouter une planche" @click="addBoard"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M14 4H4v16h16V10M18 2v6M15 5h6" /></svg></button>
        <button type="button" title="Nouvel espace de travail : un dossier avec son propre plan" aria-label="Nouvel espace de travail" @click="ws.newSpace?.()"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7a2 2 0 012-2h4l2 2h8a2 2 0 012 2v8a2 2 0 01-2 2H5a2 2 0 01-2-2zM12 10v6M9 13h6" /></svg></button>
        <button type="button" title="Importer depuis Figma ou Adobe XD" aria-label="Importer depuis Figma ou Adobe XD" @click="importing = true"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 4v11M7 10l5 5 5-5M5 20h14" /></svg></button>
      </div>
      <div v-if="sel" class="float add">
        <select aria-label="Échelle" title="Échelle" v-model.number="scale"><option :value="1">1×</option><option :value="2">2×</option><option :value="3">3×</option></select><select aria-label="Format d’export" title="Format d’export" v-model="kind"><option v-for="f in EXPORTS" :key="f" :value="f">{{ f.toUpperCase() }}</option></select><button type="button" class="main" title="Exporter la sélection" @click="exportImage">Exporter</button>
      </div>
      <div class="float bar" role="toolbar" aria-label="Élément choisi">
        <template v-if="proto">
          <label v-if="sel && sel.type !== 'frame'" class="tip">Au clic <select aria-label="Aller à la planche" :value="sel.link ?? ''" @change="set('link', val($event) || undefined)"><option value="">Aucune action</option><option v-for="f in frames" :key="f.id" :value="f.id">Ouvrir « {{ label(f) }} »</option></select></label>
          <span v-else class="tip">Choisis un élément, puis la planche qu'il ouvre</span>
          <button type="button" title="Lancer le prototype" @click="play">▷ Lancer</button>
        </template>
        <template v-else-if="cropping"><span class="tip">Tire le cadre</span><button type="button" title="Entrée" @click="endCrop()">Recadrer</button><button type="button" title="Échap" @click="endCrop(false)">Annuler</button></template>
        <template v-else-if="pointsOf"><span class="tip">Double-clic : ajouter un point · Alt + clic : courbe ou angle</span><button type="button" title="Entrée" @click="endPoints">Terminer</button></template>
        <template v-else-if="['pen', 'brush', 'eraser', 'dropper', 'star'].includes(tool)">
          <input v-if="['pen', 'brush', 'dropper'].includes(tool)" v-model="ink" type="color" aria-label="Couleur" title="Couleur" />
          <label v-if="['pen', 'brush', 'eraser'].includes(tool)" class="tip" :title="`Épaisseur : ${width}`"><input v-model.number="width" type="range" min="1" max="120" aria-label="Épaisseur" /><span class="pct">{{ width }}</span></label>
          <template v-if="tool === 'star'"><label class="f n" title="Nombre de branches"><i>✶</i><input type="number" min="3" max="60" aria-label="Branches" :value="star.sides" @change="reshape('sides', num($event))" /></label><label class="tip" title="Creux : 0 donne un polygone">Creux <input type="range" min="0" max="95" aria-label="Creux" :value="star.hollow" @change="reshape('hollow', num($event))" /></label></template>
        </template>
        <template v-else-if="sel">
          <template v-if="mixable.length > 1"><button v-for="[op, title, d] in MIXES" :key="op" type="button" class="ico" :title="title" :aria-label="title" @click="mix(op)"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" aria-hidden="true"><path :d="d[0]" fill="currentColor" stroke="none" fill-rule="evenodd" /><path :d="d[1]" /></svg></button></template>
          <button v-if="many.length > 1 || masked" type="button" :class="['ico', { on: masked }]" :title="masked ? 'Retirer le masque (Ctrl+7)' : 'Masque : ne garder que ce qui est dans la forme du dessus (Ctrl+7)'" aria-label="Masque" @click="masked ? unmask() : maskIt()"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="M4 4h16v16H4z" stroke-dasharray="3 3" /><path d="M12 7a5 5 0 100 10 5 5 0 000-10z" fill="currentColor" stroke="none" /></svg></button>
          <template v-if="many.length === 1 && !sel.locked">
            <button v-if="TRACED.includes(sel.type)" type="button" class="ico" title="Modifier les points (A)" aria-label="Modifier les points" @click="startPoints"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="M5 17C6 8 18 8 19 17M3 17h4v4H3zM17 17h4v4h-4zM10 5h4v4h-4z" /></svg></button>
            <button v-if="sel.type === 'image'" type="button" class="ico" title="Recadrer" aria-label="Recadrer" @click="startCrop"><Ico name="crop" /></button>
            <button v-if="sel.type === 'image' && /\.svg$/i.test(sel.src ?? '')" type="button" title="Ouvrir ce SVG en formes modifiables" @click="openShapes">Modifier les formes</button>
          </template>
          <input v-if="sel.type !== 'image' && sel.type !== 'line' && sel.fill !== 'none'" type="color" aria-label="Couleur" title="Couleur" :value="hex(sel.fill ?? (sel.type === 'frame' ? '#ffffff' : '#1a1830'))" @change="set('fill', val($event))" />
          <template v-if="sel.type === 'text'">
            <select aria-label="Police" title="Police" :value="sel.font ?? 'DM Sans'" @change="set('font', val($event))"><option v-for="f in [...new Set([...FONTS, sel.font ?? 'DM Sans'])]" :key="f">{{ f }}</option></select>
            <label class="f n" title="Taille du texte"><i>T</i><input type="number" aria-label="Taille" :value="sel.fontSize ?? 14" @change="set('fontSize', num($event))" /></label>
          </template>
          <template v-else><label class="f n" title="Largeur"><i>L</i><input type="number" aria-label="Largeur" :value="Math.round(sel.w)" @change="size('w', num($event))" /></label><label class="f n" title="Hauteur"><i>H</i><input type="number" aria-label="Hauteur" :value="Math.round(sel.h)" @change="size('h', num($event))" /></label></template>
          <button type="button" title="Tous les réglages de l'élément" :aria-expanded="more" :class="{ on: more }" @click="settings">Réglages</button>
        </template>
        <button type="button" title="Relier les planches entre elles et les essayer" :aria-pressed="proto" :class="{ on: proto }" @click="proto = !proto">Prototype</button>
      </div>
      <div class="float history">
        <button type="button" title="Zoom arrière" aria-label="Zoom arrière" @click="setZoom(zoom / 1.2)">−</button><span class="pct">{{ Math.round(zoom * 100) }} %</span><button type="button" title="Zoom avant" aria-label="Zoom avant" @click="setZoom(zoom * 1.2)">+</button>
        <button type="button" title="Annuler" aria-label="Annuler" @click="travel(past, future)">↶</button><button type="button" title="Rétablir" aria-label="Rétablir" @click="travel(future, past)">↷</button><button type="button" title="Tout voir" @click="fit">⤢</button>
      </div>
      <textarea v-if="editorBox" ref="editor" class="inline" aria-label="Texte sur le plan" :style="editorBox" :value="sel?.text" @input="set('text', val($event))" @blur="editing = false" @keydown.esc="editing = false"></textarea>
    </div>

    <aside v-if="sel && more && !proto" aria-label="Réglages de l'élément">
        <div class="icons"><button v-for="[axis, at, title, d] in ALIGN" :key="title" type="button" :title="title" :aria-label="title" :disabled="many.length < 2 && !parentOf(sel)" @click="align(axis, at)"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path :d="d" /></svg></button></div>
        <div v-if="many.length > 1" class="line"><button type="button" :disabled="many.length < 3" @click="share('x')">Répartir ↔</button><button type="button" :disabled="many.length < 3" @click="share('y')">Répartir ↕</button><button type="button" @click="sel.group ? ungroup() : group()">{{ sel.group ? "Dégrouper" : "Grouper" }}</button></div>
        <div class="line">
          <select aria-label="Mode de fusion" :value="sel.blend ?? 'source-over'" @change="set('blend', val($event))"><option v-for="[v, t] in BLENDS" :key="v" :value="v">{{ t }}</option></select>
          <label class="f s"><i>%</i><input type="number" min="0" max="100" aria-label="Opacité" :value="Math.round((sel.opacity ?? 1) * 100)" @change="set('opacity', num($event) / 100)" /></label>
          <button type="button" :aria-label="sel.hidden ? 'Afficher' : 'Masquer'" :title="sel.hidden ? 'Afficher' : 'Masquer'" @click="toggle('hidden')"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path :d="sel.hidden ? 'M3 3l18 18M10 6a9 9 0 0 1 11 6 12 12 0 0 1-2 3M6 7a12 12 0 0 0-3 5 9.500 9.500 0 0 0 12 5' : 'M3 12a9.500 9.500 0 0 1 18 0 9.500 9.500 0 0 1-18 0zM12 9a3 3 0 1 0 .1 0z'" /></svg></button>
          <button type="button" :aria-pressed="!!sel.locked" :class="{ on: sel.locked }" title="Verrouiller" aria-label="Verrouiller" @click="toggle('locked')"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path :d="sel.locked ? 'M6 11h12v9H6zM8 11V8a4 4 0 0 1 8 0v3' : 'M6 11h12v9H6zM8 11V8a4 4 0 0 1 7-2.500'" /></svg></button>
        </div>
        <div v-if="sel.type !== 'frame'" class="line"><button type="button" title="Retourner de gauche à droite" aria-label="Retourner de gauche à droite" @click="mirror('x')"><Ico name="flip" /></button><button type="button" title="Retourner de haut en bas" aria-label="Retourner de haut en bas" @click="mirror('y')"><Ico name="flipv" /></button></div>
        <div v-if="sel.star" class="line"><label class="f" title="Nombre de branches"><i>✶</i><input type="number" min="3" max="60" aria-label="Branches" :value="sel.star.sides" @change="reshape('sides', num($event))" /></label><label class="f" title="Creux : 0 donne un polygone"><i>Creux</i><input type="number" min="0" max="95" aria-label="Creux" :value="sel.star.hollow" @change="reshape('hollow', num($event))" /></label></div>
        <template v-if="sel.type === 'image'">
          <h4>Retouche <button v-if="sel.adjust" type="button" title="Remettre à zéro" aria-label="Remettre à zéro" @click="set('adjust', undefined); draw()">↺</button></h4>
          <label v-for="[k, title, from, to] in TUNES" :key="k" class="tune"><span>{{ title }}</span><input type="range" :min="from" :max="to" :aria-label="title" :value="sel.adjust?.[k] ?? 0" @input="tune(k, num($event))" @change="commit()" /><b>{{ sel.adjust?.[k] ?? 0 }}</b></label>
          <button v-if="sel.rubs" type="button" @click="set('rubs', undefined); draw()">Rendre ce qui est gommé</button>
        </template>
        <div v-if="sel.type === 'frame'" class="line">
          <select aria-label="Tailles prédéfinies" @change="format"><option value="">Tailles prédéfinies</option><option v-for="(f, i) in FORMATS" :key="f[0]" :value="i">{{ f[0] }} · {{ f[1] }}×{{ f[2] }}</option></select>
          <button type="button" aria-label="Portrait" title="Portrait" @click="orient(true)">▯</button><button type="button" aria-label="Paysage" title="Paysage" @click="orient(false)">▭</button>
        </div>
        <div class="grid">
          <label class="f"><i>W</i><input type="number" :value="Math.round(sel.w)" @change="size('w', num($event))" /></label><label class="f"><i>H</i><input type="number" :value="Math.round(sel.h)" @change="size('h', num($event))" /></label>
          <button type="button" :aria-pressed="!!sel.ratio" :class="{ on: sel.ratio }" title="Garder les proportions" aria-label="Garder les proportions" @click="toggle('ratio')"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path :d="'M9 7H7a5 5 0 0 0 0 10h2M15 7h2a5 5 0 0 1 0 10h-2M8 12h8'" /></svg></button>
          <label class="f"><i>X</i><input type="number" :value="sel.x" @change="set('x', num($event))" /></label><label class="f"><i>Y</i><input type="number" :value="sel.y" @change="set('y', num($event))" /></label><span></span>
          <label class="f"><i>∠</i><input type="number" aria-label="Rotation" :value="sel.rotation ?? 0" @change="set('rotation', num($event))" /></label>
          <label v-if="['rect', 'image', 'frame'].includes(sel.type)" class="f"><i>◜</i><input type="number" aria-label="Arrondi" :value="sel.radius ?? 0" @change="set('radius', num($event))" /></label>
        </div>

        <template v-if="sel.type === 'text'">
          <h4>Texte</h4>
          <textarea rows="2" aria-label="Contenu du texte" :value="sel.text" @input="set('text', val($event))"></textarea>
          <select aria-label="Police" :value="sel.font ?? 'DM Sans'" @change="set('font', val($event))"><option v-for="f in [...new Set([...FONTS, sel.font ?? 'DM Sans'])]" :key="f">{{ f }}</option></select>
          <div class="line"><label class="f"><i>T</i><input type="number" aria-label="Taille" :value="sel.fontSize ?? 14" @change="set('fontSize', num($event))" /></label><select aria-label="Graisse" :value="sel.weight ?? 400" @change="set('weight', num($event))"><option v-for="w in [400, 500, 600, 700]" :key="w" :value="w">{{ w }}</option></select></div>
          <div class="line"><label class="f"><i>↕</i><input type="number" step="0.1" aria-label="Interligne" :value="sel.lineHeight ?? 1.2" @change="set('lineHeight', num($event))" /></label><label class="f"><i>AV</i><input type="number" aria-label="Interlettrage" :value="sel.letterSpacing ?? 0" @change="set('letterSpacing', num($event))" /></label></div>
          <div class="icons">
            <button v-for="[v, t] in [['upper', 'AA'], ['title', 'Aa'], ['lower', 'aa']]" :key="v" type="button" :class="{ on: sel.case === v }" @click="set('case', sel.case === v ? undefined : v)">{{ t }}</button>
            <button v-for="[v, t, d] in [['left', 'À gauche', 'M4 6h16M4 12h10M4 18h13'], ['center', 'Centré', 'M4 6h16M7 12h10M5 18h14'], ['right', 'À droite', 'M4 6h16M10 12h10M7 18h13'], ['justify', 'Justifié', 'M4 6h16M4 12h16M4 18h16']]" :key="v" type="button" :title="t" :aria-label="t" :class="{ on: (sel.align ?? 'left') === v }" @click="set('align', v)"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path :d="d" /></svg></button>
          </div>
        </template>

        <template v-if="sel.type !== 'image' && sel.type !== 'line'">
          <h4>Remplissage <button type="button" :aria-label="sel.fill === 'none' ? 'Ajouter un remplissage' : 'Retirer le remplissage'" @click="set('fill', sel.fill === 'none' ? '#B1B2B5' : 'none')">{{ sel.fill === "none" ? "+" : "−" }}</button></h4>
          <select v-if="sel.fill !== 'none' || gradient" aria-label="Sorte de remplissage" :value="gradient?.type ?? 'flat'" @change="filling(val($event))"><option value="flat">Uni</option><option value="linear">Dégradé linéaire</option><option value="radial">Dégradé rond</option></select>
          <template v-if="gradient">
            <div class="band" :style="{ background: cssFill({ ...gradient, type: 'linear', from: [0, 0.5], to: [1, 0.5] }, 100, 10) }"></div>
            <div v-for="(g, i) in gradient.stops" :key="i" class="line"><input type="color" :aria-label="`Couleur ${i + 1}`" :value="hex(g.color)" @change="stop(i, { color: val($event) })" /><label class="f" title="Position"><i>↦</i><input type="number" min="0" max="100" :aria-label="`Position ${i + 1}`" :value="Math.round(g.at * 100)" @change="stop(i, { at: Math.min(1, Math.max(0, num($event) / 100)) })" /></label><label class="f" title="Opacité"><i>%</i><input type="number" min="0" max="100" :aria-label="`Opacité ${i + 1}`" :value="Math.round((g.opacity ?? 1) * 100)" @change="stop(i, { opacity: Math.min(1, Math.max(0, num($event) / 100)) })" /></label><button type="button" :aria-label="`Retirer la couleur ${i + 1}`" :disabled="gradient.stops.length < 3" @click="set('gradient', { ...gradient, stops: gradient.stops.filter((_, k) => k !== i) })">−</button></div>
            <div class="line"><button type="button" @click="addStop">+ Couleur</button><button type="button" @click="set('gradient', { ...gradient, stops: gradient.stops.map((g) => ({ ...g, at: 1 - g.at })).reverse() })">Inverser</button></div>
          </template>
          <div v-else-if="sel.fill !== 'none'" class="line"><input type="color" aria-label="Couleur" :value="hex(sel.fill ?? (sel.type === 'frame' ? '#ffffff' : '#1a1830'))" @change="set('fill', val($event))" /><input type="text" aria-label="Code couleur" :value="(sel.fill ?? (sel.type === 'frame' ? '#ffffff' : '#1A1830')).replace('#', '')" @change="set('fill', '#' + val($event).replace('#', ''))" /><label class="f s"><i>%</i><input type="number" min="0" max="100" aria-label="Opacité du remplissage" :value="Math.round((sel.fillOpacity ?? 1) * 100)" @change="set('fillOpacity', num($event) / 100)" /></label></div>
          <div v-if="palette.length && !gradient" class="palette"><button v-for="c in palette" :key="c" type="button" :style="{ background: c }" :title="c" :aria-label="`Reprendre ${c}`" @click="set('fill', c)"></button></div>
        </template>

        <h4>Contour <button type="button" :aria-label="sel.stroke ? 'Retirer le contour' : 'Ajouter un contour'" @click="set('stroke', sel.stroke ? undefined : '#000000')">{{ sel.stroke ? "−" : "+" }}</button></h4>
        <div v-if="sel.stroke" class="line"><input type="color" aria-label="Couleur du contour" :value="hex(sel.stroke)" @change="set('stroke', val($event))" /><label class="f"><i>px</i><input type="number" aria-label="Épaisseur" :value="sel.strokeWidth ?? 1" @change="set('strokeWidth', num($event))" /></label><select aria-label="Sorte de contour" :value="sel.dash ?? ''" @change="set('dash', val($event) || undefined)"><option value="">Plein</option><option value="dash">Tirets</option><option value="dot">Points</option></select></div>
        <div v-if="sel.stroke && sel.type !== 'line'" class="line"><select aria-label="Bouts" title="Bouts" :value="sel.cap ?? 'butt'" @change="set('cap', val($event))"><option value="butt">Bouts droits</option><option value="round">Bouts ronds</option></select><select aria-label="Angles" title="Angles" :value="sel.join ?? 'miter'" @change="set('join', val($event))"><option value="miter">Angles vifs</option><option value="round">Angles ronds</option><option value="bevel">Angles coupés</option></select></div>

        <h4>Ombre <button type="button" :aria-label="sel.shadow ? 'Retirer l’ombre' : 'Ajouter une ombre'" @click="set('shadow', sel.shadow ? undefined : newShadow())">{{ sel.shadow ? "−" : "+" }}</button></h4>
        <template v-if="sel.shadow">
          <div class="line"><input type="color" aria-label="Couleur de l’ombre" :value="hex(sel.shadow.color)" @change="shadow('color', val($event))" /><label class="f s"><i>%</i><input type="number" aria-label="Opacité de l’ombre" :value="Math.round(sel.shadow.opacity * 100)" @change="shadow('opacity', num($event) / 100)" /></label></div>
          <div class="line"><label class="f"><i>X</i><input type="number" :value="sel.shadow.x" @change="shadow('x', num($event))" /></label><label class="f"><i>Y</i><input type="number" :value="sel.shadow.y" @change="shadow('y', num($event))" /></label><label class="f"><i>Flou</i><input type="number" :value="sel.shadow.blur" @change="shadow('blur', num($event))" /></label></div>
        </template>

        <h4>Flou <button type="button" :aria-label="sel.blur ? 'Retirer le flou' : 'Ajouter un flou'" @click="set('blur', sel.blur ? undefined : 4)">{{ sel.blur ? "−" : "+" }}</button></h4>
        <label v-if="sel.blur" class="f"><i>px</i><input type="number" aria-label="Rayon du flou" :value="sel.blur" @change="set('blur', num($event))" /></label>

        <template v-if="colors.length">
          <h4>Couleurs sélectionnées</h4>
          <div v-for="c in colors" :key="c" class="line"><input type="color" :aria-label="`Changer ${c}`" :value="hex(c)" @change="recolor(c, val($event))" /><span>{{ c.replace("#", "").toUpperCase() }}</span></div>
        </template>

        <h4>Calque</h4>
        <div class="line"><button type="button" @click="stack('up')">Monter</button><button type="button" @click="stack('down')">Descendre</button></div>
        <div class="line"><button type="button" @click="duplicate">Dupliquer</button><button type="button" @click="erase">Supprimer</button></div>

        <h4>Code</h4>
        <pre>{{ css }}</pre>
        <button type="button" @click="copy">Copier le CSS</button>
    </aside>

    <div v-if="shown" class="play" role="dialog" aria-label="Prototype">
      <header><span>{{ label(shown) }}</span><button type="button" @click="playing = ''">Fermer</button></header>
      <div class="screen"><div class="shot"><img :src="shots[shown.id]" :alt="label(shown)" /><button v-for="s in spots" :key="s.id" type="button" class="spot" :style="s.style" aria-label="Suivre le lien" @click="playing = s.to"></button></div></div>
    </div>
  </div>
</template>
<style scoped>
.design { flex: 1; min-height: 0; display: flex; position: relative; font-size: 12px; }
.area { flex: 1; min-width: 0; position: relative; display: grid; grid-template-columns: 18px minmax(0, 1fr); grid-template-rows: 18px minmax(0, 1fr); }
.corner { background: #151423; } .ruler { display: block; width: 100%; height: 100%; min-width: 0; min-height: 0; } .ruler.v { position: absolute; left: 0; top: 18px; width: 18px; height: calc(100% - 18px); } .ruler.h { height: 18px; }
.plane { grid-column: 2; grid-row: 2; min-width: 0; min-height: 0; overflow: hidden; background-color: #0B0A12; background-image: radial-gradient(rgba(123,110,246,0.22) 1px, transparent 1px); background-size: 24px 24px; } .plane.draws { cursor: crosshair; } .plane.hand { cursor: grab; } .plane.dropping { outline: 2px dashed #7B6EF6; outline-offset: -6px; }
.float { position: absolute; display: flex; flex-wrap: wrap; justify-content: center; gap: 2px; padding: 5px; border-radius: 10px; background: #151423; box-shadow: 0 6px 20px rgba(0,0,0,.35); }
.tools { top: 28px; left: 26px; flex-direction: column; flex-wrap: nowrap; max-height: calc(100% - 120px); overflow-y: auto; } .history { left: 26px; bottom: 10px; } .add { right: 10px; bottom: 10px; }
.float.tools button { flex: 0 0 30px; } .sep { flex: 0 0 1px; margin: 3px 5px; align-self: stretch; background: #252238; }
.bar { top: 28px; right: 10px; left: 72px; width: fit-content; margin-left: auto; align-items: center; gap: 5px; z-index: 3; } .float.bar button { width: auto; padding: 0 12px; font-weight: 600; } .float.bar button.ico { width: 30px; padding: 0; } .float.bar button.on { background: #7B6EF6; color: #0B0A12; } .bar select { height: 30px; max-width: 170px; } .bar .n { width: 74px; height: 30px; box-sizing: border-box; } .bar .tip { display: flex; align-items: center; gap: 7px; padding: 0 8px; color: #C7C4DE; } .pct { min-width: 42px; text-align: center; line-height: 30px; color: #C7C4DE; }
.float.add button { width: auto; padding: 0 10px; background: #1C1A2E; }
.float.add button.main { background: #7B6EF6; color: #0B0A12; font-weight: 700; }
.float button { width: 30px; height: 30px; display: grid; place-items: center; padding: 0; background: transparent; }
button, select { border: 0; border-radius: 7px; background: #1C1A2E; color: #E8E6F5; padding: 6px 8px; cursor: pointer; font-family: inherit; font-size: 12px; min-width: 0; } button:disabled { opacity: .35; cursor: default; }
.float button.on, button.on, button.main { background: #7B6EF6; color: #0B0A12; }
aside { position: absolute; z-index: 3; top: 74px; right: 10px; width: 240px; max-height: calc(100% - 130px); box-sizing: border-box; overflow-y: auto; padding: 10px 12px 14px; border-radius: 12px; background: #151423; box-shadow: 0 10px 30px rgba(0,0,0,.45); display: flex; flex-direction: column; gap: 7px; }
aside > * { flex-shrink: 0; }
.line, h4 { display: flex; align-items: center; gap: 5px; } .line > select, .line > input[type="text"], .line > .f { flex: 1; width: 0; } .line > .f.s { flex: 0 0 56px; box-sizing: border-box; padding: 0 5px; gap: 3px; } .f.s input { appearance: textfield; } .f.s input::-webkit-inner-spin-button { display: none; } .line > button[aria-label] { flex: 0 0 auto; padding: 6px; } .line > button:not([aria-label]) { flex: 1; }
.icons { display: flex; flex-wrap: wrap; gap: 2px; } .icons button { flex: 1; background: transparent; padding: 5px 0; display: grid; place-items: center; } .icons button.on { background: #7B6EF6; color: #0B0A12; }
.grid { display: grid; grid-template-columns: 1fr 1fr 28px; gap: 5px; } .grid button { padding: 0; }
.f { display: flex; align-items: center; gap: 5px; min-width: 0; padding: 0 7px; border-radius: 7px; background: #1C1A2E; } .f i { font-style: normal; color: #8C89A8; } .f input { width: 100%; min-width: 0; border: 0; background: transparent; color: #E8E6F5; padding: 6px 0; font: inherit; outline: 0; }
input[type="text"], textarea { box-sizing: border-box; border: 0; border-radius: 7px; background: #1C1A2E; color: #E8E6F5; padding: 6px 7px; font: inherit; } input[type="color"] { flex: 0 0 30px; width: 30px; height: 28px; padding: 2px; border: 0; border-radius: 7px; background: #1C1A2E; }
h4 { justify-content: space-between; margin: 6px 0 0; padding-top: 8px; border-top: 1px solid rgba(123,110,246,.14); font-size: 10.5px; letter-spacing: .08em; text-transform: uppercase; color: #9A97B5; } h4 button { background: transparent; font-size: 15px; padding: 0 6px; }
.band { height: 12px; border-radius: 5px; } .palette { display: flex; flex-wrap: wrap; gap: 5px; } .palette button { width: 20px; height: 20px; padding: 0; border-radius: 50%; box-shadow: inset 0 0 0 1px rgba(255,255,255,.18); }
input[type="range"] { appearance: none; width: 110px; min-width: 0; height: 18px; margin: 0; background: transparent; cursor: pointer; } input[type="range"]::-webkit-slider-runnable-track { height: 3px; border-radius: 3px; background: #4A4766; } input[type="range"]::-webkit-slider-thumb { appearance: none; width: 13px; height: 13px; margin-top: -5px; border-radius: 50%; background: #A79EFA; } input[type="range"]:focus-visible { outline: 2px solid #7B6EF6; border-radius: 6px; }
.tune { display: grid; grid-template-columns: 62px minmax(0, 1fr) 30px; align-items: center; gap: 7px; color: #C7C4DE; } .tune input { width: 100%; } .tune b { font-weight: 400; text-align: right; color: #9A97B5; }
.hint { margin: 4px 0; color: #A9A6C6; line-height: 1.5; } pre { margin: 0; padding: 9px; border-radius: 8px; background: #0B0A12; color: #D9D5FF; font: 11px/1.6 "DM Mono", monospace; white-space: pre-wrap; }
.inline { position: absolute; z-index: 3; resize: none; overflow: hidden; margin: 0; padding: 0; border-radius: 0; outline: 2px solid #7B6EF6; background: #fff; color: #1A1830; line-height: 1.2; }
.play { position: absolute; inset: 0; z-index: 5; display: flex; flex-direction: column; background: #0B0A12; } .play header { display: flex; justify-content: space-between; align-items: center; padding: 8px 12px; color: #D9D5FF; }
.screen { flex: 1; min-height: 0; display: flex; justify-content: center; align-items: center; padding: 14px; } .shot { position: relative; max-width: 100%; max-height: 100%; display: flex; } .shot img { max-width: 100%; max-height: 100%; object-fit: contain; }
.spot { position: absolute; padding: 0; background: transparent; border: 2px solid transparent; } .spot:hover, .spot:focus-visible { border-color: #7B6EF6; background: rgba(123,110,246,.2); }
</style>
