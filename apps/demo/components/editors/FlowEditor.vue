<script setup lang="ts">
// Workflow à nœuds : on ajoute des nœuds, on les déplace, on les relie (sortie puis entrée), et on lance.
import { computed, ref } from "vue";
const props = defineProps<{ text: string; path: string; ws: any; flush: () => Promise<void> }>();
const emit = defineEmits<{ change: [content: string] }>();
type Node = { id: string; type: string; x: number; y: number; text?: string; size?: string };
const KINDS: Record<string, string> = { texte: "Texte", ameliorer: "Améliorer", image: "Image" };
const W = 220;
let parsed: any = null;
try { parsed = JSON.parse(props.text); } catch { /* fichier illisible : on le dit, sans l'écraser */ }
const broken = !Array.isArray(parsed?.nodes);
const nodes = ref<Node[]>((broken ? [] : parsed.nodes).map((n: any, i: number) => ({ ...n, x: n.x ?? 40 + i * 260, y: n.y ?? 40 })));
const links = ref<[string, string][]>(broken ? [] : parsed.links ?? []);
const from = ref(""), outputs = ref<Record<string, string>>({}), note = ref(""), busy = ref(false);
const save = () => emit("change", JSON.stringify({ nodes: nodes.value, links: links.value }, null, 2));

function add(type: string) {
  let n = 1;
  while (nodes.value.some((x) => x.id === `${type}-${n}`)) n++;
  nodes.value.push({ id: `${type}-${n}`, type, x: 40 + (nodes.value.length % 3) * 260, y: 40 + Math.floor(nodes.value.length / 3) * 200, ...(type === "image" ? { size: "1024x1024" } : { text: "" }) });
  save();
}
function remove(id: string) {
  nodes.value = nodes.value.filter((n) => n.id !== id);
  links.value = links.value.filter((l) => !l.includes(id));
  from.value = "";
  save();
}
function link(to: string) {
  if (!from.value || from.value === to) return;
  if (!links.value.some(([a, b]) => a === from.value && b === to)) links.value.push([from.value, to]);
  from.value = "";
  save();
}
function unlink(i: number) { links.value.splice(i, 1); save(); }

let drag: { n: Node; dx: number; dy: number } | null = null;
function down(e: PointerEvent, n: Node) { drag = { n, dx: e.clientX - n.x, dy: e.clientY - n.y }; (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId); }
function move(e: PointerEvent) { if (!drag) return; drag.n.x = Math.max(0, Math.round(e.clientX - drag.dx)); drag.n.y = Math.max(0, Math.round(e.clientY - drag.dy)); }
function up() { if (drag) { drag = null; save(); } }

const at = (id: string) => nodes.value.find((n) => n.id === id);
const wires = computed(() => links.value.map(([a, b], i) => {
  const s = at(a), t = at(b);
  if (!s || !t) return null;
  const x1 = s.x + W, y1 = s.y + 18, x2 = t.x, y2 = t.y + 18, bend = Math.max(40, Math.abs(x2 - x1) / 2);
  return { i, d: `M${x1},${y1} C${x1 + bend},${y1} ${x2 - bend},${y2} ${x2},${y2}` };
}).filter(Boolean) as { i: number; d: string }[]);
const size = computed(() => ({ width: Math.max(600, ...nodes.value.map((n) => n.x + W + 60)) + "px", height: Math.max(400, ...nodes.value.map((n) => n.y + 340)) + "px" }));

async function run() {
  busy.value = true;
  note.value = "En cours…";
  outputs.value = {};
  try {
    save();
    await props.flush();
    const r = await $fetch<any>("/api/ui/flow/run", { method: "POST", body: { project: props.ws.project, space: props.ws.space, path: props.path } });
    outputs.value = r.outputs;
    note.value = "Terminé.";
    await props.ws.refresh();
  } catch (e: any) { note.value = e?.data?.message || "Le workflow a échoué."; } finally { busy.value = false; }
}
</script>

