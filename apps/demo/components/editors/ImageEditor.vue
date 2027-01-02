<script setup lang="ts">
// Retouche d'une image : réglages (toute l'image ou une zone), ambiances, rotation, retournement et recadrage.
// L'original n'est jamais modifié : on enregistre une copie à côté. Un fichier Photoshop s'ouvre avec ses calques (ag-psd).
import type { Layer } from "ag-psd";
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, watch } from "vue";
import Ico from "./Ico.vue";
import Slide from "./Slide.vue";
import { LOOKS, NEUTRAL, autoTune, blend, cropBox, develop, isNeutral, mirrored, sharpen, turned, upended, type Spot, type Tune } from "./image";
const props = defineProps<{ ws: any; path: string }>();
const board = ref<HTMLCanvasElement | null>(null), note = ref("Ouverture…");
type Box = { x: number; y: number; w: number; h: number };
const box = ref<Box | null>(null);
type Sheet = { name: string; canvas: HTMLCanvasElement; left: number; top: number; opacity: number; mode?: string; hidden: boolean };
// « flat » : l'image finale enregistrée par Photoshop, exacte ; elle sert tant qu'aucun calque n'est masqué ou montré.
type Shot = { width: number; height: number; sheets: Sheet[]; flat: HTMLCanvasElement | null };
const layered = computed(() => /\.psd$/i.test(props.path));
const shot = shallowRef<Shot | null>(null), partial = ref(false), changed = ref(false);
// Les réglages restent à part de l'image : chacun se reprend ou se remet à zéro à tout moment. Une zone a les siens.
type Zone = Spot & { tune: Tune };
const tune = ref<Tune>({ ...NEUTRAL }), zones = ref<Zone[]>([]), zone = ref(-1);
type Step = { shot: Shot; tune: Tune; zones: Zone[] };
const past = shallowRef<Step[]>([]), next = shallowRef<Step[]>([]);
const tab = ref<"adjust" | "looks">("adjust"), mode = ref<"all" | "zone" | "crop">("all"), before = ref(false), ratio = ref(0);
const now = computed(() => (mode.value === "zone" && zones.value[zone.value]?.tune) || tune.value);
let from: { x: number; y: number } | null = null;

const GROUPS: [string, string, [keyof Tune, string, number][]][] = [
  ["Balance des blancs", "drop", [["temperature", "Température", -100], ["tint", "Teinte", -100]]],
  ["Lumière", "bulb", [["brightness", "Luminosité", -100], ["contrast", "Contraste", -100], ["highlights", "Tons clairs", -100], ["shadows", "Ombres", -100], ["whites", "Blancs", -100], ["blacks", "Noirs", -100]]],
  ["Couleur", "look", [["saturation", "Saturation", -100], ["vibrance", "Éclat", -100]]],
  ["Texture", "texture", [["sharpness", "Netteté", 0], ["blur", "Flou", 0], ["grain", "Grain", 0], ["vignette", "Vignettage", -100]]],
];
const RATIOS: [string, number][] = [["Libre", 0], ["1:1", 1], ["4:5", 4 / 5], ["3:2", 3 / 2], ["16:9", 16 / 9], ["9:16", 9 / 16]];

