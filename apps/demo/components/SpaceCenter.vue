<script setup lang="ts">
import { isDesign } from "~/proto/types";
// Contenu d'un widget de fichier : IDE (code), Lecteur (documents) ou Design (canevas).
import { computed, defineAsyncComponent, onBeforeUnmount, ref, watch } from "vue";
import { extOf, isCanvas } from "~/proto/workspace";
import ArtefactBar from "./editors/ArtefactBar.vue";
import GitBar from "./editors/GitBar.vue";
import KnowledgePanel from "./editors/KnowledgePanel.vue";

const CodeEditor = defineAsyncComponent(() => import("./editors/CodeEditor.vue"));
const DocEditor = defineAsyncComponent(() => import("./editors/DocEditor.vue"));
const TableEditor = defineAsyncComponent(() => import("./editors/TableEditor.vue"));
const DesignCanvas = defineAsyncComponent(() => import("./editors/DesignCanvas.vue"));
const AudioEditor = defineAsyncComponent(() => import("./editors/AudioEditor.vue"));
const ModelView = defineAsyncComponent(() => import("./editors/ModelView.vue"));
const PdfView = defineAsyncComponent(() => import("./editors/PdfView.vue"));
const FlowEditor = defineAsyncComponent(() => import("./editors/FlowEditor.vue"));
const VideoView = defineAsyncComponent(() => import("./editors/VideoView.vue"));
const ImageEditor = defineAsyncComponent(() => import("./editors/ImageEditor.vue"));
const SlidesView = defineAsyncComponent(() => import("./editors/SlidesView.vue"));
const props = defineProps<{ ws: any; mode: string }>();
const ws = props.ws;
const coding = computed(() => props.mode === "ide"), graphic = computed(() => props.mode === "design");
const knowledge = computed(() => ws.type === "Knowledge");

const PICTURES = ["png", "jpg", "jpeg", "gif", "webp", "svg"];
// Ces fichiers ne sont pas du texte : on les propose au téléchargement au lieu d'afficher des caractères illisibles.
const BINARY = ["zip", "gz", "tgz", "tar", "7z", "rar", "ppt", "doc", "xls", "odt", "ods", "exe", "dll", "so", "bin", "dmg", "apk", "msi", "iso", "sqlite", "db", "woff", "woff2", "ttf", "otf", "psd", "ai", "blend", "fbx", "mkv", "avi", "heic", "tiff", "parquet"];
const kindOf = (p: string) => {
  const x = extOf(p);
  if (isCanvas(p)) return "canvas";
  if (p.endsWith(".flow.json")) return "flow";
  if (BINARY.includes(x)) return "binary";
  if (PICTURES.includes(x) && !(x === "svg" && coding.value)) return "image";
  if (x === "pdf") return "pdf";
  if (["mp3", "wav", "ogg", "m4a", "flac", "aac"].includes(x)) return "audio";
  if (["mp4", "webm", "mov", "m4v"].includes(x)) return "video";
  if (["obj", "stl", "glb", "gltf"].includes(x) && !coding.value) return "model";
  if (x === "docx") return "docx";
  if (x === "pptx") return "slides";
  if (!coding.value && (x === "xlsx" || x === "csv")) return "table";
  if (x === "xlsx") return "table";
  if (!coding.value && x === "md") return "doc";
  return "code";
};
const folderOf = (p: string) => p.slice(0, Math.max(0, p.lastIndexOf("/")));
const kind = computed(() => (ws.open ? kindOf(ws.open) : ""));
const entry = computed(() => ws.entries.find((e: any) => e.path === ws.open));
const loaded = ref<{ path: string; text: string; sheets?: any[]; key: number } | null>(null);
const state = ref("");
let timer: any, pending: { what: string; body: any } | null = null, known = 0, serial = 0, saving = 0;

