<script setup lang="ts">
// Un PDF dessiné page par page avec pdf.js : il se lit pareil dans le navigateur et dans l'application de bureau.
import Ico from "./Ico.vue";
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from "vue";
const props = defineProps<{ ws: any; path: string }>();
const box = ref<HTMLElement | null>(null), note = ref("Ouverture…"), total = ref(0), zoom = ref(1);
let doc: any = null, run = 0;

async function draw() {
  const mine = ++run, el = box.value;
  if (!doc || !el) return;
  el.replaceChildren();
  const width = Math.max(240, el.clientWidth - 40);
  for (let n = 1; n <= doc.numPages && mine === run; n++) {
    const page = await doc.getPage(n), natural = page.getViewport({ scale: 1 });
    const view = page.getViewport({ scale: (Math.min(width, 900) / natural.width) * zoom.value }), ratio = window.devicePixelRatio || 1;
    const canvas = document.createElement("canvas");
    canvas.width = Math.floor(view.width * ratio);
    canvas.height = Math.floor(view.height * ratio);
    canvas.style.width = `${Math.floor(view.width)}px`;
    canvas.setAttribute("aria-label", `Page ${n}`);
    el.appendChild(canvas);
    await page.render({ canvas, canvasContext: canvas.getContext("2d")!, viewport: view, transform: [ratio, 0, 0, ratio, 0, 0] }).promise;
  }
}
// ---- pages : extraire, supprimer, tourner, ajouter un autre PDF. Toujours dans une copie. ----
const picked = ref(""), problem = ref("");
const others = computed(() => props.ws.entries.filter((e: any) => !e.folder && /\.pdf$/i.test(e.path) && e.path !== props.path).map((e: any) => e.path));
function chosen() {
  const out = new Set<number>();
  for (const part of picked.value.split(",").filter((p) => p.trim())) {
    const [a, b = a] = part.split("-").map((n) => Number(n.trim()));
    if (!a || !b || a > b || b > total.value) return null;
    for (let n = a; n <= b; n++) out.add(n);
  }
  return out.size ? out : null;
}
// Les pages gardées en plages voisines de même rotation.
function ranges(turn: (n: number) => number | null) {
  const parts: { path: string; from: number; to: number; rotate: number }[] = [];
  for (let n = 1; n <= total.value; n++) {
    const rotate = turn(n), last = parts[parts.length - 1];
    if (rotate === null) continue;
    if (last && last.to === n - 1 && last.rotate === rotate) last.to = n;
    else parts.push({ path: props.path, from: n, to: n, rotate });
  }
  return parts.map((p) => ({ path: p.path, pages: `${p.from}-${p.to}`, rotate: p.rotate }));
}
async function make(suffix: string, parts: any[]) {
  problem.value = "";
  try {
    const r = await $fetch<any>("/api/ui/make", { method: "POST", body: { project: props.ws.project, space: props.ws.space, out: props.path.replace(/\.pdf$/i, `-${suffix}.pdf`), parts } });
    await props.ws.refresh();
    props.ws.openFile(r.path);
  } catch (e: any) { problem.value = e?.data?.message || "L'opération a échoué."; }
}
function onPages(what: "extract" | "remove" | "turn") {
  const set = chosen();
  if (!set) { problem.value = "Indique les pages, par exemple 1-3,5."; return; }
  if (what === "extract") make("extrait", ranges((n) => (set.has(n) ? 0 : null)));
  else if (what === "remove") make("sans-pages", ranges((n) => (set.has(n) ? null : 0)));
  else make("tourné", ranges((n) => (set.has(n) ? 90 : 0)));
}
function join(event: Event) {
  const select = event.target as HTMLSelectElement;
  if (select.value) make("assemblé", [{ path: props.path }, { path: select.value }]);
  select.value = "";
}
const scale = (by: number) => { zoom.value = Math.min(3, Math.max(0.5, zoom.value + by)); draw(); };

onMounted(async () => {
  try {
    const pdf = await import("pdfjs-dist/legacy/build/pdf.mjs");
    pdf.GlobalWorkerOptions.workerSrc = (await import("pdfjs-dist/legacy/build/pdf.worker.min.mjs?url")).default;
    const data = new Uint8Array(await (await fetch(props.ws.raw(props.path))).arrayBuffer());
    doc = await pdf.getDocument({ data }).promise;
    total.value = doc.numPages;
    note.value = "";
    await nextTick();
    await draw();
  } catch {
    note.value = "Ce PDF ne s'ouvre pas : il est abîmé ou protégé par un mot de passe.";
  }
});
onBeforeUnmount(() => { run++; doc?.destroy(); });
</script>

<template>
  <div class="pdf">
    <div class="bar">
      <input v-model="picked" placeholder="Pages : 1-3,5" aria-label="Pages à traiter" />
      <button type="button" class="word" @click="onPages('extract')">Extraire</button>
      <button type="button" class="word" @click="onPages('remove')">Supprimer</button>
      <button type="button" aria-label="Tourner" title="Tourner" @click="onPages('turn')"><Ico name="turn" /></button>
      <select v-if="others.length" aria-label="Ajouter un autre PDF à la suite" @change="join"><option value="">Ajouter un PDF…</option><option v-for="o in others" :key="o" :value="o">{{ o }}</option></select>
      <span role="status">{{ problem }}</span>
      <span>{{ total ? `${total} page${total > 1 ? "s" : ""}` : "" }}</span>
      <button type="button" aria-label="Réduire" @click="scale(-0.2)">−</button>
      <button type="button" aria-label="Agrandir" @click="scale(0.2)">+</button>
    </div>
    <p v-if="note" class="note">{{ note }}</p>
    <div ref="box" class="pages"></div>
  </div>
</template>

<style scoped>
.pdf { flex: 1; min-height: 0; display: flex; flex-direction: column; }
.bar { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 6px; padding: 6px 12px; font-size: 12px; color: #9B98B8; }
.bar input, .bar select { border: 0; border-radius: 8px; background: #1C1A2E; color: #E8E6F5; padding: 5px 9px; font: inherit; max-width: 170px; } .bar button.word { width: auto; padding: 0 10px; font-size: 12px; }
.bar button { width: 28px; height: 28px; border: 0; border-radius: 8px; background: #1C1A2E; color: #E8E6F5; font-size: 16px; cursor: pointer; }
.note { margin: auto; color: #9B98B8; }
.pages { flex: 1; min-height: 0; overflow: auto; display: flex; flex-direction: column; gap: 14px; padding: 8px 20px 20px; }
.pages :deep(canvas) { margin: 0 auto; flex: 0 0 auto; background: #fff; border-radius: 4px; }
</style>
