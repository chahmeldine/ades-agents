<script setup lang="ts">
// Plan de workflow : on glisse le fond pour se déplacer, la molette zoome, on tire un fil d'une sortie vers
// une entrée. « Lancer » montre l'avancement nœud par nœud. Le fichier est le même pour les agents.
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
const props = defineProps<{ text: string; path: string; ws: any; flush: () => Promise<void> }>();
const emit = defineEmits<{ change: [content: string] }>();
const ws = props.ws;
type Node = { id: string; type: string; x: number; y: number; [key: string]: any };

type Field = { key: string; label: string; kind: "area" | "text" | "number" | "select" | "file" | "space" | "back"; options?: [string, string][] };
const SIZES: [string, string][] = [["1024x1024", "Carré"], ["1536x1024", "Paysage"], ["1024x1536", "Portrait"]];
const KINDS: Record<string, { label: string; group: string; fields: Field[] }> = {
  texte: { label: "Texte", group: "Entrées", fields: [{ key: "text", label: "Texte", kind: "area" }] },
  liste: { label: "Liste (boucle)", group: "Entrées", fields: [{ key: "text", label: "Un élément par ligne : la suite tourne une fois par ligne", kind: "area" }] },
  fichier: { label: "Fichier", group: "Entrées", fields: [{ key: "file", label: "Fichier du Space", kind: "file" }] },
  ia: { label: "IA texte", group: "Créer", fields: [{ key: "text", label: "Consigne", kind: "area" }] },
  agent: { label: "Agent", group: "Créer", fields: [{ key: "space", label: "Space", kind: "space" }, { key: "text", label: "Mission", kind: "area" }] },
  image: { label: "Image générée", group: "Créer", fields: [{ key: "text", label: "Précisions", kind: "area" }, { key: "size", label: "Format", kind: "select", options: SIZES }] },
  visuel: { label: "Visuel composé", group: "Créer", fields: [{ key: "text", label: "Description", kind: "area" }, { key: "size", label: "Format", kind: "select", options: [["1080x1080", "Carré"], ["1280x720", "Paysage"], ["1080x1920", "Vertical"]] }] },
  retouche: { label: "Retouche", group: "Transformer", fields: [{ key: "op", label: "Retouche", kind: "select", options: [["gray", "Noir et blanc"], ["resize", "Redimensionner (largeur)"], ["rotate", "Tourner (degrés)"], ["flip", "Miroir"], ["brightness", "Luminosité"], ["contrast", "Contraste"], ["blur", "Flou"]] }, { key: "value", label: "Valeur", kind: "number" }] },
  montage: { label: "Montage", group: "Transformer", fields: [{ key: "text", label: "Titre", kind: "text" }, { key: "seconds", label: "Secondes par image", kind: "number" }, { key: "size", label: "Format vidéo", kind: "select", options: [["1280x720", "Paysage"], ["1080x1920", "Vertical"], ["1080x1080", "Carré"]] }, { key: "file", label: "Musique", kind: "file" }] },
  juge: { label: "Juge (refaire)", group: "Contrôler", fields: [{ key: "text", label: "Critère à tenir", kind: "area" }, { key: "back", label: "Sinon, recommencer à", kind: "back" }, { key: "max", label: "Essais au plus (6 max)", kind: "number" }] },
  document: { label: "Document", group: "Sortie", fields: [{ key: "format", label: "Format", kind: "select", options: [["docx", "Word"], ["pdf", "PDF"], ["pptx", "PowerPoint"], ["md", "Texte"]] }, { key: "text", label: "Titre ou introduction", kind: "text" }] },
  mail: { label: "Envoyer un mail", group: "Sortie", fields: [{ key: "to", label: "À", kind: "text" }, { key: "subject", label: "Objet", kind: "text" }, { key: "text", label: "Message (les entrées s'ajoutent)", kind: "area" }] },
};
const GROUPS = ["Entrées", "Créer", "Transformer", "Contrôler", "Sortie"];
const DEFAULTS: Record<string, any> = { image: { size: "1024x1024" }, visuel: { size: "1080x1080" }, retouche: { op: "gray" }, montage: { seconds: 3, size: "1280x720" }, document: { format: "docx" }, juge: { max: 3 } };
const W = 240;

