<script setup lang="ts">
// Retouche simple d'une image : tourner, retourner, recadrer en glissant, lumière et contraste.
// L'original n'est jamais modifié : on enregistre une copie à côté.
import { nextTick, onMounted, ref } from "vue";
import { cropBox } from "./image";
const props = defineProps<{ ws: any; path: string }>();
const board = ref<HTMLCanvasElement | null>(null), note = ref("Ouverture…");
const light = ref(100), contrast = ref(100), box = ref<{ x: number; y: number; w: number; h: number } | null>(null);
let source: HTMLCanvasElement | null = null, from: { x: number; y: number } | null = null;
const history: HTMLCanvasElement[] = [];
const changed = ref(false);

const canvas = (w: number, h: number) => { const c = document.createElement("canvas"); c.width = w; c.height = h; return c; };
const filter = () => `brightness(${light.value}%) contrast(${contrast.value}%)`;
function draw() {
  const el = board.value;
  if (!el || !source) return;
  el.width = source.width;
  el.height = source.height;
  const g = el.getContext("2d")!;
  g.filter = filter();
  g.drawImage(source, 0, 0);
}
function keep(next: HTMLCanvasElement) {
  history.push(source!);
  if (history.length > 10) history.shift();
  source = next;
  box.value = null;
  changed.value = true;
  draw();
}
function turn() {
  const c = canvas(source!.height, source!.width), g = c.getContext("2d")!;
  g.translate(c.width, 0);
  g.rotate(Math.PI / 2);
  g.drawImage(source!, 0, 0);
  keep(c);
}
function mirror() {
  const c = canvas(source!.width, source!.height), g = c.getContext("2d")!;
  g.translate(c.width, 0);
  g.scale(-1, 1);
  g.drawImage(source!, 0, 0);
  keep(c);
}
function crop() {
  const b = box.value;
  if (!b) return;
  const c = canvas(b.w, b.h);
  c.getContext("2d")!.drawImage(source!, b.x, b.y, b.w, b.h, 0, 0, b.w, b.h);
  keep(c);
}
function undo() {
  source = history.pop() ?? source;
  box.value = null;
  changed.value = history.length > 0;
  draw();
}

// La sélection se fait en glissant sur l'image ; elle est gardée en pixels de l'image.
const point = (e: PointerEvent) => { const r = board.value!.getBoundingClientRect(); return { x: ((e.clientX - r.left) / r.width) * source!.width, y: ((e.clientY - r.top) / r.height) * source!.height }; };
function down(e: PointerEvent) { from = point(e); box.value = null; (e.target as HTMLElement).setPointerCapture(e.pointerId); }
function move(e: PointerEvent) { if (from) box.value = cropBox(from, point(e), source!.width, source!.height); }
const up = () => (from = null);

async function save() {
  draw();
  const blob: Blob | null = await new Promise((done) => board.value!.toBlob(done, "image/png"));
  if (!blob) return;
  const name = props.path.split("/").pop()!.replace(/\.[^.]+$/, "") + "-retouche.png";
  const added = await props.ws.upload([new File([blob], name, { type: "image/png" })]);
  if (added[0]) props.ws.openFile(added[0]);
}

onMounted(async () => {
  try {
    const picture = new Image();
    picture.src = props.ws.raw(props.path);
    await picture.decode();
    source = canvas(picture.naturalWidth || 800, picture.naturalHeight || 600);
    source.getContext("2d")!.drawImage(picture, 0, 0, source.width, source.height);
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
      <label>Lumière <input v-model.number="light" type="range" min="40" max="180" @input="changed = true; draw()" /></label>
      <label>Contraste <input v-model.number="contrast" type="range" min="40" max="180" @input="changed = true; draw()" /></label>
      <span class="grow"></span>
      <button type="button" :disabled="!history.length && !changed" @click="light = 100; contrast = 100; undo()">Annuler</button>
      <button type="button" class="main" :disabled="!changed" @click="save">Enregistrer une copie</button>
    </div>
    <p v-if="note" class="note">{{ note }}</p>
    <div class="stage">
      <div class="frame">
        <canvas ref="board" :aria-label="path" @pointerdown="down" @pointermove="move" @pointerup="up"></canvas>
        <div v-if="box && board" class="crop" :style="{ left: (box.x / board.width) * 100 + '%', top: (box.y / board.height) * 100 + '%', width: (box.w / board.width) * 100 + '%', height: (box.h / board.height) * 100 + '%' }"></div>
      </div>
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
</style>
