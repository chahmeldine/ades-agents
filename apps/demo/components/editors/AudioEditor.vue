<script setup lang="ts">
// Une piste audio : on écoute, on sélectionne sur la forme d'onde, on retouche, on enregistre une copie en WAV.
// Le fichier d'origine n'est jamais réécrit.
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef } from "vue";
import { cut, duration, fadeIn, fadeOut, silence, trim, volume, wav, type Track } from "./audio";
const props = defineProps<{ ws: any; path: string }>();

const track = shallowRef<Track | null>(null), history = shallowRef<Track[]>([]);
const from = ref(0), to = ref(0), note = ref(""), url = ref(props.ws.raw(props.path));
const canvas = ref<HTMLCanvasElement | null>(null), player = ref<HTMLAudioElement | null>(null);
const total = computed(() => (track.value ? duration(track.value) : 0));
const picked = computed(() => to.value - from.value > 0.005);

function draw() {
  const c = canvas.value, t = track.value;
  if (!c || !t) return;
  const w = (c.width = c.clientWidth * devicePixelRatio), h = (c.height = c.clientHeight * devicePixelRatio), g = c.getContext("2d")!;
  g.clearRect(0, 0, w, h);
  if (picked.value) { g.fillStyle = "rgba(123,110,246,.28)"; g.fillRect((from.value / total.value) * w, 0, ((to.value - from.value) / total.value) * w, h); }
  g.fillStyle = "#A79EFA";
  const data = t.channels[0], step = Math.max(1, Math.floor(data.length / w));
  for (let x = 0; x < w; x++) {
    let low = 0, high = 0;
    for (let i = x * step; i < Math.min(data.length, (x + 1) * step); i++) { if (data[i] < low) low = data[i]; if (data[i] > high) high = data[i]; }
    g.fillRect(x, ((1 - high) * h) / 2, 1, Math.max(1, ((high - low) * h) / 2));
  }
}
function show(t: Track) {
  track.value = t; from.value = to.value = 0;
  if (url.value.startsWith("blob:")) URL.revokeObjectURL(url.value);
  url.value = URL.createObjectURL(new Blob([wav(t)], { type: "audio/wav" }));
  nextTick(draw);
}
function apply(op: (t: Track, a: number, b: number) => Track) {
  if (!track.value) return;
  // Sans sélection, l'opération porte sur toute la piste.
  const a = picked.value ? from.value : 0, b = picked.value ? to.value : total.value;
  history.value = [...history.value, track.value].slice(-20);
  show(op(track.value, a, b));
  note.value = "Modifié, pas encore enregistré";
}
const louder = () => apply((t, a, b) => volume(t, a, b, 1.25));
const quieter = () => apply((t, a, b) => volume(t, a, b, 0.8));
function undo() {
  const last = history.value.at(-1);
  if (!last) return;
  history.value = history.value.slice(0, -1);
  show(last);
}
let anchor: number | null = null;
const seconds = (e: PointerEvent) => { const r = canvas.value!.getBoundingClientRect(); return Math.max(0, Math.min(1, (e.clientX - r.left) / r.width)) * total.value; };
function down(e: PointerEvent) { canvas.value!.setPointerCapture(e.pointerId); anchor = from.value = to.value = seconds(e); if (player.value) player.value.currentTime = anchor; draw(); }
function move(e: PointerEvent) { if (anchor === null) return; const s = seconds(e); from.value = Math.min(anchor, s); to.value = Math.max(anchor, s); draw(); }
async function save() {
  if (!track.value) return;
  const name = `${props.path.split("/").pop()!.replace(/\.[^.]+$/, "")}-retouche.wav`;
  const added = await props.ws.upload([new File([wav(track.value)], name, { type: "audio/wav" })]);
  if (added[0]) { note.value = ""; props.ws.openFile(added[0]); }
}
const observer = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(() => draw());
onMounted(async () => {
  try {
    const context = new AudioContext();
    const decoded = await context.decodeAudioData(await (await fetch(props.ws.raw(props.path))).arrayBuffer());
    context.close();
    track.value = { rate: decoded.sampleRate, channels: Array.from({ length: decoded.numberOfChannels }, (_, i) => decoded.getChannelData(i).slice()) };
    await nextTick();
    draw();
    if (canvas.value) observer?.observe(canvas.value);
  } catch { note.value = "Ce format ne peut pas être retouché ici. Tu peux l'écouter."; }
});
onBeforeUnmount(() => { observer?.disconnect(); if (url.value.startsWith("blob:")) URL.revokeObjectURL(url.value); });
</script>
<template>
  <div class="audio">
    <canvas v-show="track" ref="canvas" aria-label="Forme d'onde : glisse pour sélectionner" @pointerdown="down" @pointermove="move" @pointerup="anchor = null"></canvas>
    <audio ref="player" :src="url" controls></audio>
    <div v-if="track" class="row">
      <span class="time">{{ picked ? `${from.toFixed(2)} – ${to.toFixed(2)} s` : `${total.toFixed(2)} s` }}</span>
      <button type="button" :disabled="!picked" @click="apply(trim)">Rogner</button>
      <button type="button" :disabled="!picked" @click="apply(cut)">Couper</button>
      <button type="button" @click="apply(silence)">Silence</button>
      <button type="button" @click="apply(fadeIn)">Fondu d'entrée</button>
      <button type="button" @click="apply(fadeOut)">Fondu de sortie</button>
      <button type="button" @click="louder">Plus fort</button>
      <button type="button" @click="quieter">Moins fort</button>
      <button type="button" :disabled="!history.length" @click="undo">Annuler</button>
      <button type="button" class="main" :disabled="!history.length" @click="save">Enregistrer une copie</button>
    </div>
    <p v-if="note" role="status">{{ note }}</p>
  </div>
</template>
<style scoped>
.audio { flex: 1; min-height: 0; overflow: auto; display: flex; flex-direction: column; justify-content: center; gap: 14px; padding: 20px; color: #A9A6C6; }
canvas { width: 100%; height: 180px; flex: none; background: #100F1A; border-radius: 12px; cursor: text; touch-action: none; }
audio { width: 100%; }
.row { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; justify-content: center; }
button { border: 0; border-radius: 9px; background: #1C1A2E; color: #E8E6F5; padding: 7px 13px; cursor: pointer; font: inherit; font-size: 13px; } button:disabled { opacity: .4; cursor: default; }
.main { background: #7B6EF6; color: #0B0A12; font-weight: 600; }
.time { font-family: "DM Mono", monospace; font-size: 12px; } p { text-align: center; margin: 0; }
</style>