let parsed: any = null;
try { parsed = JSON.parse(props.text); } catch { /* fichier illisible : on le dit, sans l'écraser */ }
const broken = !Array.isArray(parsed?.nodes);
const nodes = ref<Node[]>((broken ? [] : parsed.nodes).map((n: any, i: number) => ({ ...n, type: n.type === "ameliorer" ? "ia" : n.type, x: n.x ?? 40 + i * 290, y: n.y ?? 60 })));
const links = ref<[string, string][]>(broken ? [] : parsed.links ?? []);
const save = () => emit("change", JSON.stringify({ nodes: nodes.value, links: links.value }, null, 2));

// ---- le plan : déplacement et zoom ----
const view = ref({ x: 0, y: 0, z: 1 }), board = ref<HTMLElement>(), menu = ref(false), note = ref("");
const point = (e: PointerEvent | WheelEvent) => {
  const r = board.value!.getBoundingClientRect();
  return { x: (e.clientX - r.left - view.value.x) / view.value.z, y: (e.clientY - r.top - view.value.y) / view.value.z };
};
function zoom(factor: number, cx: number, cy: number) {
  const v = view.value, z = Math.min(2, Math.max(0.3, v.z * factor));
  view.value = { x: cx - ((cx - v.x) / v.z) * z, y: cy - ((cy - v.y) / v.z) * z, z };
}
function wheel(e: WheelEvent) {
  const r = board.value!.getBoundingClientRect();
  zoom(e.deltaY < 0 ? 1.1 : 1 / 1.1, e.clientX - r.left, e.clientY - r.top);
}
const zoomBy = (f: number) => zoom(f, board.value!.clientWidth / 2, board.value!.clientHeight / 2);

let drag: { n?: Node; dx: number; dy: number } | null = null;
const wire = ref<{ from: string; x: number; y: number } | null>(null);
function down(e: PointerEvent, n?: Node) {
  menu.value = false;
  const p = point(e);
  drag = n ? { n, dx: p.x - n.x, dy: p.y - n.y } : { dx: e.clientX - view.value.x, dy: e.clientY - view.value.y };
  board.value!.setPointerCapture(e.pointerId);
}
function pull(e: PointerEvent, n: Node) {
  wire.value = { from: n.id, ...point(e) };
  board.value!.setPointerCapture(e.pointerId);
}
function move(e: PointerEvent) {
  if (wire.value) Object.assign(wire.value, point(e));
  else if (drag?.n) { const p = point(e); drag.n.x = Math.round(p.x - drag.dx); drag.n.y = Math.round(p.y - drag.dy); }
  else if (drag) view.value = { ...view.value, x: e.clientX - drag.dx, y: e.clientY - drag.dy };
}
function up(e: PointerEvent) {
  if (wire.value) {
    const target = document.elementFromPoint(e.clientX, e.clientY)?.closest("[data-node]")?.getAttribute("data-node");
    if (target) link(wire.value.from, target);
    wire.value = null;
  } else if (drag?.n) save();
  drag = null;
}
function link(a: string, b: string) {
  if (a === b || links.value.some(([x, y]) => x === a && y === b)) return;
  if (before(a).has(b)) { note.value = "Pas de boucle par les fils : utilise un nœud « Juge » pour recommencer."; return; }
  links.value.push([a, b]);
  save();
}
function before(id: string, seen = new Set<string>()): Set<string> {
  for (const [a, b] of links.value) if (b === id && !seen.has(a)) { seen.add(a); before(a, seen); }
  return seen;
}

function add(type: string) {
  let n = 1;
  while (nodes.value.some((x) => x.id === `${type}-${n}`)) n++;
  const c = board.value!, v = view.value, shift = (nodes.value.length % 5) * 24;
  nodes.value.push({ id: `${type}-${n}`, type, x: Math.round((c.clientWidth / 2 - v.x) / v.z - W / 2 + shift), y: Math.round((c.clientHeight / 3 - v.y) / v.z + shift), ...DEFAULTS[type] });
  menu.value = false;
  save();
}
function remove(id: string) {
  nodes.value = nodes.value.filter((n) => n.id !== id);
  links.value = links.value.filter((l) => !l.includes(id));
  save();
}
const unlink = (i: number) => { links.value.splice(i, 1); save(); };

