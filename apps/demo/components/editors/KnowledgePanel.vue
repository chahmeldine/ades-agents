<script setup lang="ts">
// Le moteur du Space Knowledge : ce que cite le fichier ouvert, ce qui le cite, ce qui reste à créer, et le graphe des liens.
import { computed, ref, watch } from "vue";
import MemoryPanel from "./MemoryPanel.vue";
const props = defineProps<{ ws: any; open: (path: string) => void; create: (title: string) => void }>();
const ws = props.ws;
const links = ref<{ out: any[]; back: any[]; broken: string[] }>({ out: [], back: [], broken: [] });
const graph = ref<{ nodes: any[]; edges: any[] } | null>(null);
const showGraph = ref(false);
// Publier : la documentation part en ligne, avec une adresse à partager. Le Space se met à jour seul depuis les autres Spaces.
const site = ref<{ url?: string; token?: string }>({});
const acromUrl = ref("");
const choosing = ref(false);
const busy = ref("");
const note = ref("");
async function loadSite() {
  site.value = await $fetch<any>("/api/ui/knowledge/published", { query: { project: ws.project } }).catch(() => ({}));
  // Derrière la porte d'entrée, l'adresse publique porte l'identifiant de l'espace ; sans elle, c'est l'adresse directe.
  const lieu = site.value.token ? await $fetch<any>("/_porte/lieu").catch(() => null) : null;
  acromUrl.value = site.value.token ? `${location.origin}${lieu?.id ? `/d/${lieu.id}.${site.value.token}/` : `/docs/${site.value.token}/`}` : "";
}
async function publish(target: "acrom" | "vercel") {
  choosing.value = false; busy.value = "publish"; note.value = "";
  try {
    const r = await $fetch<any>("/api/ui/knowledge/publish", { method: "POST", body: { project: ws.project, target } });
    note.value = r.ok ? "En ligne" : r.detail;
    await ws.refresh();
    await loadSite();
  } catch (e: any) { note.value = e.data?.message ?? e.message; } finally { busy.value = ""; }
}
void loadSite();
async function load() {
  if (!ws.open || !/\.md$/i.test(ws.open)) return void (links.value = { out: [], back: [], broken: [] });
  const r = await $fetch<any>("/api/ui/knowledge/links", { query: { project: ws.project, path: ws.open } }).catch(() => null);
  if (r && ws.open) links.value = r;
}
async function loadGraph() {
  graph.value = await $fetch<any>("/api/ui/knowledge/graph", { query: { project: ws.project } }).catch(() => null);
}
// Un fichier créé ou modifié change les liens : on relit.
watch(() => [ws.open, ws.entries.map((e: any) => e.at).join()], () => { void load(); if (showGraph.value) void loadGraph(); }, { immediate: true });
watch(showGraph, (on) => { if (on) void loadGraph(); });
// Placement simple, sans bibliothèque : les fichiers sur un cercle, ceux qui ont le plus de liens au centre.
const W = 560, H = 300;
const placed = computed(() => {
  const nodes = (graph.value?.nodes ?? []).slice().sort((a, b) => b.out.length + b.back.length - (a.out.length + a.back.length));
  const n = nodes.length, pos: Record<string, { x: number; y: number }> = {};
  nodes.forEach((nd, i) => { pos[nd.path] = i === 0 && n > 2 ? { x: W / 2, y: H / 2 } : { x: W / 2 + Math.cos((2 * Math.PI * i) / Math.max(1, n)) * (W / 2 - 70), y: H / 2 + Math.sin((2 * Math.PI * i) / Math.max(1, n)) * (H / 2 - 34) }; });
  return { nodes, pos };
});
const short = (t: string) => (t.length > 18 ? `${t.slice(0, 17)}…` : t);
</script>
<template>
  <div class="kp" :class="{ large: showGraph }">
    <div class="bar">
      <button type="button" :disabled="!!busy" @click="choosing = !choosing">{{ busy === "publish" ? "Je publie…" : "Publier la documentation" }}</button>
      <template v-if="choosing"><span>Où la publier ?</span><button type="button" @click="publish('acrom')">Adresse d'ADÈS</button><button type="button" @click="publish('vercel')">Vercel</button></template>
      <a v-if="acromUrl" :href="acromUrl" target="_blank" rel="noopener">{{ acromUrl }}</a>
      <a v-if="site.url" :href="site.url" target="_blank" rel="noopener">{{ site.url }}</a>
      <span v-if="note">{{ note }}</span>
    </div>
    <div v-if="ws.open && /\.md$/i.test(ws.open)" class="row">
      <div class="col"><b>Cite</b><button v-for="l in links.out" :key="l.path" type="button" @click="open(l.path)">{{ l.title }}</button><i v-if="!links.out.length">rien</i></div>
      <div class="col"><b>Cité par</b><button v-for="l in links.back" :key="l.path" type="button" @click="open(l.path)">{{ l.title }}</button><i v-if="!links.back.length">rien</i></div>
      <div v-if="links.broken.length" class="col"><b>À créer</b><button v-for="t in links.broken" :key="t" type="button" class="new" @click="create(t)">+ {{ t }}</button></div>
      <button type="button" class="g" :class="{ on: showGraph }" @click="showGraph = !showGraph">Graphe</button>
    </div>
    <svg v-if="showGraph && graph" :viewBox="`0 0 ${W} ${H}`" class="graph" role="img" aria-label="Graphe des liens entre les fichiers">
      <line v-for="(e, i) in graph.edges" :key="i" :x1="placed.pos[e.from]?.x" :y1="placed.pos[e.from]?.y" :x2="placed.pos[e.to]?.x" :y2="placed.pos[e.to]?.y" stroke="#7B6EF6" stroke-opacity=".5" />
      <g v-for="n in placed.nodes" :key="n.path" class="node" :class="{ me: n.path === ws.open }" @click="open(n.path)">
        <circle :cx="placed.pos[n.path]?.x" :cy="placed.pos[n.path]?.y" :r="5 + Math.min(8, n.back.length * 2)" />
        <text :x="placed.pos[n.path]?.x" :y="(placed.pos[n.path]?.y ?? 0) + 20" text-anchor="middle">{{ short(n.title) }}</text>
      </g>
    </svg>
    <p v-if="showGraph && graph && !graph.nodes.length" class="hint">Aucun fichier pour l'instant.</p>
    <MemoryPanel :ws="ws" />
    <p class="hint">Écris [[titre]] pour lier un fichier. Un clic sur un lien l'ouvre.</p>
  </div>
