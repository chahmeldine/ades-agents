<script setup lang="ts">
// Design à la manière de Penpot / Adobe XD : planches sur un plan libre, barre d'outils flottante,
// règles, et à droite Conception / Prototype / Inspecter. Les calques sont listés par l'explorateur.
import { toBase64, toPdf, toSvg } from "~/proto/export";
import Konva from "konva";
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch, watchEffect } from "vue";

const props = defineProps<{ text: string; ws: any; name: string }>();
const emit = defineEmits<{ change: [content: string] }>();

type Shadow = { color: string; x: number; y: number; blur: number; opacity: number };
type Node = {
  id: string; type: "frame" | "rect" | "ellipse" | "text" | "line" | "image" | "path"; d?: string; view?: number[]; auto?: boolean; name?: string; hidden?: boolean; locked?: boolean;
  x: number; y: number; w: number; h: number; rotation?: number; radius?: number; opacity?: number; blend?: string; ratio?: boolean;
  fill?: string; fillOpacity?: number; stroke?: string; strokeWidth?: number; shadow?: Shadow; blur?: number; points?: number[]; src?: string; link?: string;
  text?: string; fontSize?: number; font?: string; weight?: number; lineHeight?: number; letterSpacing?: number; align?: string; case?: string;
};
const uid = () => Math.random().toString(36).slice(2, 9);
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
const selected = ref(""), tool = ref("select"), zoom = ref(1), spacing = ref(false), dropping = ref(false);
const panel = ref(localStorage.getItem("acrom-panel") !== "0");
watch(panel, (v) => localStorage.setItem("acrom-panel", v ? "1" : "0"));
const tab = ref("design"), editing = ref(false), playing = ref(""), shots = ref<Record<string, string>>({});
const sel = computed(() => doc.value.nodes.find((n) => n.id === selected.value));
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
async function importDesign(bytes: Uint8Array, file: string) {
  try {
    const { readXd, readFigma } = await import("~/proto/xd");
    const g = document.createElement("canvas").getContext("2d")!;
    const r = /\.figacrom$/i.test(file) ? readFigma(new TextDecoder().decode(bytes)) : readXd(bytes, (t, size, font, weight) => { g.font = `${weight} ${size}px "${font}", sans-serif`; return Math.ceil(g.measureText(t).width) + 2; });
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
async function importFiles(files: File[], at?: { x: number; y: number }) {
  const xd = files.filter((f) => DESIGN.test(f.name));
  for (const f of xd) await importDesign(new Uint8Array(await f.arrayBuffer()), f.name);
  if (files.some((f) => /\.fig$/i.test(f.name))) props.ws.toast("Un .fig ne s'ouvre pas ici : exporte-le avec le module Figma « Exporter vers ADÈS »");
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
let clip = "";
function paste(e: ClipboardEvent) {
  const files = [...(e.clipboardData?.files ?? [])];
  if (files.length && !(e.target as HTMLElement).matches("input, textarea, [contenteditable]")) { e.preventDefault(); importFiles(files.map((f) => new File([f], `collage-${Date.now()}.png`, { type: f.type }))); }
  else if (clip && !(e.target as HTMLElement).matches("input, textarea, [contenteditable]")) { e.preventDefault(); const n = JSON.parse(clip); add({ ...n, id: uid(), x: n.x + 20, y: n.y + 20 }); clip = JSON.stringify({ ...n, x: n.x + 20, y: n.y + 20 }); }
}
watch(() => props.ws.placing.length, () => { while (props.ws.placing.length) place(props.ws.placing.shift()); });

// ---- dessin
const rgba = (hex: string, a = 1) => (/^#[0-9a-f]{6}$/i.test(hex) ? `rgba(${[1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)).join(",")},${a})` : hex);
const paint = (n: Node, fallback?: string) => { const c = n.fill ?? fallback; return c && c !== "none" ? rgba(c, n.fillOpacity ?? 1) : "rgba(0,0,0,0.001)"; };
const cased = (n: Node) => { const t = n.text ?? ""; return n.case === "upper" ? t.toUpperCase() : n.case === "lower" ? t.toLowerCase() : n.case === "title" ? t.replace(/(^|\s)\p{L}/gu, (c) => c.toUpperCase()) : t; };
function shape(n: Node): Konva.Shape {
  const sh = n.shadow;
  const common: any = {
    id: n.id, x: n.x, y: n.y, rotation: n.rotation ?? 0, opacity: n.opacity ?? 1, globalCompositeOperation: n.blend || "source-over",
    draggable: tool.value === "select" && !spacing.value && !n.locked, stroke: n.stroke, strokeWidth: n.stroke ? n.strokeWidth ?? 1 : 0,
    ...(sh ? { shadowColor: sh.color, shadowOffsetX: sh.x, shadowOffsetY: sh.y, shadowBlur: sh.blur, shadowOpacity: sh.opacity } : {}),
  };
  let s: Konva.Shape;
  if (n.type === "ellipse") s = new Konva.Ellipse({ ...common, radiusX: n.w / 2, radiusY: n.h / 2, offsetX: -n.w / 2, offsetY: -n.h / 2, fill: paint(n) });
  else if (n.type === "path") s = new Konva.Path({ ...common, data: n.d, offsetX: n.view![0], offsetY: n.view![1], scaleX: n.w / n.view![2]!, scaleY: n.h / n.view![3]!, strokeScaleEnabled: false, fill: paint(n) });
  else if (n.type === "text") s = new Konva.Text({ ...common, ...(n.auto ? {} : { width: n.w }), text: cased(n), fontSize: n.fontSize ?? 14, fontFamily: n.font ?? "DM Sans", fontStyle: String(n.weight ?? 400), lineHeight: n.lineHeight ?? 1.2, letterSpacing: n.letterSpacing ?? 0, align: n.align ?? "left", fill: paint(n, "#1A1830") });
  else if (n.type === "line") s = new Konva.Line({ ...common, points: n.points ?? [0, 0, n.w, n.h], stroke: n.stroke ?? "#1A1830", strokeWidth: n.strokeWidth ?? 2, lineCap: "round", lineJoin: "round", hitStrokeWidth: 14, tension: (n.points?.length ?? 0) > 4 ? 0.4 : 0 });
  else if (n.type === "image") s = new Konva.Image({ ...common, width: n.w, height: n.h, image: image(n.src!), cornerRadius: n.radius ?? 0 });
  else s = new Konva.Rect({ ...common, width: n.w, height: n.h, fill: paint(n, n.type === "frame" ? "#ffffff" : undefined), cornerRadius: n.radius ?? 0 });
  if (n.blur) { s.cache(); s.filters([Konva.Filters.Blur]); (s as any).blurRadius(n.blur); }
  return s;
}
function draw() {
  if (!stage) return;
  layer.destroyChildren();
  const list = doc.value.nodes.filter((n) => !n.hidden);
  // Les planches d'abord : leur contenu reste au-dessus.
  for (const n of [...list.filter((n) => n.type === "frame"), ...list.filter((n) => n.type !== "frame")]) {
    if (n.type === "frame") layer.add(new Konva.Text({ name: "hint", x: n.x, y: n.y - 18 / zoom.value, text: label(n), fontSize: 12 / zoom.value, fontFamily: "DM Sans", fill: n.id === selected.value ? "#7B6EF6" : "#8C8E98", listening: false }));
    const s = shape(n);
    let carried: { node: Node; shape: any; x: number; y: number }[] = [];
    s.on("mousedown", (e) => { if (tool.value === "select" && !spacing.value && e.evt.button === 0) { selected.value = n.id; attach(); rulers(); } });
    s.on("dblclick", () => { if (n.type === "text") edit(); else if (ROUNDED.includes(n.type) && !n.locked) { rounding = n.id; attach(); } });
    // Déplacer une planche emporte ce qu'elle contient.
    let copying = false;
    s.on("dragstart", (e) => { copying = !!(e.evt?.ctrlKey || e.evt?.metaKey || e.evt?.altKey); carried = n.type === "frame" ? doc.value.nodes.filter((c) => inFrame(c, n)).map((c) => ({ node: c, shape: layer.findOne(`#${c.id}`), x: c.x, y: c.y })) : []; });
    s.on("dragmove", () => { for (const c of carried) c.shape?.position({ x: c.x + s.x() - n.x, y: c.y + s.y() - n.y }); mark(); });
    s.on("dragend", () => {
      const dx = Math.round(s.x()) - n.x, dy = Math.round(s.y()) - n.y;
      // Ctrl ou Alt + glisser : l'original reste en place, la copie va là où on lâche (comme dans Adobe XD).
      if (copying && (dx || dy)) {
        const copies = [n, ...carried.map((c) => c.node)].map((c) => ({ ...JSON.parse(JSON.stringify(c)), id: uid(), x: c.x + dx, y: c.y + dy }) as Node);
        if (n.type === "frame") copies[0]!.name = boardName();
        doc.value.nodes.push(...copies);
        selected.value = copies[0]!.id;
        return commit();
      }
      for (const c of carried) { c.node.x = c.x + dx; c.node.y = c.y + dy; }
      n.x += dx; n.y += dy; commit();
    });
    s.on("transformend", () => {
      const sx = n.type === "path" ? s.scaleX() / (n.w / n.view![2]!) : s.scaleX(), sy = n.type === "path" ? s.scaleY() / (n.h / n.view![3]!) : s.scaleY();
      n.x = Math.round(s.x()); n.y = Math.round(s.y()); n.rotation = Math.round(s.rotation());
      if (n.type === "line") n.points = (n.points ?? [0, 0, n.w, n.h]).map((p, i) => p * (i % 2 ? sy : sx));
      n.w = Math.max(1, Math.round(n.w * sx)); n.h = Math.max(1, Math.round(n.h * sy));
      commit();
    });
    layer.add(s);
  }
  tr = new Konva.Transformer({ rotateEnabled: true, borderStroke: "#7B6EF6", anchorStroke: "#7B6EF6", anchorFill: "#fff", anchorSize: 8, anchorCornerRadius: 4 });
  badge = new Konva.Label({ name: "hint", listening: false });
  badge.add(new Konva.Tag({ fill: "#7B6EF6", cornerRadius: 3 }), new Konva.Text({ padding: 4, fontSize: 11, fontFamily: "DM Sans", fill: "#fff" }));
  layer.add(tr, badge);
  attach(); rulers();
}
/** Étiquette de dimensions sous la sélection. */
function mark() {
  const s = selected.value ? layer.findOne(`#${selected.value}`) : null, n = sel.value;
  if (!badge) return;
  badge.visible(!!s && !!n);
  if (!s || !n) return;
  const r = s.getClientRect({ relativeTo: layer });
  (badge.getChildren()[1] as Konva.Text).text(`${Math.round(n.w)} × ${Math.round(n.h)}`);
  badge.scale({ x: 1 / zoom.value, y: 1 / zoom.value });
  badge.position({ x: r.x + r.width / 2 - badge.width() / 2 / zoom.value, y: r.y + r.height + 8 / zoom.value });
}
function attach() {
  const s = selected.value ? layer.findOne(`#${selected.value}`) : null;
  tr?.nodes(s && !sel.value?.locked ? [s as Konva.Node] : []);
  corners();
  mark();
  layer.batchDraw();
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
function wheel(e: any) {
  e.evt.preventDefault();
  const { deltaX, deltaY, deltaMode, shiftKey, ctrlKey, metaKey } = e.evt, step = deltaMode === 1 ? 33 : 1;
  // La molette zoome sur le pointeur. Maj + molette (ou un balayage horizontal) déplace la vue.
  if (!ctrlKey && !metaKey && (shiftKey || Math.abs(deltaX) > Math.abs(deltaY))) { stage.position({ x: stage.x() - (deltaX || deltaY) * step, y: stage.y() - (shiftKey && deltaX ? deltaY * step : 0) }); rulers(); }
  else setZoom(zoom.value * Math.exp(-Math.max(-300, Math.min(300, deltaY * step)) * (ctrlKey ? 0.006 : 0.002)), stage.getPointerPosition()!);
}

const point = () => { const p = stage.getRelativePointerPosition()!; return { x: Math.round(p.x), y: Math.round(p.y) }; };
let drawing: { node: Node; shape: any; x: number; y: number } | null = null, pan: { x: number; y: number } | null = null;
function down(e: any) {
  editing.value = false;
  if (panning() || e.evt.button === 1) { e.evt.preventDefault(); pan = { x: e.evt.clientX - stage.x(), y: e.evt.clientY - stage.y() }; return; }
  if (tool.value === "select") { if (e.target === stage) { selected.value = ""; attach(); rulers(); } return; }
  const p = point();
  if (tool.value === "text") { add({ type: "text", ...p, w: 160, h: 20, text: "Texte", fontSize: 14, fill: "#1A1830" }); return void nextTick(edit); }
  const type = (tool.value === "pen" ? "line" : tool.value) as Node["type"];
  const node: Node = { id: uid(), type, ...p, w: 1, h: 1, ...(type === "line" ? { points: [0, 0], stroke: "#1A1830", strokeWidth: 2 } : type === "frame" ? { name: boardName(), fill: "#ffffff" } : { fill: "#B1B2B5" }) };
  const s = shape(node);
  layer.add(s);
  drawing = { node, shape: s, ...p };
}
function moveTo(e: any) {
  if (pan) { stage.position({ x: e.evt.clientX - pan.x, y: e.evt.clientY - pan.y }); return rulers(); }
  if (!drawing) return;
  const p = point(), { node, shape: s } = drawing, dx = p.x - drawing.x, dy = p.y - drawing.y;
  if (tool.value === "pen") node.points!.push(dx, dy);
  else if (node.type === "line") node.points = [0, 0, dx, dy];
  else { node.x = Math.min(p.x, drawing.x); node.y = Math.min(p.y, drawing.y); }
  node.w = Math.max(1, Math.abs(dx)); node.h = Math.max(1, Math.abs(dy));
  if (node.type === "line") s.points(node.points);
  else if (node.type === "ellipse") s.setAttrs({ x: node.x, y: node.y, radiusX: node.w / 2, radiusY: node.h / 2, offsetX: -node.w / 2, offsetY: -node.h / 2 });
  else s.setAttrs({ x: node.x, y: node.y, width: node.w, height: node.h });
  layer.batchDraw();
}
function up() {
  pan = null;
  if (!drawing) return;
  const { node } = drawing;
  drawing = null;
  if (node.w < 4 && node.h < 4) { if (node.type === "line") return draw(); node.w = node.type === "frame" ? 390 : 120; node.h = node.type === "frame" ? 844 : 80; }
  doc.value.nodes.push(node);
  selected.value = node.id; tool.value = "select";
  commit();
}

// ---- actions
const remove = (id = selected.value) => { doc.value.nodes = doc.value.nodes.filter((n) => n.id !== id); if (id === selected.value) selected.value = ""; commit(); draw(); };
const duplicate = () => sel.value && add({ ...JSON.parse(JSON.stringify(sel.value)), id: uid(), x: sel.value.x + 20, y: sel.value.y + 20 });
function order(step: number) {
  const a = doc.value.nodes, i = a.findIndex((n) => n.id === selected.value), j = i + step;
  if (i < 0 || j < 0 || j >= a.length) return;
  [a[i], a[j]] = [a[j]!, a[i]!];
  commit();
}
function set(key: keyof Node, value: any) { if (sel.value) { (sel.value as any)[key] = value; commit(); } }
function size(key: "w" | "h", v: number) {
  const n = sel.value!;
  if (key === "w") n.auto = false;
  const next = Math.max(1, v), k = next / (n[key] || 1);
  if (n.ratio) { n.w = Math.round(n.w * k); n.h = Math.round(n.h * k); }
  n[key] = next;
  commit();
}
/** Aligne sur la planche qui contient l'élément. */
function align(axis: "x" | "y", at: number) {
  const n = sel.value, f = n && parentOf(n);
  if (!n || !f) return;
  n[axis] = Math.round(f[axis] + (axis === "x" ? f.w - n.w : f.h - n.h) * at);
  commit();
}
const toggle = (key: "hidden" | "locked" | "ratio") => { if (sel.value) { sel.value[key] = !sel.value[key]; commit(); } };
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
function dataUrl(src: string) {
  const img = image(src);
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
  else if (n.fill && n.fill !== "none") out.push(`background: ${rgba(n.fill, n.fillOpacity ?? 1)};`);
  if (n.type === "ellipse") out.push("border-radius: 50%;"); else if (n.radius) out.push(`border-radius: ${n.radius}px;`);
  if (n.stroke) out.push(`border: ${n.strokeWidth ?? 1}px solid ${n.stroke};`);
  if (n.shadow) out.push(`box-shadow: ${n.shadow.x}px ${n.shadow.y}px ${n.shadow.blur}px ${rgba(n.shadow.color, n.shadow.opacity)};`);
  if (n.blur) out.push(`filter: blur(${n.blur}px);`);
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
  props.ws.canvas = { path: props.name, selected: selected.value, layers: ordered.map(({ n, depth }) => ({ id: n.id, type: n.type, depth, label: label(n)!, hidden: n.hidden, src: n.src })), pick, remove };
});
onBeforeUnmount(() => { if (props.ws.canvas?.path === props.name) props.ws.canvas = null; });
watch(selected, () => { editing.value = false; });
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
  if (e.key === "Escape") { playing.value = ""; return; }
  if (e.code === "Space") { e.preventDefault(); if (!spacing.value) { spacing.value = true; draw(); } return; }
  if ((e.key === "Delete" || e.key === "Backspace") && sel.value) { e.preventDefault(); remove(); }
  if (e.ctrlKey || e.metaKey) {
    if (e.key === "z") { e.preventDefault(); travel(past, future); }
    if (e.key === "y") { e.preventDefault(); travel(future, past); }
    if (e.key === "d") { e.preventDefault(); duplicate(); }
    if (e.key === "c" && sel.value) clip = JSON.stringify(sel.value);
    return;
  }
  const t = TOOLS.find((x) => x[3] === e.key.toLowerCase()); if (t) pickTool(t[0]);
}
const keyUp = (e: KeyboardEvent) => { if (e.code === "Space") { spacing.value = false; draw(); } };
function pickTool(t: string) { if (t === "picture") return props.ws.pickFiles((f: File[]) => importFiles(f)); tool.value = t; if (t !== "select") selected.value = ""; draw(); }

onMounted(async () => {
  await nextTick();
  stage = new Konva.Stage({ container: host.value!, width: host.value!.clientWidth, height: host.value!.clientHeight });
  layer = new Konva.Layer();
  stage.add(layer);
  stage.on("mousedown", down); stage.on("mousemove", moveTo); stage.on("mouseup", up); stage.on("wheel", wheel);
  window.addEventListener("keydown", key); window.addEventListener("keyup", keyUp); window.addEventListener("paste", paste); window.addEventListener("mouseup", up);
  let first = true;
  observer = new ResizeObserver(() => { if (!host.value?.clientWidth) return; stage.size({ width: host.value.clientWidth, height: host.value.clientHeight }); if (first) { first = false; show(); reveal(); gathering = setTimeout(gatherImages, 300); } else rulers(); });
  observer.observe(host.value!);
  while (props.ws.placing.length) place(props.ws.placing.shift());
});
onBeforeUnmount(() => { window.removeEventListener("keydown", key); window.removeEventListener("keyup", keyUp); window.removeEventListener("paste", paste); window.removeEventListener("mouseup", up); observer?.disconnect(); stage?.destroy(); });

const TOOLS = [
  ["select", "Sélection", "M5 3l14 8-6 2-3 6z", "v"], ["frame", "Planche", "M8 3v18M16 3v18M3 8h18M3 16h18", "b"], ["rect", "Rectangle", "M4 5h16v14H4z", "r"], ["ellipse", "Ellipse", "M12 4a8 8 0 1 0 .1 0z", "o"],
  ["text", "Texte", "M5 6V4h14v2M12 4v16M9 20h6", "t"], ["picture", "Image", "M4 4h16v16H4zM4 16l5-5 4 4 3-3 4 4M15 8h.01", "k"], ["pen", "Courbe", "M4 18c4-14 10 2 16-12", "p"], ["line", "Trait", "M5 19L19 5", "l"], ["hand", "Main", "M8 13V6a1.500 1.500 0 013 0v5V4.500a1.500 1.500 0 013 0V11V6a1.500 1.500 0 013 0v8c0 4-2.500 7-6 7-3 0-4-1.500-7-6 0-2 2-2 3-1z", "h"],
] as const;
const FONTS = ["DM Sans", "Syne", "DM Mono", "Arial", "Georgia", "Times New Roman", "Courier New", "Verdana"];
const BLENDS = [["source-over", "Normal"], ["multiply", "Produit"], ["screen", "Écran"], ["overlay", "Incrustation"], ["darken", "Obscurcir"], ["lighten", "Éclaircir"], ["difference", "Différence"]] as const;
const ALIGN = [["x", 0, "Aligner à gauche", "M4 3v18M8 8h10v8H8z"], ["x", 0.5, "Centrer horizontalement", "M12 3v18M6 9h12v6H6z"], ["x", 1, "Aligner à droite", "M20 3v18M6 8h10v8H6z"], ["y", 0, "Aligner en haut", "M3 4h18M8 8h8v10H8z"], ["y", 0.5, "Centrer verticalement", "M3 12h18M9 6h6v12H9z"], ["y", 1, "Aligner en bas", "M3 20h18M8 6h8v10H8z"]] as const;
const newShadow = (): Shadow => ({ color: "#000000", x: 4, y: 4, blur: 8, opacity: 0.25 });
const shadow = (k: keyof Shadow, v: any) => set("shadow", { ...sel.value!.shadow!, [k]: v });
const hex = (c?: string) => (/^#[0-9a-f]{6}$/i.test(c ?? "") ? c! : "#000000");
const val = (e: Event) => (e.target as HTMLInputElement).value;
const num = (e: Event) => Number(val(e)) || 0;
</script>
<template>
  <div class="design">
    <div class="area">
      <div class="corner"></div>
      <canvas ref="top" class="ruler h"></canvas>
      <canvas ref="left" class="ruler v"></canvas>
      <div ref="host" :class="['plane', { hand: tool === 'hand' || spacing, dropping }]" @dragover.prevent="dropping = true" @dragleave="dropping = false" @drop.prevent="drop"></div>
      <div class="float tools" role="toolbar" aria-label="Outils">
        <button v-for="[id, title, d, k] in TOOLS" :key="id" type="button" :title="`${title} (${k.toUpperCase()})`" :aria-label="title" :aria-pressed="tool === id" :class="{ on: tool === id }" @click="pickTool(id)"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path :d="d" /></svg></button>
        <span class="sep" aria-hidden="true"></span>
        <button type="button" title="Ajouter une planche à ce plan" aria-label="Ajouter une planche" @click="addBoard"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M14 4H4v16h16V10M18 2v6M15 5h6" /></svg></button>
        <button type="button" title="Nouvel espace de travail : un dossier avec son propre plan" aria-label="Nouvel espace de travail" @click="ws.newSpace?.()"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7a2 2 0 012-2h4l2 2h8a2 2 0 012 2v8a2 2 0 01-2 2H5a2 2 0 01-2-2zM12 10v6M9 13h6" /></svg></button>
        <button type="button" title="Importer un fichier Adobe XD (.xd) ou un export Figma (.figacrom)" aria-label="Importer un fichier XD ou Figma" @click="ws.pickFiles((f: File[]) => importFiles(f))"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 4v11M7 10l5 5 5-5M5 20h14" /></svg></button>
      </div>
      <div v-if="sel" class="float add">
        <select aria-label="Format d’export" title="Format d’export" v-model="kind"><option v-for="f in EXPORTS" :key="f" :value="f">{{ f.toUpperCase() }}</option></select><button type="button" class="main" title="Exporter la sélection" @click="exportImage">Exporter</button>
      </div>
      <div class="float history">
        <button type="button" title="Annuler" aria-label="Annuler" @click="travel(past, future)">↶</button><button type="button" title="Rétablir" aria-label="Rétablir" @click="travel(future, past)">↷</button><button type="button" title="Tout voir" @click="fit">⤢</button>
      </div>
      <textarea v-if="editorBox" ref="editor" class="inline" aria-label="Texte sur le plan" :style="editorBox" :value="sel?.text" @input="set('text', val($event))" @blur="editing = false" @keydown.esc="editing = false"></textarea>
    </div>

    <button v-if="!panel" type="button" class="reopen" title="Afficher le panneau" aria-label="Afficher le panneau" @click="panel = true">‹</button>
    <aside v-show="panel" aria-label="Propriétés">
      <div class="head">
        <button type="button" aria-label="Zoom arrière" @click="setZoom(zoom / 1.2)">−</button><span>{{ Math.round(zoom * 100) }} %</span><button type="button" aria-label="Zoom avant" @click="setZoom(zoom * 1.2)">+</button>
        <span class="grow"></span><button type="button" title="Masquer le panneau" aria-label="Masquer le panneau" @click="panel = false">›</button><button type="button" title="Lancer le prototype" aria-label="Lancer le prototype" @click="play">▷</button>
      </div>
      <div class="tabs" role="tablist"><button v-for="[id, t] in [['design', 'Conception'], ['proto', 'Prototype'], ['inspect', 'Inspecter']]" :key="id" type="button" role="tab" :aria-selected="tab === id" :class="{ on: tab === id }" @click="tab = id!">{{ t }}</button></div>

      <p v-if="!sel" class="hint">Sélectionne un élément ou une planche. Dessine une planche avec « B ».</p>

      <template v-else-if="tab === 'design'">
        <div class="icons"><button v-for="[axis, at, title, d] in ALIGN" :key="title" type="button" :title="title" :aria-label="title" :disabled="!parentOf(sel)" @click="align(axis, at)"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path :d="d" /></svg></button></div>
        <div class="line">
          <select aria-label="Mode de fusion" :value="sel.blend ?? 'source-over'" @change="set('blend', val($event))"><option v-for="[v, t] in BLENDS" :key="v" :value="v">{{ t }}</option></select>
          <label class="f s"><i>%</i><input type="number" min="0" max="100" aria-label="Opacité" :value="Math.round((sel.opacity ?? 1) * 100)" @change="set('opacity', num($event) / 100)" /></label>
          <button type="button" :aria-label="sel.hidden ? 'Afficher' : 'Masquer'" :title="sel.hidden ? 'Afficher' : 'Masquer'" @click="toggle('hidden')">{{ sel.hidden ? "◌" : "◉" }}</button>
          <button type="button" :aria-pressed="!!sel.locked" :class="{ on: sel.locked }" title="Verrouiller" aria-label="Verrouiller" @click="toggle('locked')">🔒</button>
        </div>
        <div v-if="sel.type === 'frame'" class="line">
          <select aria-label="Tailles prédéfinies" @change="format"><option value="">Tailles prédéfinies</option><option v-for="(f, i) in FORMATS" :key="f[0]" :value="i">{{ f[0] }} · {{ f[1] }}×{{ f[2] }}</option></select>
          <button type="button" aria-label="Portrait" title="Portrait" @click="orient(true)">▯</button><button type="button" aria-label="Paysage" title="Paysage" @click="orient(false)">▭</button>
        </div>
        <div class="grid">
          <label class="f"><i>W</i><input type="number" :value="Math.round(sel.w)" @change="size('w', num($event))" /></label><label class="f"><i>H</i><input type="number" :value="Math.round(sel.h)" @change="size('h', num($event))" /></label>
          <button type="button" :aria-pressed="!!sel.ratio" :class="{ on: sel.ratio }" title="Garder les proportions" aria-label="Garder les proportions" @click="toggle('ratio')">⛓</button>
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
          <div v-if="sel.fill !== 'none'" class="line"><input type="color" aria-label="Couleur" :value="hex(sel.fill ?? (sel.type === 'frame' ? '#ffffff' : '#1a1830'))" @change="set('fill', val($event))" /><input type="text" aria-label="Code couleur" :value="(sel.fill ?? (sel.type === 'frame' ? '#ffffff' : '#1A1830')).replace('#', '')" @change="set('fill', '#' + val($event).replace('#', ''))" /><label class="f s"><i>%</i><input type="number" min="0" max="100" aria-label="Opacité du remplissage" :value="Math.round((sel.fillOpacity ?? 1) * 100)" @change="set('fillOpacity', num($event) / 100)" /></label></div>
        </template>

        <h4>Contour <button type="button" :aria-label="sel.stroke ? 'Retirer le contour' : 'Ajouter un contour'" @click="set('stroke', sel.stroke ? undefined : '#000000')">{{ sel.stroke ? "−" : "+" }}</button></h4>
        <div v-if="sel.stroke" class="line"><input type="color" aria-label="Couleur du contour" :value="hex(sel.stroke)" @change="set('stroke', val($event))" /><label class="f"><i>px</i><input type="number" aria-label="Épaisseur" :value="sel.strokeWidth ?? 1" @change="set('strokeWidth', num($event))" /></label></div>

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

        <h4>Exporter</h4>
        <div class="line"><select aria-label="Échelle" v-model.number="scale"><option :value="1">1×</option><option :value="2">2×</option><option :value="3">3×</option></select><select aria-label="Format" v-model="kind"><option v-for="f in EXPORTS" :key="f" :value="f">{{ f.toUpperCase() }}</option></select><button type="button" class="main" @click="exportImage">Exporter</button></div>

        <h4>Calque</h4>
        <div class="line"><button type="button" @click="order(1)">Monter</button><button type="button" @click="order(-1)">Descendre</button></div>
        <div class="line"><button type="button" @click="duplicate">Dupliquer</button><button type="button" @click="remove()">Supprimer</button></div>
      </template>

      <template v-else-if="tab === 'proto'">
        <template v-if="sel.type !== 'frame'">
          <h4>Au clic</h4>
          <select aria-label="Aller à la planche" :value="sel.link ?? ''" @change="set('link', val($event) || undefined)"><option value="">Aucune action</option><option v-for="f in frames" :key="f.id" :value="f.id">Aller à « {{ label(f) }} »</option></select>
        </template>
        <p v-else class="hint">Sélectionne un élément dans la planche, puis choisis la planche qu'il ouvre au clic.</p>
        <button type="button" class="main" @click="play">▷ Lancer le prototype</button>
      </template>

      <template v-else>
        <h4>{{ label(sel) }}</h4>
        <pre>{{ css }}</pre>
        <button type="button" @click="copy">Copier le CSS</button>
      </template>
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
.plane { grid-column: 2; grid-row: 2; min-width: 0; min-height: 0; overflow: hidden; background-color: #0B0A12; background-image: radial-gradient(rgba(123,110,246,0.22) 1px, transparent 1px); background-size: 24px 24px; } .plane.hand { cursor: grab; } .plane.dropping { outline: 2px dashed #7B6EF6; outline-offset: -6px; }
.float { position: absolute; display: flex; flex-wrap: wrap; justify-content: center; gap: 2px; padding: 5px; border-radius: 10px; background: #151423; box-shadow: 0 6px 20px rgba(0,0,0,.35); }
.tools { top: 28px; left: 26px; flex-direction: column; flex-wrap: nowrap; max-height: calc(100% - 90px); overflow-y: auto; } .history { left: 26px; bottom: 10px; } .add { right: 10px; bottom: 10px; }
.float.tools button { flex: 0 0 30px; } .sep { flex: 0 0 1px; margin: 3px 5px; align-self: stretch; background: #252238; }
.float.add button { width: auto; padding: 0 10px; background: #1C1A2E; }
.float.add button.main { background: #7B6EF6; color: #0B0A12; font-weight: 700; }
.reopen { position: absolute; top: 8px; right: 8px; z-index: 2; width: 30px; height: 30px; background: #151423; box-shadow: 0 6px 20px rgba(0,0,0,.35); }
.float button { width: 30px; height: 30px; display: grid; place-items: center; padding: 0; background: transparent; }
button, select { border: 0; border-radius: 7px; background: #1C1A2E; color: #E8E6F5; padding: 6px 8px; cursor: pointer; font-family: inherit; font-size: 12px; min-width: 0; } button:disabled { opacity: .35; cursor: default; }
.float button.on, button.on, button.main { background: #7B6EF6; color: #0B0A12; }
aside { flex: 0 0 234px; box-sizing: border-box; overflow-y: auto; padding: 8px 10px 14px; background: #100F1A; border-left: 1px solid rgba(123,110,246,.16); display: flex; flex-direction: column; gap: 7px; }
aside > * { flex-shrink: 0; }
.head, .line, h4 { display: flex; align-items: center; gap: 5px; } .grow { flex: 1; } .line > select, .line > input[type="text"], .line > .f { flex: 1; width: 0; } .line > .f.s { flex: 0 0 56px; } .line > button[aria-label] { flex: 0 0 auto; padding: 6px; } .line > button:not([aria-label]) { flex: 1; }
.tabs { display: flex; padding: 3px; border-radius: 9px; background: #0B0A12; } .tabs button { flex: 1; background: transparent; padding: 6px 2px; } .tabs button.on { background: #1C1A2E; color: #D9D5FF; font-weight: 600; }
.icons { display: flex; flex-wrap: wrap; gap: 2px; } .icons button { flex: 1; background: transparent; padding: 5px 0; display: grid; place-items: center; } .icons button.on { background: #7B6EF6; color: #0B0A12; }
.grid { display: grid; grid-template-columns: 1fr 1fr 28px; gap: 5px; } .grid button { padding: 0; }
.f { display: flex; align-items: center; gap: 5px; min-width: 0; padding: 0 7px; border-radius: 7px; background: #1C1A2E; } .f i { font-style: normal; color: #8C89A8; } .f input { width: 100%; min-width: 0; border: 0; background: transparent; color: #E8E6F5; padding: 6px 0; font: inherit; outline: 0; }
input[type="text"], textarea { box-sizing: border-box; border: 0; border-radius: 7px; background: #1C1A2E; color: #E8E6F5; padding: 6px 7px; font: inherit; } input[type="color"] { flex: 0 0 30px; width: 30px; height: 28px; padding: 2px; border: 0; border-radius: 7px; background: #1C1A2E; }
h4 { justify-content: space-between; margin: 6px 0 0; padding-top: 8px; border-top: 1px solid rgba(123,110,246,.14); font-size: 10.5px; letter-spacing: .08em; text-transform: uppercase; color: #9A97B5; } h4 button { background: transparent; font-size: 15px; padding: 0 6px; }
.hint { margin: 4px 0; color: #A9A6C6; line-height: 1.5; } pre { margin: 0; padding: 9px; border-radius: 8px; background: #0B0A12; color: #D9D5FF; font: 11px/1.6 "DM Mono", monospace; white-space: pre-wrap; }
.inline { position: absolute; z-index: 3; resize: none; overflow: hidden; margin: 0; padding: 0; border-radius: 0; outline: 2px solid #7B6EF6; background: #fff; color: #1A1830; line-height: 1.2; }
.play { position: absolute; inset: 0; z-index: 5; display: flex; flex-direction: column; background: #0B0A12; } .play header { display: flex; justify-content: space-between; align-items: center; padding: 8px 12px; color: #D9D5FF; }
.screen { flex: 1; min-height: 0; display: flex; justify-content: center; align-items: center; padding: 14px; } .shot { position: relative; max-width: 100%; max-height: 100%; display: flex; } .shot img { max-width: 100%; max-height: 100%; object-fit: contain; }
.spot { position: absolute; padding: 0; background: transparent; border: 2px solid transparent; } .spot:hover, .spot:focus-visible { border-color: #7B6EF6; background: rgba(123,110,246,.2); }
</style>