const at = (id: string) => nodes.value.find((n) => n.id === id);
const curve = (x1: number, y1: number, x2: number, y2: number) => { const bend = Math.max(50, Math.abs(x2 - x1) / 2); return `M${x1},${y1} C${x1 + bend},${y1} ${x2 - bend},${y2} ${x2},${y2}`; };
const wires = computed(() => links.value.map(([a, b], i) => {
  const s = at(a), t = at(b);
  return s && t ? { i, d: curve(s.x + W, s.y + 18, t.x, t.y + 18) } : null;
}).filter(Boolean) as { i: number; d: string }[]);
const loose = computed(() => { const s = wire.value && at(wire.value.from); return s ? curve(s.x + W, s.y + 18, wire.value!.x, wire.value!.y) : ""; });

const files = computed(() => ws.entries.filter((e: any) => !e.folder && e.path !== "SPACE.md" && !e.path.endsWith(".flow.json")).map((e: any) => e.path));
const spaces = computed(() => ws.names.spaces.filter((s: any) => s.type !== "Knowledge"));

// ---- exécution ----
type State = { state: string; values: string[] };
const states = ref<Record<string, State>>({}), busy = ref(false);
let timer: any, alive = true;
const query = () => ({ project: ws.project, space: ws.space, path: props.path });
const team = () => ({ projectName: ws.names.project || ws.project, spaces: ws.names.spaces.map((s: any) => ({ key: s.key, name: s.name, type: s.type, specs: s.specs || "" })) });
async function poll() {
  clearTimeout(timer);
  const r = await $fetch<any>("/api/ui/flow/state", { query: query() }).catch(() => null);
  if (!alive || !r) return;
  states.value = r.nodes;
  const was = busy.value;
  busy.value = r.running;
  if (r.running) { note.value = "En cours…"; timer = setTimeout(poll, 800); }
  else if (was) { note.value = r.error || "Terminé."; await ws.refresh(); }
}
async function run() {
  note.value = "";
  states.value = {};
  save();
  await props.flush();
  try {
    await $fetch("/api/ui/flow/run", { method: "POST", body: { ...query(), ...team() } });
    busy.value = true;
    poll();
  } catch (e: any) { note.value = e?.data?.message || "Le workflow n'a pas démarré."; }
}

// ---- répétition ----
type Rule = { id: string; instruction: string; minutes: number; enabled: boolean };
const rules = ref<Rule[]>([]), every = ref(60), repeating = ref(false);
const mine = computed(() => rules.value.filter((r) => r.instruction === `workflow:${props.path}`));
async function loadRules() { rules.value = await $fetch<Rule[]>("/api/ui/automations", { query: { project: ws.project, space: ws.space } }).catch(() => []); }
async function repeat() {
  const mails = nodes.value.filter((n) => n.type === "mail").map((n) => n.to).filter(Boolean);
  if (mails.length && !window.confirm(`Ce workflow enverra des mails à ${mails.join(", ")} à chaque fois. Continuer ?`)) return;
  save();
  await props.flush();
  const here = ws.names.spaces.find((s: any) => s.key === ws.space) ?? {};
  try {
    await $fetch("/api/ui/automations", { method: "POST", body: { action: "add", rule: { project: ws.project, project_name: ws.names.project || ws.project, space: ws.space, space_name: here.name || ws.space, space_type: here.type || ws.type, trigger: "every", filter: JSON.stringify(team()), minutes: Number(every.value) || 60, instruction: `workflow:${props.path}` } } });
    await loadRules();
  } catch (e: any) { note.value = e?.data?.message || "La répétition n'a pas été enregistrée."; }
}
async function stopRule(id: string) {
  await $fetch("/api/ui/automations", { method: "POST", body: { action: "delete", id } }).catch(() => null);
  await loadRules();
}

const kindOf = (v: string) => (/\.(png|jpe?g|webp|gif)$/i.test(v) ? "img" : /\.(mp4|webm|mov)$/i.test(v) ? "video" : /\.(mp3|wav|m4a|ogg)$/i.test(v) ? "audio" : files.value.includes(v) ? "file" : "text");
onMounted(() => {
  poll();
  loadRules();
});
onBeforeUnmount(() => { alive = false; clearTimeout(timer); });
</script>