const canvas = (w: number, h: number) => { const c = document.createElement("canvas"); c.width = Math.max(1, Math.round(w)); c.height = Math.max(1, Math.round(h)); return c; };
const pen = (c: HTMLCanvasElement) => c.getContext("2d", { willReadFrequently: true })!;
/** Applique des réglages à une image posée en « at » dans une vue ; `big` : sa taille par rapport à l'image d'origine. */
function grade(c: HTMLCanvasElement, t: Tune, at: { left: number; top: number; width: number; height: number }, big = 1) {
  if (isNeutral(t)) return c;
  const out = canvas(c.width, c.height), g = pen(out), size = (Math.max(at.width, at.height) / big / 1000) * big;
  if (t.blur) g.filter = `blur(${(t.blur / 100) * 14 * size}px)`;
  g.drawImage(c, 0, 0);
  g.filter = "none";
  const px = g.getImageData(0, 0, out.width, out.height);
  if (t.sharpness) { const soft = canvas(c.width, c.height), q = pen(soft); q.filter = `blur(${Math.max(0.6, 1.4 * size)}px)`; q.drawImage(out, 0, 0); sharpen(px.data, q.getImageData(0, 0, soft.width, soft.height).data, t.sharpness); }
  develop(px.data, out.width, out.height, t, at);
  g.putImageData(px, 0, 0);
  return out;
}
/** L'image entière puis ses zones, avec des bords fondus. `c` est posée en « left, top » de l'image, à l'échelle `big`. */
function finish(c: HTMLCanvasElement, left = 0, top = 0, big = 1) {
  const s = shot.value!, view = { left: left * big, top: top * big, width: s.width * big, height: s.height * big };
  let out = grade(c, tune.value, view, big);
  for (const z of zones.value) {
    if (isNeutral(z.tune)) continue;
    const top2 = grade(out, z.tune, view, big), g = pen(top2), edge = Math.max(2, Math.min(z.w, z.h) * 0.06 * big), mask = canvas(c.width, c.height), m = pen(mask);
    m.filter = `blur(${edge}px)`;
    m.fillRect((z.left - left) * big + edge, (z.top - top) * big + edge, z.w * big - edge * 2, z.h * big - edge * 2);
    g.globalCompositeOperation = "destination-in"; g.drawImage(mask, 0, 0);
    const sum = canvas(c.width, c.height), q = pen(sum); q.drawImage(out, 0, 0); q.drawImage(top2, 0, 0); out = sum;
  }
  return out;
}
function mixed(big = 1) {
  const s = shot.value!, mix = canvas(s.width * big, s.height * big), m = pen(mix);
  if (s.flat) m.drawImage(s.flat, 0, 0, mix.width, mix.height);
  else for (const l of s.sheets) {
    if (l.hidden) continue;
    m.globalAlpha = l.opacity;
    m.globalCompositeOperation = blend(l.mode) as GlobalCompositeOperation;
    m.drawImage(l.canvas, l.left * big, l.top * big, l.canvas.width * big, l.canvas.height * big);
  }
  return mix;
}
// À l'écran, une grande image est réglée en plus petit : le curseur reste fluide. L'enregistrement repart de l'image entière.
let asked = 0;
function draw() { cancelAnimationFrame(asked); asked = requestAnimationFrame(paint); }
function paint() {
  const el = board.value, s = shot.value;
  if (!el || !s) return;
  const big = Math.min(1, 1500 / Math.max(s.width, s.height)), mix = mixed(big), done = before.value ? mix : finish(mix, 0, 0, big);
  el.width = mix.width; el.height = mix.height;
  el.getContext("2d")!.drawImage(done, 0, 0);
}
watch([tune, zones, before], draw, { deep: true });

const state = (): Step => ({ shot: shot.value!, tune: { ...tune.value }, zones: zones.value.map((z) => ({ ...z, tune: { ...z.tune } })) });
function mark() { past.value = [...past.value, state()].slice(-30); next.value = []; changed.value = true; }
function put(s: Step) { shot.value = s.shot; tune.value = { ...s.tune }; zones.value = s.zones.map((z) => ({ ...z, tune: { ...z.tune } })); zone.value = Math.min(zone.value, zones.value.length - 1); box.value = null; draw(); }
function undo() { const s = past.value.at(-1); if (!s) return; next.value = [...next.value, state()]; past.value = past.value.slice(0, -1); put(s); changed.value = past.value.length > 0; }
function redo() { const s = next.value.at(-1); if (!s) return; past.value = [...past.value, state()]; next.value = next.value.slice(0, -1); put(s); changed.value = true; }

