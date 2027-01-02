<script setup lang="ts">
// Retouche simple d'une image : tourner, retourner, recadrer en glissant, lumière et contraste.
// L'original n'est jamais modifié : on enregistre une copie à côté. Un fichier Photoshop s'ouvre avec ses calques (ag-psd).
import type { Layer } from "ag-psd";
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef } from "vue";
import Slide from "./Slide.vue";
import { blend, cropBox, mirrored, turned } from "./image";
const props = defineProps<{ ws: any; path: string }>();
const board = ref<HTMLCanvasElement | null>(null), note = ref("Ouverture…");
const light = ref(100), contrast = ref(100), box = ref<{ x: number; y: number; w: number; h: number } | null>(null);
type Sheet = { name: string; canvas: HTMLCanvasElement; left: number; top: number; opacity: number; mode?: string; hidden: boolean };
// « flat » : l'image finale enregistrée par Photoshop, exacte ; elle sert tant qu'aucun calque n'est masqué ou montré.
type Shot = { width: number; height: number; sheets: Sheet[]; flat: HTMLCanvasElement | null };
const layered = computed(() => /\.psd$/i.test(props.path));
const shot = shallowRef<Shot | null>(null), history = shallowRef<Shot[]>([]), partial = ref(false);
const changed = ref(false);
let from: { x: number; y: number } | null = null;

const canvas = (w: number, h: number) => { const c = document.createElement("canvas"); c.width = Math.max(1, w); c.height = Math.max(1, h); return c; };
const filter = () => `brightness(${light.value}%) contrast(${contrast.value}%)`;
function draw() {
  const el = board.value, s = shot.value;
  if (!el || !s) return;
  el.width = s.width;
  el.height = s.height;
  const g = el.getContext("2d")!;
  if (s.flat) { g.filter = filter(); g.drawImage(s.flat, 0, 0); return; }
  const mix = canvas(s.width, s.height), m = mix.getContext("2d")!;
  for (const l of s.sheets) {
    if (l.hidden) continue;
    m.globalAlpha = l.opacity;
    m.globalCompositeOperation = blend(l.mode) as GlobalCompositeOperation;
    m.drawImage(l.canvas, l.left, l.top);
  }
  g.filter = filter();
  g.drawImage(mix, 0, 0);
}
function keep(next: Shot) {
  history.value = [...history.value, shot.value!].slice(-10);
  shot.value = next;
  box.value = null;
  changed.value = true;
  draw();
}
const spot = (l: Sheet) => ({ left: l.left, top: l.top, w: l.canvas.width, h: l.canvas.height });
function turned90(c: HTMLCanvasElement) {
  const out = canvas(c.height, c.width), g = out.getContext("2d")!;
  g.translate(out.width, 0);
  g.rotate(Math.PI / 2);
  g.drawImage(c, 0, 0);
  return out;
}
function flipped(c: HTMLCanvasElement) {
  const out = canvas(c.width, c.height), g = out.getContext("2d")!;
  g.translate(out.width, 0);
  g.scale(-1, 1);
  g.drawImage(c, 0, 0);
  return out;
}
function turn() {
  const s = shot.value!;
  keep({ width: s.height, height: s.width, flat: s.flat && turned90(s.flat), sheets: s.sheets.map((l) => { const p = turned(spot(l), s.height); return { ...l, canvas: turned90(l.canvas), left: p.left, top: p.top }; }) });
}
function mirror() {
  const s = shot.value!;
  keep({ ...s, flat: s.flat && flipped(s.flat), sheets: s.sheets.map((l) => ({ ...l, canvas: flipped(l.canvas), left: mirrored(spot(l), s.width).left })) });
}
function crop() {
  const b = box.value, s = shot.value!;
  if (!b) return;
  let flat = null;
  if (s.flat) { flat = canvas(b.w, b.h); flat.getContext("2d")!.drawImage(s.flat, b.x, b.y, b.w, b.h, 0, 0, b.w, b.h); }
  keep({ width: b.w, height: b.h, flat, sheets: s.sheets.map((l) => ({ ...l, left: l.left - b.x, top: l.top - b.y })) });
}
function toggle(i: number) {
  const s = shot.value!;
  keep({ ...s, flat: null, sheets: s.sheets.map((l, n) => (n === i ? { ...l, hidden: !l.hidden } : l)) });
}
function undo() {
  shot.value = history.value.at(-1) ?? shot.value;
  history.value = history.value.slice(0, -1);
  box.value = null;
  changed.value = history.value.length > 0;
  draw();
}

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
  const lit = (c: HTMLCanvasElement) => { const out = canvas(c.width, c.height), g = out.getContext("2d")!; g.filter = filter(); g.drawImage(c, 0, 0); return out; };
  return writePsd({ width: s.width, height: s.height, canvas: board.value!, children: s.sheets.map((l) => ({ name: l.name, canvas: lit(l.canvas), left: l.left, top: l.top, opacity: l.opacity, blendMode: l.mode as Layer["blendMode"], hidden: l.hidden })) });
}

// La sélection se fait en glissant sur l'image ; elle est gardée en pixels de l'image.
const point = (e: PointerEvent) => { const r = board.value!.getBoundingClientRect(); return { x: ((e.clientX - r.left) / r.width) * shot.value!.width, y: ((e.clientY - r.top) / r.height) * shot.value!.height }; };
function down(e: PointerEvent) { from = point(e); box.value = null; (e.target as HTMLElement).setPointerCapture(e.pointerId); }
function move(e: PointerEvent) { if (from) box.value = cropBox(from, point(e), shot.value!.width, shot.value!.height); }
const up = () => (from = null);