async function load() {
  const path = ws.open, k = kindOf(path || "x");
  loaded.value = null; state.value = "";
  if (!path) return;
  known = entry.value?.at ?? 0;
  try {
    // Un seul plan par dossier : les autres canevas y sont réunis avant l'ouverture.
    if (k === "canvas" && isDesign(ws.type)) {
      const r = await ws.post("gather", { folder: folderOf(path) });
      if (path !== ws.open) return;
      if (r?.path && r.path !== path) { ws.tabs = ws.tabs.filter((t: string) => t !== path); return ws.openFile(r.path); }
      known = entry.value?.at ?? 0;
    }
    if (k === "binary") return;
    let text = "", sheets: any[] | undefined;
    if (k === "code" || k === "doc" || k === "canvas" || k === "flow") text = await (await fetch(ws.raw(path) + `&t=${Date.now()}`)).text();
    if (k === "table") sheets = (await $fetch<any>("/api/ui/table", { query: ws.query({ path }) })).sheets;
    if (k === "docx") text = (await $fetch<any>("/api/ui/html", { query: ws.query({ path }) })).html;
    if (path === ws.open) loaded.value = { path, text, sheets, key: ++serial };
  } catch (e: any) { state.value = e.data?.message ?? e.message; }
}
async function flush() {
  clearTimeout(timer);
  const p = pending;
  if (!p) return;
  pending = null;
  saving++;
  const ok = await ws.post(p.what, p.body);
  saving--;
  if (p.body.path === ws.open) { known = entry.value?.at ?? known; state.value = ok ? "Enregistré" : "Non enregistré"; }
}
function queue(what: string, body: any) {
  pending = { what, body };
  state.value = "Enregistrement…";
  clearTimeout(timer);
  timer = setTimeout(flush, what === "write" ? 700 : 1500);
}
const change = (content: string) => loaded.value && queue("write", { path: loaded.value.path, content });
const changeDocx = (html: string) => loaded.value && queue("docx", { path: loaded.value.path, html });
const changeTable = (sheets: any[]) => loaded.value && queue("table", { path: loaded.value.path, sheets });
watch(() => ws.open, async () => { await flush(); load(); }, { immediate: true });
// Un agent a modifié le fichier ouvert : on le relit.
watch(() => entry.value?.at, (at) => { if (saving) return; if (at && known && at !== known && !pending) load(); else if (at && !known) known = at; });
onBeforeUnmount(flush);

// Un agent a ajouté un canevas dans le dossier ouvert : on le réunit au plan.
const siblings = computed(() => (isDesign(ws.type) && kind.value === "canvas" ? ws.entries.filter((e: any) => !e.folder && isCanvas(e.path) && folderOf(e.path) === folderOf(ws.open)).length : 0));
watch(siblings, async (n) => { if (n > 1 && loaded.value) { await flush(); load(); } });
// Un Space graphique a toujours son plan de travail ouvert.
let making = false;
watch(() => [ws.ready, ws.type, ws.open] as const, async () => {
  if (!ws.ready || !graphic.value || !isDesign(ws.type) || ws.open || making) return;
  const boards = ws.entries.filter((e: any) => isCanvas(e.path)).sort((a: any, b: any) => b.at - a.at);
  if (boards[0]) return ws.openFile(boards[0].path);
  making = true;
  await create("maquette.acrom", { content: JSON.stringify({ w: 1080, h: 1080, bg: "#ffffff", nodes: [] }) });
  making = false;
}, { immediate: true });