// Un curseur tenu ne fait qu'une étape à annuler.
let held = "";
function adjust(k: keyof Tune, v: number) { if (held !== k) { mark(); held = k; } now.value[k] = Math.max(-100, Math.min(100, Math.round(v) || 0)); }
const release = () => (held = "");
function reset(keys: (keyof Tune)[]) { mark(); for (const k of keys) now.value[k] = 0; }
function wear(values: Partial<Tune>) { mark(); Object.assign(now.value, NEUTRAL, values); }
const worn = (values: Partial<Tune>) => (Object.keys(NEUTRAL) as (keyof Tune)[]).every((k) => now.value[k] === (values[k] ?? 0));
function auto() {
  const s = shot.value!, big = Math.min(1, 400 / Math.max(s.width, s.height)), z = mode.value === "zone" ? zones.value[zone.value] : null, c = mixed(big);
  const a = z ? [z.left * big, z.top * big, Math.max(1, z.w * big), Math.max(1, z.h * big)] as const : [0, 0, c.width, c.height] as const;
  wear(autoTune(pen(c).getImageData(...a).data));
}
const thumbs = ref<Record<string, string>>({});
watch([tab, shot], () => {
  const s = shot.value;
  if (tab.value !== "looks" || !s) return;
  const big = 150 / Math.max(s.width, s.height), c = mixed(big), v = { left: 0, top: 0, width: c.width, height: c.height };
  thumbs.value = Object.fromEntries(LOOKS.map(([id, , t]) => [id, grade(c, { ...NEUTRAL, ...t }, v, big).toDataURL("image/jpeg", 0.8)]));
});

/** Tourne ou retourne l'image, ses calques et ses zones d'un même geste. */
function bend(size: (s: Shot) => { width: number; height: number }, move: (c: HTMLCanvasElement) => HTMLCanvasElement, place: (p: Spot, s: Shot) => Spot) {
  const s = shot.value!;
  mark();
  shot.value = { ...size(s), flat: s.flat && move(s.flat), sheets: s.sheets.map((l) => { const p = place({ left: l.left, top: l.top, w: l.canvas.width, h: l.canvas.height }, s); return { ...l, canvas: move(l.canvas), left: p.left, top: p.top }; }) };
  zones.value = zones.value.map((z) => ({ ...z, ...place(z, s) }));
  box.value = null;
  draw();
}
const through = (w: number, h: number, set: (g: CanvasRenderingContext2D) => void, c: HTMLCanvasElement) => { const out = canvas(w, h), g = pen(out); set(g); g.drawImage(c, 0, 0); return out; };
const swap = (s: Shot) => ({ width: s.height, height: s.width }), same = (s: Shot) => ({ width: s.width, height: s.height });
const turnRight = () => bend(swap, (c) => through(c.height, c.width, (g) => { g.translate(c.height, 0); g.rotate(Math.PI / 2); }, c), (p, s) => turned(p, s.height));
const turnLeft = () => bend(swap, (c) => through(c.height, c.width, (g) => { g.translate(0, c.width); g.rotate(-Math.PI / 2); }, c), (p, s) => ({ left: p.top, top: s.width - p.left - p.w, w: p.h, h: p.w }));
const flipAcross = () => bend(same, (c) => through(c.width, c.height, (g) => { g.translate(c.width, 0); g.scale(-1, 1); }, c), (p, s) => mirrored(p, s.width));
const flipDown = () => bend(same, (c) => through(c.width, c.height, (g) => { g.translate(0, c.height); g.scale(1, -1); }, c), (p, s) => upended(p, s.height));
function crop() {
  const b = box.value, s = shot.value!;
  if (!b || mode.value !== "crop") return;
  mark();
  let flat = null;
  if (s.flat) { flat = canvas(b.w, b.h); pen(flat).drawImage(s.flat, b.x, b.y, b.w, b.h, 0, 0, b.w, b.h); }
  shot.value = { width: b.w, height: b.h, flat, sheets: s.sheets.map((l) => ({ ...l, left: l.left - b.x, top: l.top - b.y })) };
  zones.value = zones.value.map((z) => ({ ...z, left: z.left - b.x, top: z.top - b.y }));
  box.value = null; mode.value = "all";
  draw();
}
/** Le plus grand cadre de cette forme, au milieu de l'image. */
function shape(r: number) {
  const s = shot.value!;
  ratio.value = r;
  if (!r) return void (box.value = null);
  const w = Math.min(s.width, s.height * r), h = w / r;
  box.value = { x: Math.round((s.width - w) / 2), y: Math.round((s.height - h) / 2), w: Math.round(w), h: Math.round(h) };
}
function pick(m: "all" | "zone" | "crop") { mode.value = mode.value === m ? "all" : m; box.value = null; if (m === "zone") tab.value = "adjust"; }
function dropZone() { mark(); zones.value = zones.value.filter((_, i) => i !== zone.value); zone.value = zones.value.length - 1; }
function toggle(i: number) {
  const s = shot.value!;
  mark();
  shot.value = { ...s, flat: null, sheets: s.sheets.map((l, n) => (n === i ? { ...l, hidden: !l.hidden } : l)) };
  draw();
}