<template>
  <div class="flow">
    <p v-if="broken" class="note">Ce workflow est illisible : ouvre-le comme texte ou demande à un agent de le corriger.</p>
    <template v-else>
      <div class="bar">
        <button v-for="(label, type) in KINDS" :key="type" type="button" @click="add(String(type))">+ {{ label }}</button>
        <span role="status">{{ from ? "Clique l'entrée du nœud suivant." : note }}</span>
        <button type="button" class="main" :disabled="busy || !nodes.length" @click="run">Lancer</button>
      </div>
      <div class="scroll">
        <div class="board" :style="size">
          <svg class="wires"><path v-for="w in wires" :key="w.i" :d="w.d" @click="unlink(w.i)"><title>Retirer ce lien</title></path></svg>
          <div v-for="n in nodes" :key="n.id" class="node" :data-node="n.id" :style="{ left: n.x + 'px', top: n.y + 'px', width: W + 'px' }">
            <div class="head" @pointerdown="down($event, n)" @pointermove="move" @pointerup="up">
              <button type="button" class="dot in" :aria-label="`Entrée de ${n.id}`" @pointerdown.stop @click="link(n.id)"></button>
              <b>{{ KINDS[n.type] ?? n.type }}</b>
              <button type="button" class="x" :aria-label="`Supprimer ${n.id}`" @pointerdown.stop @click="remove(n.id)">×</button>
              <button type="button" class="dot out" :class="{ on: from === n.id }" :aria-label="`Sortie de ${n.id}`" @pointerdown.stop @click="from = from === n.id ? '' : n.id"></button>
            </div>
            <select v-if="n.type === 'image'" v-model="n.size" :aria-label="`Format de ${n.id}`" @change="save">
              <option value="1024x1024">Carré</option><option value="1536x1024">Paysage</option><option value="1024x1536">Portrait</option><option value="512x512">Petit</option>
            </select>
            <textarea v-else v-model="n.text" rows="3" :aria-label="`Texte de ${n.id}`" :placeholder="n.type === 'texte' ? 'Décris ce que tu veux' : 'Comment réécrire (facultatif)'" @change="save"></textarea>
            <img v-if="n.type === 'image' && outputs[n.id]" :src="ws.raw(outputs[n.id])" :alt="outputs[n.id]" @click="ws.openFile(outputs[n.id])" />
            <p v-else-if="n.type === 'ameliorer' && outputs[n.id]" class="said">{{ outputs[n.id] }}</p>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped>
.flow { flex: 1; min-height: 0; display: flex; flex-direction: column; color: #E8E6F5; }
.bar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 8px 12px; } .bar span { flex: 1; min-width: 0; font-size: 13px; color: #9B98B8; }
button { border: 0; border-radius: 8px; padding: 6px 11px; background: #1C1A2E; color: inherit; font: inherit; font-size: 13px; cursor: pointer; }
button.main { background: #7B6EF6; color: #0B0A12; font-weight: 700; } button:disabled { opacity: .4; cursor: default; }
.scroll { flex: 1; min-height: 0; overflow: auto; } .board { position: relative; background-image: radial-gradient(#252238 1px, transparent 1px); background-size: 20px 20px; }
.wires { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
path { fill: none; stroke: #7B6EF6; stroke-width: 2.5; pointer-events: stroke; cursor: pointer; }
.node { position: absolute; border-radius: 12px; background: #151423; box-shadow: inset 0 0 0 1px rgba(123,110,246,.3); padding-bottom: 8px; display: flex; flex-direction: column; gap: 6px; }
.head { position: relative; display: flex; align-items: center; padding: 8px 14px; cursor: move; touch-action: none; } .head b { flex: 1; font-size: 13px; }
.x { padding: 0 6px; background: transparent; color: #9B98B8; font-size: 16px; }
.dot { position: absolute; top: 11px; width: 14px; height: 14px; padding: 0; border-radius: 50%; background: #A79EFA; } .dot.in { left: -7px; } .dot.out { right: -7px; } .dot.on { background: #fff; }
textarea, select { margin: 0 10px; border: 0; border-radius: 8px; background: #1C1A2E; color: inherit; font: inherit; font-size: 13px; padding: 8px; resize: vertical; }
img { margin: 0 10px; border-radius: 8px; max-height: 180px; object-fit: contain; cursor: pointer; } .said { margin: 0 12px; font-size: 12px; color: #A9A6C6; max-height: 90px; overflow: auto; }
.note { margin: auto; color: #9B98B8; }
</style>