<template>
  <div class="flow">
    <p v-if="broken" class="note">Ce workflow est illisible : ouvre-le comme texte ou demande à un agent de le corriger.</p>
    <template v-else>
      <div class="bar">
        <button type="button" :aria-expanded="menu" @click="menu = !menu">+ Nœud</button>
        <button type="button" :class="{ on: repeating || mine.length }" @click="repeating = !repeating">Répéter{{ mine.length ? ` (${mine.length})` : "" }}</button>
        <span role="status">{{ note }}</span>
        <button type="button" aria-label="Dézoomer" @click="zoomBy(1 / 1.2)">−</button>
        <button type="button" aria-label="Zoomer" @click="zoomBy(1.2)">+</button>
        <button type="button" class="main" :disabled="busy || !nodes.length" @click="run">{{ busy ? "En cours…" : "Lancer" }}</button>
      </div>
      <div v-if="repeating" class="repeat">
        <label>Toutes les <input v-model.number="every" type="number" min="1" max="10080" /> min</label>
        <button type="button" class="main" @click="repeat">Programmer</button>
        <span v-for="r in mine" :key="r.id" class="chip">Toutes les {{ r.minutes }} min{{ r.enabled ? "" : " (arrêtée : le workflow a changé)" }}<button type="button" aria-label="Supprimer la répétition" @click="stopRule(r.id)">×</button></span>
        <small>Tourne tant qu'ADES SYSTEM est ouvert. Si le workflow change, la répétition s'arrête.</small>
      </div>
      <div ref="board" class="board" :style="{ backgroundPosition: `${view.x}px ${view.y}px`, backgroundSize: `${20 * view.z}px ${20 * view.z}px` }" @pointerdown.self="down($event)" @pointermove="move" @pointerup="up" @wheel.prevent="wheel">
        <div v-if="menu" class="palette">
          <template v-for="g in GROUPS" :key="g">
            <b>{{ g }}</b>
            <button v-for="(k, type) in Object.fromEntries(Object.entries(KINDS).filter(([, k]) => k.group === g))" :key="type" type="button" @click="add(String(type))">{{ k.label }}</button>
          </template>
        </div>
        <p v-if="!nodes.length" class="note">Ajoute un nœud, puis tire un fil de sa sortie vers l'entrée du suivant.</p>
        <div class="world" :style="{ transform: `translate(${view.x}px, ${view.y}px) scale(${view.z})` }">
          <svg class="wires"><path v-for="w in wires" :key="w.i" :d="w.d" @click="unlink(w.i)"><title>Retirer ce fil</title></path><path v-if="loose" class="loose" :d="loose" /></svg>
          <div v-for="n in nodes" :key="n.id" class="node" :class="states[n.id]?.state?.replace(/ /g, '-')" :data-node="n.id" :style="{ left: n.x + 'px', top: n.y + 'px', width: W + 'px' }">
            <div class="head" @pointerdown.stop="down($event, n)">
              <span class="dot in" :aria-label="`Entrée de ${n.id}`"></span>
              <b>{{ KINDS[n.type]?.label ?? n.type }}</b>
              <small>{{ states[n.id]?.state ?? n.id }}</small>
              <button type="button" class="x" :aria-label="`Supprimer ${n.id}`" @pointerdown.stop @click="remove(n.id)">×</button>
              <button type="button" class="dot out" :aria-label="`Sortie de ${n.id}`" @pointerdown.stop.prevent="pull($event, n)"></button>
            </div>
            <label v-for="f in KINDS[n.type]?.fields ?? []" :key="f.key">
              <span>{{ f.label }}</span>
              <textarea v-if="f.kind === 'area'" v-model="n[f.key]" rows="3" :aria-label="`${f.label} de ${n.id}`" @change="save"></textarea>
              <input v-else-if="f.kind === 'text'" v-model="n[f.key]" :aria-label="`${f.label} de ${n.id}`" @change="save" />
              <input v-else-if="f.kind === 'number'" v-model.number="n[f.key]" type="number" :aria-label="`${f.label} de ${n.id}`" @change="save" />
              <select v-else v-model="n[f.key]" :aria-label="`${f.label} de ${n.id}`" @change="save">
                <template v-if="f.kind === 'select'"><option v-for="[v, l] in f.options" :key="v" :value="v">{{ l }}</option></template>
                <template v-else-if="f.kind === 'file'"><option value="">Aucun</option><option v-for="p in files" :key="p" :value="p">{{ p }}</option></template>
                <template v-else-if="f.kind === 'space'"><option value="">Ce Space</option><option v-for="s in spaces" :key="s.key" :value="s.key">{{ s.name }}</option></template>
                <template v-else><option value="">Ne pas recommencer</option><option v-for="id in before(n.id)" :key="id" :value="id">{{ id }}</option></template>
              </select>
            </label>
            <div v-if="states[n.id]?.values.length" class="out-values">
              <template v-for="(v, i) in states[n.id]!.values" :key="i">
                <img v-if="kindOf(v) === 'img'" :src="ws.raw(v)" :alt="v" @click="ws.openFile(v)" />
                <video v-else-if="kindOf(v) === 'video'" :src="ws.raw(v)" controls></video>
                <audio v-else-if="kindOf(v) === 'audio'" :src="ws.raw(v)" controls></audio>
                <button v-else-if="kindOf(v) === 'file'" type="button" @click="ws.openFile(v)">{{ v }}</button>
                <p v-else>{{ v }}</p>
              </template>
            </div>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped>