// Le zoom : ajusté à la place, ou une vraie échelle.
const stage = ref<HTMLElement>(), room = ref({ w: 0, h: 0 }), zoom = ref(0);
const fit = computed(() => { const s = shot.value; return s ? Math.min(1, Math.max(0.02, (room.value.w - 48) / s.width), Math.max(0.02, (room.value.h - 48) / s.height)) : 1; });
const scale = computed(() => zoom.value || fit.value);
const size = (by: number) => { zoom.value = Math.min(4, Math.max(0.05, scale.value * by)); };
const wheel = (e: WheelEvent) => { if (e.ctrlKey || e.metaKey) { e.preventDefault(); size(e.deltaY < 0 ? 1.12 : 1 / 1.12); } };
const watcher = new ResizeObserver(([e]) => { room.value = { w: e!.contentRect.width, h: e!.contentRect.height }; });
watch(stage, (el) => { watcher.disconnect(); if (el) watcher.observe(el); });
onBeforeUnmount(() => { watcher.disconnect(); cancelAnimationFrame(asked); });
const spot = (b: { x?: number; y?: number; left?: number; top?: number; w: number; h: number }) => { const s = shot.value!; return { left: `${((b.x ?? b.left!) / s.width) * 100}%`, top: `${((b.y ?? b.top!) / s.height) * 100}%`, width: `${(b.w / s.width) * 100}%`, height: `${(b.h / s.height) * 100}%` }; };

// Les groupes sont dépliés : un calque est caché si son groupe l'est, et prend son opacité.
function unfold(children: Layer[] = [], opacity = 1, hidden = false): Sheet[] {
  return children.flatMap((l) => {
    const see = opacity * (l.opacity ?? 1), off = hidden || !!l.hidden;
    if (l.mask || l.clipping || l.effects || l.adjustment) partial.value = true;
    if (l.children) return unfold(l.children, see, off);
    return l.canvas ? [{ name: l.name || "Calque", canvas: l.canvas, left: l.left ?? 0, top: l.top ?? 0, opacity: see, mode: l.blendMode, hidden: off }] : [];
  });
}
async function openPsd(): Promise<Shot> {
  const { readPsd } = await import("ag-psd");
  const reply = await fetch(props.ws.raw(props.path));
  if (!reply.ok) throw new Error();
  const psd = readPsd(await reply.arrayBuffer(), { skipThumbnail: true, skipLinkedFilesData: true });
  const sheets = unfold(psd.children);
  if (!sheets.length && !psd.canvas) throw new Error();
  return { width: psd.width, height: psd.height, flat: psd.canvas ?? null, sheets };
}
async function psdFile() {
  const { writePsd } = await import("ag-psd");
  const s = shot.value!;
  return writePsd({ width: s.width, height: s.height, canvas: finish(mixed()), children: s.sheets.map((l) => ({ name: l.name, canvas: finish(l.canvas, l.left, l.top), left: l.left, top: l.top, opacity: l.opacity, blendMode: l.mode as Layer["blendMode"], hidden: l.hidden })) });
}

// La sélection se fait en glissant sur l'image ; elle est gardée en pixels de l'image.
const point = (e: PointerEvent) => { const r = board.value!.getBoundingClientRect(); return { x: ((e.clientX - r.left) / r.width) * shot.value!.width, y: ((e.clientY - r.top) / r.height) * shot.value!.height }; };
function down(e: PointerEvent) { if (mode.value === "all") return; from = point(e); box.value = null; (e.target as HTMLElement).setPointerCapture(e.pointerId); }
function move(e: PointerEvent) {
  if (!from) return;
  const to = point(e), r = mode.value === "crop" ? ratio.value : 0;
  if (r) to.y = from.y + (Math.abs(to.x - from.x) / r) * (to.y < from.y ? -1 : 1);
  box.value = cropBox(from, to, shot.value!.width, shot.value!.height);
}
function up() {
  from = null;
  const b = box.value;
  if (mode.value !== "zone" || !b) return;
  mark();
  zones.value = [...zones.value, { left: b.x, top: b.y, w: b.w, h: b.h, tune: { ...NEUTRAL } }];
  zone.value = zones.value.length - 1;
  box.value = null;
}