async function create(name: string, body: any, what = "write") {
  const r = await ws.post(what, { path: ws.dir ? `${ws.dir}/${name}` : name, ...body, fresh: true });
  if (r) ws.openFile(r.path);
}
// Space Knowledge : un lien [[titre]] ouvre le fichier visé, ou le crée s'il n'existe pas encore.
const norm = (s: string) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase().replace(/[\s_-]+/g, " ").trim();
async function makeNote(title: string) {
  const name = `${title.replace(/[\\/:*?"<>|]/g, "-")}.md`;
  const r = await ws.post("write", { path: ws.dir ? `${ws.dir}/${name}` : name, content: `# ${title}\n`, fresh: true });
  if (r) ws.openFile(r.path);
}
async function followLink(title: string) {
  await flush();
  const g = await $fetch<any>("/api/ui/knowledge/graph", { query: { project: ws.project } }).catch(() => null);
  const hit = g?.nodes.find((n: any) => [norm(n.title), norm(n.path.replace(/\.md$/i, "")), norm(n.path.slice(n.path.lastIndexOf("/") + 1).replace(/\.md$/i, ""))].includes(norm(title)));
  if (hit) ws.openFile(hit.path); else await makeNote(title);
}
const NEW = computed(() => knowledge.value
  ? [["+ Page Markdown", () => create("nouvelle-page.md", { content: "# Nouvelle page\n" })]] as const
  : coding.value
  ? [["+ Fichier", () => create("index.html", { content: "<!doctype html>\n<html lang=\"fr\">\n<body>\n  <h1>Bonjour</h1>\n</body>\n</html>\n" })]] as const
  : ws.type === "Communication"
  ? [["+ Brouillon", newDraft]] as const
  : ws.type === "Custom"
  ? [["+ Page web", () => create("index.html", { content: "<!doctype html>\n<html lang=\"fr\">\n<body>\n  <h1>Bonjour</h1>\n</body>\n</html>\n" })]] as const
  : ws.type === "Image" || ws.type === "Movie"
  ? [["+ Workflow", () => create("workflow.flow.json", { content: '{"nodes":[{"id":"texte-1","type":"texte","x":40,"y":40,"text":""},{"id":"image-1","type":"image","x":340,"y":40,"size":"1024x1024"}],"links":[["texte-1","image-1"]]}' })]] as const
  // Un Space de médias reçoit des fichiers : on n'y crée pas de document de bureau.
  : ["3D", "Movie", "Audio"].includes(ws.type) ? [] as const
  : [["+ Document Word", () => create("document.docx", { html: "<h1>Nouveau document</h1><p></p>" }, "docx")], ["+ Tableur Excel", () => create("tableau.xlsx", { sheets: [{ name: "Feuille 1", rows: [] }] }, "table")]] as const);
// La boîte mail : les messages arrivent en fichiers ; seul ce clic envoie un brouillon.
const mail = computed(() => ws.type === "Communication");
const draftOpen = computed(() => mail.value && !!ws.open && ws.open.startsWith("Brouillons/") && ws.open.endsWith(".md"));
const posting = ref(false), mailNote = ref("");
async function post(action: "sync" | "send") {
  if (action === "send" && !window.confirm(`Envoyer ${ws.open.split("/").pop()} maintenant ?`)) return;
  posting.value = true;
  mailNote.value = action === "sync" ? "Relève en cours…" : "Envoi en cours…";
  try {
    await flush();
    const r = await $fetch<any>(`/api/ui/mail/${action}`, { method: "POST", body: { project: ws.project, space: ws.space, path: ws.open || "" } });
    await ws.refresh();
    mailNote.value = action === "send" ? "Envoyé." : r.added.length ? `${r.added.length} nouveau(x) message(s).` : "Aucun nouveau message.";
    if (action === "send") ws.openFile(r.sent);
  } catch (e: any) {
    mailNote.value = e?.data?.message || "La boîte mail ne répond pas.";
  } finally {
    posting.value = false;
  }
}
async function newDraft() {
  const r = await ws.post("write", { path: "Brouillons/message.md", content: "À : \nObjet : \n\n", fresh: true });
  if (r) ws.openFile(r.path);
}
const importFiles = () => ws.pickFiles(async (files: File[]) => { const added = await ws.upload(files); if (added[0]) ws.openFile(added[0]); });