</template>
<style scoped>
.kp { border-top: 1px solid rgba(123,110,246,.16); padding: 8px 14px; background: #100F1A; color: #C7C4DE; font-size: 12.5px; max-height: 42%; overflow: auto; }
.kp.large { flex: 0 0 72%; max-height: 72%; } .kp.large .col { flex-direction: row; flex-wrap: wrap; align-items: center; }
.bar { display: flex; gap: 10px; align-items: center; flex-wrap: wrap; margin-bottom: 8px; } .bar button { border: 0; background: #7B6EF6; color: #0B0A12; border-radius: 7px; padding: 4px 10px; cursor: pointer; font-size: 12.5px; font-weight: 600; } .bar button:disabled { opacity: .5; cursor: default; } .bar a { color: #A79EFA; } .bar span { color: #8C89A8; }
.row { display: flex; gap: 22px; align-items: flex-start; flex-wrap: wrap; }
.col { display: flex; flex-direction: column; gap: 3px; min-width: 120px; } .col b { font-size: 11px; letter-spacing: .04em; text-transform: uppercase; color: #8C89A8; } .col i { color: #6F6C8C; }
.col button, .g { border: 0; background: #1C1A2E; color: #E8E6F5; border-radius: 7px; padding: 3px 9px; cursor: pointer; text-align: left; font-size: 12.5px; }
.col button.new { background: transparent; color: #A79EFA; padding-left: 0; } .g { margin-left: auto; } .g.on { background: #7B6EF6; color: #0B0A12; }
.graph { width: 100%; max-height: 300px; margin-top: 8px; background: #0B0A12; border-radius: 8px; }
.node circle { fill: #A79EFA; cursor: pointer; } .node.me circle { fill: #7B6EF6; stroke: #D9D5FF; stroke-width: 2; } .node text { fill: #C7C4DE; font-size: 11px; cursor: pointer; }
.hint { margin: 6px 0 0; color: #6F6C8C; font-size: 11.5px; }
</style>