/** Raccourcis : Ctrl+Z annule, Ctrl+Y rétablit, Ctrl+C copie l'image ou le cadre, Entrée recadre, Ctrl+S enregistre la copie. */
async function copyImage() {
  const b = box.value ?? { x: 0, y: 0, w: shot.value!.width, h: shot.value!.height }, c = canvas(b.w, b.h);
  c.getContext("2d")!.drawImage(finish(mixed()), b.x, b.y, b.w, b.h, 0, 0, b.w, b.h);
  const blob = await new Promise<Blob | null>((done) => c.toBlob(done, "image/png"));
  if (blob) await navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]).then(() => props.ws.toast("Image copiée"), () => props.ws.toast("La copie a été refusée par le navigateur"));
}
function keys(e: KeyboardEvent) {
  if (!shot.value || (e.target as HTMLElement).closest("input, textarea, select, [contenteditable]")) return;
  const k = e.key.toLowerCase();
  const act: Record<string, () => void> = e.ctrlKey || e.metaKey ? { z: e.shiftKey ? redo : undo, y: redo, s: () => void save(), 0: () => (zoom.value = 0) } : { escape: () => { box.value = null; mode.value = "all"; }, ...(box.value ? { enter: crop } : {}) };
  if ((e.ctrlKey || e.metaKey) && k === "c" && !String(getSelection())) act.c = () => void copyImage();
  if (act[k]) { e.preventDefault(); act[k]!(); }
}
onMounted(() => window.addEventListener("keydown", keys));
onBeforeUnmount(() => window.removeEventListener("keydown", keys));

async function save() {
  if (layered.value) {
    const copy = props.path.split("/").pop()!.replace(/\.[^.]+$/, "") + "-retouche.psd";
    const made = await props.ws.upload([new File([await psdFile()], copy, { type: "image/vnd.adobe.photoshop" })]);
    if (made[0]) props.ws.openFile(made[0]);
    return;
  }
  const blob: Blob | null = await new Promise((done) => finish(mixed()).toBlob(done, "image/png"));
  if (!blob) return;
  const name = props.path.split("/").pop()!.replace(/\.[^.]+$/, "") + "-retouche.png";
  const added = await props.ws.upload([new File([blob], name, { type: "image/png" })]);
  if (added[0]) props.ws.openFile(added[0]);
}

onMounted(async () => {
  try {
    if (layered.value) shot.value = await openPsd();
    else {
      const picture = new Image();
      picture.src = props.ws.raw(props.path);
      await picture.decode();
      const flat = canvas(picture.naturalWidth || 800, picture.naturalHeight || 600);
      flat.getContext("2d")!.drawImage(picture, 0, 0, flat.width, flat.height);
      shot.value = { width: flat.width, height: flat.height, flat, sheets: [] };
    }
    note.value = "";
    await nextTick();
    draw();
  } catch {
    note.value = "Cette image ne s'ouvre pas.";
  }
});
</script>