</script>
<template>
  <div class="editor">
    <GitBar v-if="coding" :ws="ws" />
    <div v-if="mail" class="mailbar">
      <button type="button" class="act" :disabled="posting" @click="post('sync')">Relever la boîte</button>
      <button type="button" class="act" @click="newDraft">+ Brouillon</button>
      <span role="status">{{ mailNote }}</span>
      <button v-if="draftOpen" type="button" class="act main" :disabled="posting" @click="post('send')">Envoyer</button>
    </div>
        <div v-if="!ws.open" class="empty">
          <template v-if="graphic && isDesign(ws.type)"><p>Ouverture du plan de travail…</p></template>
          <template v-else>
            <p>{{ ws.entries.some((e: any) => e.path !== 'SPACE.md') ? "Choisis un fichier à gauche." : coding ? "Importe le dossier de ton projet, ou crée un fichier." : ws.type === "Image" || ws.type === "Movie" ? "Importe une image ou une vidéo, ou crée un workflow." : "Importe tes documents (PDF, Word, Excel, CSV), ou crée-en un." }}</p>
            <div class="row">
              <button v-for="[label, make] in NEW" :key="label" type="button" class="act" @click="make">{{ label }}</button>
              <button type="button" class="act main" @click="importFiles">Importer des fichiers</button>
              <button v-if="coding" type="button" class="act main" @click="ws.pickFolder()">Importer un dossier</button>
            </div>
          </template>
        </div>
        <ImageEditor v-else-if="kind === 'image' && !['svg', 'gif'].includes(extOf(ws.open))" :key="ws.open" :ws="ws" :path="ws.open" />
        <div v-else-if="kind === 'image'" class="view"><img :src="ws.raw(ws.open)" :alt="ws.open" /></div>
        <PdfView v-else-if="kind === 'pdf'" :key="ws.open" :ws="ws" :path="ws.open" />
        <SlidesView v-else-if="kind === 'slides'" :key="ws.open" :ws="ws" :path="ws.open" />
        <AudioEditor v-else-if="kind === 'audio'" :key="ws.open" :ws="ws" :path="ws.open" />
        <VideoView v-else-if="kind === 'video'" :key="ws.open" :ws="ws" :path="ws.open" />
        <ModelView v-else-if="kind === 'model'" :key="ws.open" :ws="ws" :path="ws.open" />
        <div v-else-if="kind === 'binary'" class="empty"><p>Ce type de fichier ne s'ouvre pas encore ici.</p><a class="act main" :href="ws.raw(ws.open)" :download="ws.open.split('/').pop()">Télécharger</a></div>
        <template v-else-if="loaded">
          <FlowEditor v-if="kind === 'flow'" :key="'f' + loaded.key" :text="loaded.text" :path="loaded.path" :ws="ws" :flush="flush" @change="change" />
          <DesignCanvas v-else-if="kind === 'canvas'" :key="loaded.key" :text="loaded.text" :name="loaded.path" :ws="ws" @change="change" />
          <DocEditor v-else-if="kind === 'doc'" :key="'d' + loaded.key" :text="loaded.text" :wiki="knowledge" @change="change" @link="followLink" />
          <DocEditor v-else-if="kind === 'docx'" :key="'w' + loaded.key" :text="loaded.text" html @change="changeDocx" />
          <TableEditor v-else-if="kind === 'table'" :key="'t' + loaded.key" :sheets="loaded.sheets!" :csv="loaded.path.endsWith('.csv')" @change="changeTable" />
          <CodeEditor v-else :key="'c' + loaded.key" :text="loaded.text" :ext="extOf(loaded.path)" :line="ws.reveal?.path === loaded.path ? ws.reveal.line : 0" @change="(c: string) => { loaded!.text = c; change(c); }" />
        </template>
        <div v-else class="empty"><p>{{ state || "Ouverture…" }}</p></div>
    <KnowledgePanel v-if="knowledge" :ws="ws" :open="(p: string) => ws.openFile(p)" :create="makeNote" />
    <div v-if="ws.open" class="foot"><ArtefactBar :ws="ws" :before="flush" /><span aria-live="polite">{{ state }}</span><a :href="ws.raw(ws.open)" :download="ws.open.split('/').pop()">Télécharger</a></div>
  </div>
</template>
<style scoped>
.mailbar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 8px 12px; }
.mailbar span { flex: 1; min-width: 0; font-size: 13px; color: #9B98B8; }
.editor { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; position: relative; overflow: hidden; background: #0B0A12; }
.foot { display: flex; align-items: center; justify-content: flex-end; gap: 12px; padding: 3px 26px 3px 10px; font-size: 11.5px; color: #8C89A8; } .foot a { color: #A79EFA; text-decoration: none; }
.act { border: 0; border-radius: 9px; background: #1C1A2E; color: #E8E6F5; padding: 7px 13px; cursor: pointer; font-size: 13px; text-decoration: none; margin-bottom: 4px; } .act.main { background: #7B6EF6; color: #0B0A12; font-weight: 600; }
.empty { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 12px; color: #A9A6C6; text-align: center; padding: 20px; }
.row { display: flex; gap: 8px; flex-wrap: wrap; justify-content: center; }
.view { flex: 1; min-height: 0; overflow: auto; display: flex; padding: 20px; } .view img { margin: auto; max-width: 100%; max-height: 100%; object-fit: contain; }
.view video { margin: auto; max-width: 100%; max-height: 100%; }
.frame { flex: 1; min-height: 0; border: 0; width: 100%; }
</style>
