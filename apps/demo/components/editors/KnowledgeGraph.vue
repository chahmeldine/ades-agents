<script setup lang="ts">
// Le graphe des notes du projet, l'écran d'accueil du Space Knowledge : glisser, zoomer, survoler une note pour voir ses liens, cliquer pour l'ouvrir.
import ForceGraph from "force-graph";
import { onBeforeUnmount, onMounted, ref, shallowRef, watch } from "vue";
import { build, type Dot, type Edge } from "~/proto/graph";
const props = defineProps<{ ws: any; open: (path: string) => void; show: (space: string, path: string) => void }>();
const host = ref<HTMLElement>(), failed = ref(false), dots = shallowRef<Dot[]>([]);
let graph: any = null, observer: ResizeObserver, over = "", near = new Set<string>(), mine = false;

/** Tout le graphe à l'écran, tant que la personne n'a pas bougé la vue. */
function fit() {
  if (mine || !graph || !dots.value.length) return;
  graph.zoomToFit(0, 70);
  if (graph.zoom() > 1.6) graph.zoom(1.6);
}
function point(path: string) {
  over = path;
  near = new Set(path ? [path] : []);
  for (const { source, target } of (graph?.graphData().links ?? []) as Edge[]) { if (source.path === path) near.add(target.path); if (target.path === path) near.add(source.path); }
  graph?.nodeColor(graph.nodeColor()); // redessine, même à l'arrêt
}
const touches = (e: Edge) => e.source.path === over || e.target.path === over;
const short = (t: string) => (t.length > 28 ? `${t.slice(0, 27)}…` : t);
function disc(g: CanvasRenderingContext2D, n: Dot, r: number, color: string) { g.fillStyle = color; g.beginPath(); g.arc(n.x!, n.y!, r, 0, 7); g.fill(); }
// Les images citées se voient dans le graphe ; les autres fichiers sont de petits points.
const faces = new Map<string, HTMLImageElement>();
function face(n: Dot) {
  if (!n.file || !/\.(png|jpe?g|gif|webp|svg)$/i.test(n.path)) return null;
  let img = faces.get(n.path);
  if (!img) { img = new Image(); img.onload = () => graph?.nodeColor(graph.nodeColor()); img.src = `/api/ui/raw?${new URLSearchParams({ project: props.ws.project, ...n.file })}`; faces.set(n.path, img); }
  return img.complete && img.naturalWidth ? img : null;
}
const go = (n: Dot) => (n.file ? props.show(n.file.space, n.file.path) : props.open(n.path));
function paint(n: Dot, g: CanvasRenderingContext2D) {
  const live = n.path === over;
  g.globalAlpha = over && !near.has(n.path) ? 0.22 : 1;
  disc(g, n, n.r + 8, live ? "rgba(123,110,246,.5)" : "rgba(123,110,246,.13)");
  const img = face(n);
  disc(g, n, n.r, img ? "#DCDAE8" : live ? "#FFFFFF" : n.file ? "#6C6890" : "#A79EFA");
  if (img) {
    const k = (n.r * 1.4) / Math.max(img.naturalWidth, img.naturalHeight), w = img.naturalWidth * k, h = img.naturalHeight * k;
    g.drawImage(img, n.x! - w / 2, n.y! - h / 2, w, h);
  }
  g.globalAlpha = 1;
}
/** Les titres, par-dessus tout : ceux que l'on regarde puis les plus reliés d'abord. Un titre qui en couvrirait un autre attend qu'on zoome. */
function titles(g: CanvasRenderingContext2D, zoom: number) {
  const taken: number[][] = [], rank = (n: Dot) => (n.path === over ? 1e3 : near.has(n.path) ? 500 : 0) + (n.file ? 0 : n.r);
  g.textAlign = "center";
  for (const n of [...dots.value].sort((a, b) => rank(b) - rank(a))) {
    const live = n.path === over, close = near.has(n.path);
    if (n.x === undefined || (!close && zoom <= (n.file ? 1.1 : 0.45))) continue;
    const text = short(n.title), y = n.y! + n.r + 14 / zoom;
    g.font = `${live ? 600 : 400} ${12 / zoom}px "DM Sans", sans-serif`;
    const w = g.measureText(text).width / 2 + 3 / zoom, box = [n.x! - w, y - 12 / zoom, n.x! + w, y + 4 / zoom] as const;
    if (!live && taken.some((t) => box[0] < t[2]! && box[2] > t[0]! && box[1] < t[3]! && box[3] > t[1]!)) continue;
    taken.push([...box]);
    g.globalAlpha = over && !close ? 0.22 : 1; g.fillStyle = live ? "#FFFFFF" : "#C7C4DE";
    g.fillText(text, n.x!, y);
  }
  g.globalAlpha = 1;
}
async function load() {
  const raw = await $fetch<any>("/api/ui/knowledge/graph", { query: { project: props.ws.project } }).catch(() => null);
  failed.value = !raw;
  if (!raw || !graph) return;
  const made = build(raw, dots.value);
  dots.value = made.nodes;
  graph.graphData(made);
}
onMounted(() => {
  const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
  graph = new ForceGraph(host.value!)
    .backgroundColor("rgba(0,0,0,0)").minZoom(0.15).maxZoom(4).nodeLabel(() => "")
    .warmupTicks(calm ? 300 : 30).cooldownTicks(calm ? 0 : 300)
    .nodeCanvasObject((n: any, g) => paint(n, g)).onRenderFramePost((g, zoom) => titles(g, zoom))
    .nodePointerAreaPaint((n: any, color, g) => disc(g, n, n.r + 8, color))
    .linkColor((l: any) => (!over ? "rgba(167,158,250,.28)" : touches(l) ? "rgba(167,158,250,.95)" : "rgba(167,158,250,.07)")).linkWidth(1.2)
    .onNodeHover((n: any) => point(n?.path ?? "")).onNodeClick((n: any) => go(n))
    // Une note lâchée reprend sa place dans l'ensemble, comme avant.
    .onNodeDragEnd((n: any) => { n.fx = n.fy = undefined; })
    .onEngineTick(fit).onEngineStop(fit);
  graph.d3Force("charge")?.strength(-260);
  graph.d3Force("link")?.distance(95);
  observer = new ResizeObserver(() => { const b = host.value!; if (b.clientWidth) { graph.width(b.clientWidth).height(b.clientHeight); fit(); } });
  observer.observe(host.value!);
  // Une note créée, supprimée ou modifiée change les liens : on relit.
  watch(() => props.ws.entries.map((e: any) => `${e.path}@${e.at}`).join(), load, { immediate: true });
});
onBeforeUnmount(() => { observer?.disconnect(); graph?._destructor(); graph = null; });
</script>
<template>
  <div class="graphe" role="group" aria-label="Graphe des notes" @pointerdown.capture="mine = true" @wheel.capture="mine = true">
    <div ref="host" class="host"></div>
    <!-- Le dessin n'est pas lisible au clavier ni par un lecteur d'écran : les mêmes notes, en boutons invisibles. -->
    <button v-for="n in dots" :key="n.path" type="button" class="lu" @focus="point(n.path)" @blur="point('')" @click="go(n)">Ouvrir {{ n.title }}</button>
    <p v-if="failed">Le graphe ne s'est pas chargé.</p>
  </div>
</template>
<style scoped>
.graphe { flex: 1; min-height: 0; width: 100%; position: relative; overflow: hidden; user-select: none; background: radial-gradient(circle at 50% 45%, #15132A, #0B0A12 70%); }
.host { position: absolute; inset: 0; }
.lu { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); border: 0; padding: 0; }
p { position: absolute; inset: 0; display: grid; place-items: center; margin: 0; color: #A9A6C6; font-size: 14px; pointer-events: none; }
</style>