<template>
  <div class="image">
    <div class="bar" role="toolbar" aria-label="Outils de l'image">
      <button type="button" title="Annuler" aria-label="Annuler" :disabled="!past.length" @click="undo"><Ico name="undo" /></button>
      <button type="button" title="Rétablir" aria-label="Rétablir" :disabled="!next.length" @click="redo"><Ico name="redo" /></button>
      <i></i>
      <button type="button" title="Tourner à gauche" aria-label="Tourner à gauche" :disabled="!shot" @click="turnLeft"><Ico name="turnleft" /></button>
      <button type="button" title="Tourner à droite" aria-label="Tourner à droite" :disabled="!shot" @click="turnRight"><Ico name="turn" /></button>
      <button type="button" title="Retourner de gauche à droite" aria-label="Retourner de gauche à droite" :disabled="!shot" @click="flipAcross"><Ico name="flip" /></button>
      <button type="button" title="Retourner de haut en bas" aria-label="Retourner de haut en bas" :disabled="!shot" @click="flipDown"><Ico name="flipv" /></button>
      <button type="button" title="Recadrer" aria-label="Recadrer" :aria-pressed="mode === 'crop'" :disabled="!shot" @click="pick('crop')"><Ico name="crop" /></button>
      <template v-if="mode === 'crop'">
        <span class="seg"><button v-for="[name, r] in RATIOS" :key="name" type="button" :aria-pressed="ratio === r" @click="shape(r)">{{ name }}</button></span>
        <button type="button" class="main" :disabled="!box" @click="crop">Recadrer</button>
      </template>
      <span class="grow"></span>
      <button type="button" title="Voir l'original (maintenir)" aria-label="Voir l'original" :aria-pressed="before" :disabled="!shot" @pointerdown="before = true" @pointerup="before = false" @pointerleave="before = false" @keydown.space.prevent="before = true" @keyup.space="before = false"><Ico name="compare" /></button>
      <i></i>
      <button type="button" title="Réduire" aria-label="Réduire" @click="size(1 / 1.25)"><Ico name="minus" /></button>
      <button type="button" class="rate" title="Ajuster à l'écran" aria-label="Ajuster à l'écran" @click="zoom = 0">{{ Math.round(scale * 100) }} %</button>
      <button type="button" title="Agrandir" aria-label="Agrandir" @click="size(1.25)"><Ico name="plus" /></button>
      <button type="button" class="main" title="L'original n'est jamais modifié" :disabled="!changed" @click="save"><Ico name="save" />Enregistrer une copie</button>
    </div>
    <p v-if="note" class="note">{{ note }}</p>
    <div v-else class="body">
      <aside class="tunes" aria-label="Réglages de l'image">
        <div class="tabs" role="tablist"><button type="button" role="tab" :aria-selected="tab === 'adjust'" @click="tab = 'adjust'"><Ico name="tune" />Ajuster</button><button type="button" role="tab" :aria-selected="tab === 'looks'" @click="tab = 'looks'"><Ico name="look" />Filtres</button></div>
        <div class="scroll">
          <div class="scope"><button type="button" :aria-pressed="mode !== 'zone'" @click="mode = 'all'"><Ico name="media" />Tout</button><button type="button" :aria-pressed="mode === 'zone'" @click="mode === 'zone' || pick('zone')"><Ico name="full" />Zone</button></div>
          <p v-if="mode === 'zone' && !zones.length" class="help">Trace un cadre sur l'image : les réglages ne toucheront que lui.</p>
          <div v-else-if="mode === 'zone'" class="picks"><button v-for="(z, i) in zones" :key="i" type="button" :aria-pressed="zone === i" @click="zone = i">{{ i + 1 }}</button><button type="button" title="Enlever la zone" aria-label="Enlever la zone" @click="dropZone"><Ico name="trash" /></button></div>
          <template v-if="tab === 'adjust'">
            <button type="button" class="auto" @click="auto"><Ico name="wand" />Ajuster automatiquement</button>
            <section v-for="[title, icon, rows] in GROUPS" :key="title">
              <h3><Ico :name="icon" />{{ title }}<button v-if="rows.some(([k]) => now[k])" type="button" title="Remettre à zéro" aria-label="Remettre à zéro" @click="reset(rows.map(([k]) => k))"><Ico name="undo" /></button></h3>
              <div v-for="[k, name, min] in rows" :key="k" class="row"><span>{{ name }}</span>
                <Slide :aria-label="name" :value="now[k]" :origin="0" :min="min" max="100" @input="adjust(k, +($event.target as HTMLInputElement).value)" @change="release" @dblclick="reset([k])" />
                <input type="number" :min="min" max="100" :aria-label="`${name}, valeur`" :value="now[k]" @change="adjust(k, +($event.target as HTMLInputElement).value); release()" /></div>
            </section>
          </template>
          <div v-else class="looks"><button v-for="[id, name, values] in LOOKS" :key="id" type="button" :aria-pressed="worn(values)" @click="wear(values)"><img :src="thumbs[id]" alt="" /><span>{{ name }}</span></button></div>
        </div>
      </aside>
      <div ref="stage" class="stage" @wheel="wheel">
        <div v-if="shot" class="frame" :style="{ width: `${shot.width * scale}px`, height: `${shot.height * scale}px` }">
          <canvas ref="board" :class="{ draws: mode !== 'all' }" :aria-label="path" @pointerdown="down" @pointermove="move" @pointerup="up"></canvas>
          <template v-if="mode === 'zone'"><div v-for="(z, i) in zones" :key="i" class="area" :class="{ on: zone === i }" :style="spot(z)"></div></template>
          <div v-if="box" class="crop" :class="{ thin: mode === 'zone' }" :style="spot(box)"></div>
        </div>
      </div>
      <aside v-if="layered && shot?.sheets.length" class="sheets" aria-label="Calques">
        <b>Calques</b>
        <label v-for="l in shot.sheets.map((l, i) => [l, i] as const).reverse()" :key="l[1]" :class="{ off: l[0].hidden }"><input type="checkbox" :checked="!l[0].hidden" @change="toggle(l[1])" />{{ l[0].name }}</label>
        <p v-if="partial && !shot.flat">Masques et effets Photoshop ne sont pas dessinés ici.</p>
      </aside>
    </div>
  </div>
