<script setup lang="ts">
// Un PDF dessiné page par page avec pdf.js : il se lit pareil dans le navigateur et dans l'application de bureau.
import { nextTick, onBeforeUnmount, onMounted, ref } from "vue";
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
.bar { display: flex; align-items: center; justify-content: flex-end; gap: 6px; padding: 6px 12px; font-size: 12px; color: #9B98B8; }
.bar button { width: 28px; height: 28px; border: 0; border-radius: 8px; background: #1C1A2E; color: #E8E6F5; font-size: 16px; cursor: pointer; }
.note { margin: auto; color: #9B98B8; }
.pages { flex: 1; min-height: 0; overflow: auto; display: flex; flex-direction: column; gap: 14px; padding: 8px 20px 20px; }
.pages :deep(canvas) { margin: 0 auto; flex: 0 0 auto; background: #fff; border-radius: 4px; }
</style>