/** Raccourcis : Ctrl+Z annule, Ctrl+A prend tout, Ctrl+C copie l'image ou la zone, Entrée recadre, Ctrl+S enregistre la copie. */
async function copyImage() {
  const b = box.value ?? { x: 0, y: 0, w: shot.value!.width, h: shot.value!.height }, c = canvas(b.w, b.h);
  c.getContext("2d")!.drawImage(board.value!, b.x, b.y, b.w, b.h, 0, 0, b.w, b.h);
  const blob = await new Promise<Blob | null>((done) => c.toBlob(done, "image/png"));
  if (blob) await navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]).then(() => props.ws.toast("Image copiée"), () => props.ws.toast("La copie a été refusée par le navigateur"));
}
function keys(e: KeyboardEvent) {
  if (!shot.value || (e.target as HTMLElement).closest("input, textarea, select, [contenteditable]")) return;
  const k = e.key.toLowerCase();
  const act: Record<string, () => void> = e.ctrlKey || e.metaKey ? { z: undo, a: () => (box.value = { x: 0, y: 0, w: shot.value!.width, h: shot.value!.height }), s: () => void save() } : { escape: () => (box.value = null), ...(box.value ? { enter: crop } : {}) };
  if ((e.ctrlKey || e.metaKey) && k === "c" && !String(getSelection())) act.c = () => void copyImage();
  if (act[k]) { e.preventDefault(); act[k]!(); }
}
onMounted(() => window.addEventListener("keydown", keys));
onBeforeUnmount(() => window.removeEventListener("keydown", keys));

async function save() {
  draw();
  if (layered.value) {
    const copy = props.path.split("/").pop()!.replace(/\.[^.]+$/, "") + "-retouche.psd";
    const made = await props.ws.upload([new File([await psdFile()], copy, { type: "image/vnd.adobe.photoshop" })]);
    if (made[0]) props.ws.openFile(made[0]);
    return;
  }
  const blob: Blob | null = await new Promise((done) => board.value!.toBlob(done, "image/png"));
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
    <div class="bar">
      <button type="button" @click="turn">Tourner</button>
      <button type="button" @click="mirror">Retourner</button>
      <button type="button" :disabled="!box" @click="crop">Recadrer</button>
      <label>Lumière <Slide :value="light" :origin="100" min="40" max="180" @input="light = +($event.target as HTMLInputElement).value; changed = true; draw()" /></label>
      <label>Contraste <Slide :value="contrast" :origin="100" min="40" max="180" @input="contrast = +($event.target as HTMLInputElement).value; changed = true; draw()" /></label>
      <span class="grow"></span>
      <button type="button" :disabled="!history.length && !changed" @click="light = 100; contrast = 100; undo()">Annuler</button>
      <button type="button" class="main" :disabled="!changed" @click="save">Enregistrer une copie</button>
    </div>
    <p v-if="note" class="note">{{ note }}</p>
    <div class="body">
    <div class="stage">
      <div class="frame">
        <canvas ref="board" :aria-label="path" @pointerdown="down" @pointermove="move" @pointerup="up"></canvas>
        <div v-if="box && board" class="crop" :style="{ left: (box.x / board.width) * 100 + '%', top: (box.y / board.height) * 100 + '%', width: (box.w / board.width) * 100 + '%', height: (box.h / board.height) * 100 + '%' }"></div>
      </div>
    </div>
    <aside v-if="layered && shot?.sheets.length" aria-label="Calques">
      <b>Calques</b>
      <label v-for="l in shot.sheets.map((l, i) => [l, i] as const).reverse()" :key="l[1]" :class="{ off: l[0].hidden }"><input type="checkbox" :checked="!l[0].hidden" @change="toggle(l[1])" />{{ l[0].name }}</label>
      <p v-if="partial && !shot.flat">Masques et effets Photoshop ne sont pas dessinés ici.</p>
    </aside>
    </div>
  </div>
</template>

<style scoped>
.image { flex: 1; min-height: 0; display: flex; flex-direction: column; }
.bar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 8px 12px; font-size: 13px; color: #9B98B8; }
.bar button { border: 0; border-radius: 8px; padding: 6px 11px; background: #1C1A2E; color: #E8E6F5; font: inherit; cursor: pointer; }
.bar button.main { background: #7B6EF6; color: #0B0A12; font-weight: 700; } .bar button:disabled { opacity: .4; cursor: default; }
.bar label { display: flex; align-items: center; gap: 6px; } .bar input { width: 90px; accent-color: #7B6EF6; } .grow { flex: 1; }
.note { margin: auto; color: #9B98B8; }
.stage { flex: 1; min-height: 0; display: flex; align-items: center; justify-content: center; padding: 16px; overflow: auto; }
.frame { position: relative; max-width: 100%; max-height: 100%; line-height: 0; }
canvas { max-width: 100%; max-height: 52vh; cursor: crosshair; touch-action: none; }
.crop { position: absolute; box-sizing: border-box; border: 2px dashed #A79EFA; box-shadow: 0 0 0 9999px rgba(11,10,18,.45); pointer-events: none; }
.frame { overflow: hidden; }
.body { flex: 1; min-height: 0; display: flex; }
aside { width: 180px; flex: none; overflow: auto; padding: 12px; display: flex; flex-direction: column; gap: 8px; border-left: 1px solid #1C1A2E; font-size: 13px; color: #E8E6F5; }
aside label { display: flex; align-items: center; gap: 8px; cursor: pointer; overflow-wrap: anywhere; } aside input { accent-color: #7B6EF6; flex: none; } .off { color: #9B98B8; } aside p { margin: 0; color: #9B98B8; font-size: 12px; }
</style>