.flow { flex: 1; min-height: 0; display: flex; flex-direction: column; color: #E8E6F5; }
.bar, .repeat { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 8px 12px; } .bar span { flex: 1; min-width: 0; font-size: 13px; color: #9B98B8; }
.repeat { font-size: 13px; background: #100F1A; } .repeat input { width: 80px; } .repeat small { color: #8C89A8; }
.chip { display: inline-flex; align-items: center; gap: 4px; background: #252238; border-radius: 8px; padding: 2px 4px 2px 10px; }
button { border: 0; border-radius: 8px; padding: 6px 11px; background: #1C1A2E; color: inherit; font: inherit; font-size: 13px; cursor: pointer; }
button.main { background: #7B6EF6; color: #0B0A12; font-weight: 700; } button.on { background: #252238; color: #D9D5FF; } button:disabled { opacity: .4; cursor: default; }
.board { flex: 1; min-height: 0; position: relative; overflow: hidden; touch-action: none; cursor: grab; background-image: radial-gradient(#252238 1px, transparent 1px); }
.world { position: absolute; left: 0; top: 0; width: 0; height: 0; transform-origin: 0 0; }
.palette { position: absolute; z-index: 3; left: 12px; top: 8px; max-height: calc(100% - 16px); overflow: auto; background: #151423; border-radius: 12px; padding: 8px; display: flex; flex-direction: column; gap: 3px; width: 190px; box-shadow: 0 12px 40px rgba(0,0,0,.5); }
.palette b { font-size: 11px; color: #8C89A8; padding: 6px 6px 2px; } .palette button { text-align: left; }
.wires { position: absolute; left: 0; top: 0; width: 1px; height: 1px; overflow: visible; }
path { fill: none; stroke: #7B6EF6; stroke-width: 2.5; pointer-events: stroke; cursor: pointer; } .loose { stroke-dasharray: 6 5; pointer-events: none; }
.node { position: absolute; border-radius: 12px; background: #151423; box-shadow: inset 0 0 0 1px rgba(123,110,246,.3); padding-bottom: 9px; display: flex; flex-direction: column; gap: 6px; cursor: default; }
.node.en-cours { box-shadow: 0 0 0 2px #A79EFA, 0 0 24px rgba(123,110,246,.6); } .node.fait { box-shadow: inset 0 0 0 2px #7B6EF6; }
.node.échec, .node.à-refaire { box-shadow: 0 0 0 2px #D9D5FF; }
.head { position: relative; display: flex; align-items: center; gap: 6px; padding: 9px 14px 3px; cursor: move; touch-action: none; } .head b { font-size: 13px; } .head small { flex: 1; text-align: right; font-size: 11px; color: #8C89A8; }
.x { padding: 0 4px; background: transparent; color: #9B98B8; font-size: 16px; }
.dot { position: absolute; top: 11px; width: 15px; height: 15px; padding: 0; border-radius: 50%; background: #A79EFA; } .dot.in { left: -8px; } .dot.out { right: -8px; cursor: crosshair; touch-action: none; }
label { display: flex; flex-direction: column; gap: 3px; padding: 0 10px; font-size: 11px; color: #8C89A8; }
textarea, select, input { width: 100%; border: 0; border-radius: 8px; background: #1C1A2E; color: #E8E6F5; font: inherit; font-size: 13px; padding: 7px 8px; resize: vertical; box-sizing: border-box; }
.out-values { display: flex; flex-direction: column; gap: 6px; padding: 0 10px; max-height: 240px; overflow: auto; }
.out-values img, .out-values video { width: 100%; border-radius: 8px; max-height: 180px; object-fit: contain; cursor: pointer; } .out-values audio { width: 100%; }
.out-values p { margin: 0; font-size: 12px; color: #A9A6C6; white-space: pre-wrap; }
.note { margin: auto; position: absolute; left: 50%; top: 45%; transform: translate(-50%, -50%); color: #9B98B8; text-align: center; width: 80%; }
</style>