</template>

<style scoped>
.image { flex: 1; min-height: 0; display: flex; flex-direction: column; container-type: inline-size; color: #E8E6F5; font-size: 13px; }
button { border: 0; background: transparent; color: inherit; font: inherit; cursor: pointer; } button:disabled { opacity: .35; cursor: default; } button:focus-visible, input:focus-visible { outline: 2px solid #A79EFA; outline-offset: 1px; }
.bar { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; padding: 7px 12px; border-bottom: 1px solid #1C1A2E; }
.bar > button { display: inline-flex; align-items: center; justify-content: center; gap: 7px; min-width: 34px; height: 34px; border-radius: 9px; color: #C7C4DE; } .bar > button:hover:not(:disabled) { background: #1C1A2E; color: #fff; } .bar > button[aria-pressed="true"] { background: #2E2A55; color: #D9D5FF; }
.bar i { width: 1px; height: 20px; margin: 0 5px; background: #252238; } .grow { flex: 1; } .bar > .rate { min-width: 56px; font-variant-numeric: tabular-nums; }
.bar > button.main { padding: 0 13px; margin-left: 6px; background: #7B6EF6; color: #0B0A12; font-weight: 700; } .bar > button.main:hover:not(:disabled) { background: #A79EFA; color: #0B0A12; }
.seg { display: inline-flex; padding: 3px; border-radius: 9px; background: #151423; } .seg button { padding: 5px 9px; border-radius: 7px; color: #A9A6C6; font-size: 12px; } .seg button[aria-pressed="true"] { background: #2E2A55; color: #fff; }
.note { margin: auto; color: #9B98B8; } .body { flex: 1; min-height: 0; display: flex; }
.tunes { width: 272px; flex: none; display: flex; flex-direction: column; border-right: 1px solid #1C1A2E; background: #100F1A; }
.tabs { display: flex; flex: none; padding: 0 8px; border-bottom: 1px solid #1C1A2E; } .tabs button { flex: 1; display: flex; align-items: center; justify-content: center; gap: 7px; padding: 12px 4px; color: #A9A6C6; box-shadow: inset 0 -2px transparent; } .tabs button[aria-selected="true"] { color: #fff; font-weight: 600; box-shadow: inset 0 -2px #7B6EF6; }
.scroll { flex: 1; min-height: 0; overflow-y: auto; padding: 14px 16px 24px; scrollbar-width: thin; scrollbar-color: #2F2B4D transparent; }
.scope { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; } .scope button { display: flex; align-items: center; justify-content: center; gap: 7px; padding: 8px; border-radius: 10px; background: #1C1A2E; color: #C7C4DE; } .scope button[aria-pressed="true"] { background: #2E2A55; color: #fff; box-shadow: inset 0 0 0 1.5px #7B6EF6; }
.help { margin: 12px 0 0; color: #A9A6C6; line-height: 1.45; } .picks { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; } .picks button { display: grid; place-items: center; min-width: 30px; height: 30px; border-radius: 8px; background: #1C1A2E; } .picks button[aria-pressed="true"] { background: #7B6EF6; color: #0B0A12; font-weight: 700; }
.auto { width: 100%; display: flex; align-items: center; justify-content: center; gap: 8px; margin-top: 12px; padding: 10px; border-radius: 10px; background: #7B6EF6; color: #0B0A12; font-weight: 700; } .auto:hover { background: #A79EFA; }
section { margin-top: 20px; } h3 { display: flex; align-items: center; gap: 8px; height: 24px; margin: 0 0 6px; font-size: 13.5px; font-weight: 600; } h3 > svg { color: #A79EFA; } h3 button { margin-left: auto; padding: 4px; color: #A9A6C6; } h3 button:hover { color: #fff; }
.row { display: grid; grid-template-columns: 1fr 44px; align-items: center; gap: 0 12px; padding: 5px 0; } .row span { grid-column: 1; color: #C7C4DE; font-size: 12.5px; } .row .slide { grid-column: 1; width: 100%; } .row input[type="number"] { grid-column: 2; grid-row: 1 / 3; box-sizing: border-box; width: 44px; height: 32px; border: 0; border-radius: 8px; background: #1C1A2E; color: #E8E6F5; text-align: center; font: inherit; font-size: 12.5px; font-variant-numeric: tabular-nums; appearance: textfield; } .row input::-webkit-inner-spin-button { display: none; }
.looks { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin-top: 14px; } .looks button { display: flex; flex-direction: column; gap: 6px; padding: 0; text-align: left; color: #C7C4DE; font-size: 12.5px; } .looks img { width: 100%; aspect-ratio: 4 / 3; object-fit: cover; border-radius: 10px; background: #1C1A2E; } .looks button:hover img { opacity: .85; } .looks button[aria-pressed="true"] { color: #fff; } .looks button[aria-pressed="true"] img { box-shadow: 0 0 0 2px #7B6EF6; }
.stage { flex: 1; min-width: 0; min-height: 0; display: flex; overflow: auto; background: radial-gradient(#1C1A2E 1px, transparent 1px) 0 0 / 22px 22px, #0B0A12; }
.frame { position: relative; flex: none; margin: auto; line-height: 0; box-shadow: 0 18px 60px rgba(0,0,0,.5); overflow: hidden; } canvas { width: 100%; height: 100%; touch-action: none; } canvas.draws { cursor: crosshair; }
.crop, .area { position: absolute; box-sizing: border-box; pointer-events: none; } .crop { border: 2px solid #fff; box-shadow: 0 0 0 9999px rgba(11,10,18,.6); background: linear-gradient(rgba(255,255,255,.35), rgba(255,255,255,.35)) 33.33% 0 / 1px 100% no-repeat, linear-gradient(rgba(255,255,255,.35), rgba(255,255,255,.35)) 66.66% 0 / 1px 100% no-repeat, linear-gradient(rgba(255,255,255,.35), rgba(255,255,255,.35)) 0 33.33% / 100% 1px no-repeat, linear-gradient(rgba(255,255,255,.35), rgba(255,255,255,.35)) 0 66.66% / 100% 1px no-repeat; } .crop.thin { box-shadow: none; background: none; border: 2px dashed #A79EFA; }
.area { border: 1.5px dashed rgba(167,158,250,.55); } .area.on { border: 2px solid #A79EFA; }
.sheets { width: 190px; flex: none; overflow: auto; padding: 14px; display: flex; flex-direction: column; gap: 9px; border-left: 1px solid #1C1A2E; background: #100F1A; } .sheets label { display: flex; align-items: center; gap: 8px; cursor: pointer; overflow-wrap: anywhere; } .sheets input { accent-color: #7B6EF6; flex: none; } .off { color: #9B98B8; } .sheets p { margin: 0; color: #9B98B8; font-size: 12px; }
@container (max-width: 640px) { .body { flex-direction: column-reverse; } .tunes { width: auto; height: 46%; border-right: 0; border-top: 1px solid #1C1A2E; } .sheets { width: auto; max-height: 120px; border-left: 0; } }
</style>
