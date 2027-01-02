<script setup lang="ts">
import { isDesign } from "~/proto/types";
// Contenu d'un widget de fichier : IDE (code), Lecteur (documents) ou Design (canevas).
import { computed, defineAsyncComponent, onBeforeUnmount, ref, watch } from "vue";
import { extOf, isCanvas } from "~/proto/workspace";
import { STARTERS } from "./editors/sculta";
import { isSound } from "./editors/timeline";
import { fileOf, peekOf } from "./editors/wiki";
import Crumbs from "./editors/Crumbs.vue";
import Peek from "./editors/Peek.vue";
import SpaceHome from "./SpaceHome.vue";
import ArtefactBar from "./editors/ArtefactBar.vue";
import KnowledgeGraph from "./editors/KnowledgeGraph.vue";
import KnowledgePanel from "./editors/KnowledgePanel.vue";

const CodeEditor = defineAsyncComponent(() => import("./editors/CodeEditor.vue"));
const DocEditor = defineAsyncComponent(() => import("./editors/DocEditor.vue"));
const TableEditor = defineAsyncComponent(() => import("./editors/TableEditor.vue"));
const DesignCanvas = defineAsyncComponent(() => import("./editors/DesignCanvas.vue"));
const SoundStudio = defineAsyncComponent(() => import("./editors/SoundStudio.vue"));
const ModelStudio = defineAsyncComponent(() => import("./editors/ModelStudio.vue"));
const PdfView = defineAsyncComponent(() => import("./editors/PdfView.vue"));
const FlowEditor = defineAsyncComponent(() => import("./editors/FlowEditor.vue"));
const SvgFile = defineAsyncComponent(() => import("./editors/SvgFile.vue"));
const ImageEditor = defineAsyncComponent(() => import("./editors/ImageEditor.vue"));
const MovieStudio = defineAsyncComponent(() => import("./editors/MovieStudio.vue"));
const MailApp = defineAsyncComponent(() => import("./editors/MailApp.vue"));
const PageView = defineAsyncComponent(() => import("./editors/PageView.vue"));
const SlidesView = defineAsyncComponent(() => import("./editors/SlidesView.vue"));
const props = defineProps<{ ws: any; mode: string }>();
const ws = props.ws;
const coding = computed(() => props.mode === "ide" || (props.mode === "home" && ws.type === "Coding")), graphic = computed(() => props.mode === "design");
const knowledge = computed(() => ws.type === "Knowledge");

const PICTURES = ["png", "jpg", "jpeg", "gif", "webp", "svg", "psd"];
// Ces fichiers ne sont pas du texte : on les propose au téléchargement au lieu d'afficher des caractères illisibles.
const BINARY = ["zip", "gz", "tgz", "tar", "7z", "rar", "ppt", "doc", "xls", "odt", "ods", "exe", "dll", "so", "bin", "dmg", "apk", "msi", "iso", "sqlite", "db", "woff", "woff2", "ttf", "otf", "ai", "blend", "fbx", "mkv", "avi", "heic", "tiff", "parquet"];
const kindOf = (p: string) => {
  const x = extOf(p);
  if (isCanvas(p)) return "canvas";
  if (p.endsWith(".flow.json")) return "flow";
  if (p.endsWith(".montage.json")) return "montage";
  if (BINARY.includes(x)) return "binary";
  if (x === "svg" && !coding.value) return "svg";
  if (PICTURES.includes(x) && x !== "svg") return "image";
  if (x === "pdf") return "pdf";
  if (["mp3", "wav", "ogg", "m4a", "flac", "aac"].includes(x)) return "audio";
  if (["mp4", "webm", "mov", "m4v"].includes(x)) return "video";
  if (["obj", "stl", "glb", "gltf"].includes(x) && !coding.value) return "model";
  if (x === "docx") return "docx";
  if (ws.type === "Custom" && (x === "html" || x === "htm")) return "page";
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
    if (k === "code" || k === "page" || k === "doc" || k === "canvas" || k === "flow" || k === "montage" || k === "svg") text = await (await fetch(ws.raw(path) + `&t=${Date.now()}`)).text();
    if (k === "table") sheets = (await $fetch<any>("/api/ui/table", { query: ws.query({ path }) })).sheets;
    if (k === "docx") text = (await $fetch<any>("/api/ui/html", { query: ws.query({ path }) })).html;
    // Un son ou une vidéo s'ouvre dans son studio ; les retouches vont dans « nom-retouche.montage.json », jamais dans le fichier d'origine.
    if (k === "audio" || k === "video") {
      const sketch = path.replace(/\.[^.]+$/, "-retouche.montage.json"), had = ws.entries.some((e: any) => e.path === sketch);
      text = had ? await (await fetch(ws.raw(sketch) + `&t=${Date.now()}`)).text() : JSON.stringify({ clips: [{ file: path }] });
      if (path === ws.open) loaded.value = { path: sketch, text, key: ++serial };
      return;
    }
    if (path === ws.open) loaded.value = { path, text, sheets, key: ++serial };
    flaw.value = "";
    if (path === ws.open && /\.sculta$/i.test(path) && !model.value && text.trim()) await sculpt(path);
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
  if (p.body.path === ws.open || p.body.path === loaded.value?.path) { known = entry.value?.at ?? known; state.value = ok ? "Enregistré" : "Non enregistré"; }
  if (ok && /\.sculta$/i.test(p.body.path)) await sculpt(p.body.path);
}
// Space 3D : un script « .sculta » donne un modèle « .glb ». Il est refait à chaque enregistrement.
const modelOf = (p: string) => p.replace(/\.sculta$/i, ".glb");
const model = computed(() => (/\.sculta$/i.test(ws.open) ? ws.entries.find((e: any) => e.path === modelOf(ws.open)) : null));
const flaw = ref("");
async function sculpt(path: string) {
  state.value = "Fabrication du modèle…";
  let wrong = "";
  try { await $fetch("/api/ui/media/sculta", { method: "POST", body: { project: ws.project, space: ws.space, path } }); } catch (e: any) { wrong = e.data?.message ?? e.message; }
  await ws.refresh();
  if (path === ws.open) { flaw.value = wrong; state.value = wrong ? "Modèle non refait" : "Modèle à jour"; }
}
function queue(what: string, body: any) {
  pending = { what, body };
  state.value = "Enregistrement…";
  clearTimeout(timer);
  timer = setTimeout(flush, /\.sculta$/i.test(body.path) ? 200 : what === "write" ? 700 : 1500);
}
const change = (content: string) => loaded.value && queue("write", { path: loaded.value.path, content });
const changeDocx = (html: string) => loaded.value && queue("docx", { path: loaded.value.path, html });
const changeTable = (sheets: any[]) => loaded.value && queue("table", { path: loaded.value.path, sheets });
watch(() => ws.open, async () => { await flush(); load(); }, { immediate: true });
// Un agent a modifié le fichier ouvert : on le relit.
watch(() => entry.value?.at, (at) => { if (saving) return; if (at && known && at !== known && !pending) load(); else if (at && !known) known = at; });
onBeforeUnmount(flush);
ws.settle = flush;

// Un agent a ajouté un canevas dans le dossier ouvert : on le réunit au plan.
const siblings = computed(() => (isDesign(ws.type) && kind.value === "canvas" ? ws.entries.filter((e: any) => !e.folder && isCanvas(e.path) && folderOf(e.path) === folderOf(ws.open)).length : 0));
watch(siblings, async (n) => { if (n > 1 && loaded.value) { await flush(); load(); } });
const board = () => create("maquette.acrom", { content: JSON.stringify({ w: 1080, h: 1080, bg: "#ffffff", nodes: [] }) });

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
// Une image, une vidéo ou un son se regarde sur place ; un bouton mène à son Space.
const peek = ref<{ space: string; path: string } | null>(null);
watch(() => [ws.open, ws.space], () => { peek.value = null; });
function showFile(space: string, path: string) { if (peekOf(path)) peek.value = { space, path }; else ws.openIn(space, path); }
async function followLink(title: string) {
  await flush();
  // Un fichier cité s'ouvre dans le Space qui le tient.
  const file = fileOf(title);
  if (file && ws.names.spaces.some((s: any) => s.key === file.space)) return showFile(file.space, file.path);
  const g = await $fetch<any>("/api/ui/knowledge/graph", { query: { project: ws.project } }).catch(() => null);
  const hit = g?.nodes.find((n: any) => [norm(n.title), norm(n.path.replace(/\.md$/i, "")), norm(n.path.slice(n.path.lastIndexOf("/") + 1).replace(/\.md$/i, ""))].includes(norm(title)));
  if (hit) ws.openFile(hit.path); else await makeNote(title);
}
// Les pages proposées en tapant « [[ ».
const notePages = async () => (await $fetch<any>("/api/ui/knowledge/graph", { query: { project: ws.project } }).catch(() => null))?.nodes.filter((n: any) => n.path !== ws.open) ?? [];
// Les fichiers des autres Spaces qu'une note montre, sans les copier.
const spaceFiles = {
  list: () => $fetch<any[]>("/api/ui/knowledge/files", { query: { project: ws.project } }).catch(() => []),
  raw: (space: string, path: string) => `/api/ui/raw?${new URLSearchParams({ project: ws.project, space, path, v: String(ws.version) })}`,
  name: (space: string) => ws.names.spaces.find((s: any) => s.key === space)?.name ?? space,
};
// Les valeurs que la note cite, lues dans leur fichier d'origine.
async function factValues(refs: { space: string; path: string; fact: string }[]) {
  const out: Record<string, string> = {};
  const files = new Map(refs.map((r) => [`${r.space}:${r.path}`, r]));
  await Promise.all([...files].map(async ([file, r]) => {
    if (r.path.startsWith("art_")) {
      for (const one of refs.filter((x) => x.path === r.path && x.space === r.space)) {
        const [f] = await $fetch<any[]>("/api/ui/fact", { query: { project: ws.project, id: `${one.path}#${one.fact}` } }).catch(() => []);
        if (f) out[`${file}#${one.fact}`] = String(f.value);
      }
      return;
    }
    const same = ws.entries.filter((e: any) => !e.folder && e.path.split("/").pop() === r.path);
    const path = !r.space && !ws.entries.some((e: any) => e.path === r.path) && same.length === 1 ? same[0].path : r.path;
    const art = await $fetch<any>("/api/ui/artefact", { query: ws.query({ path, ...(r.space ? { space: r.space } : {}) }) }).catch(() => null);
    for (const f of art?.facts ?? []) if (f.status !== "retired") out[`${file}#${f.name}`] = String(f.value);
  }));
  return out;
}
const workflow = () => create("workflow.flow.json", { content: JSON.stringify({ nodes: [{ id: "texte-1", type: "texte", x: 40, y: 60, text: "" }, { id: "ia-1", type: "ia", x: 340, y: 60, text: "" }], links: [["texte-1", "ia-1"]] }, null, 2) });
const hasNotes = computed(() => knowledge.value && ws.entries.some((e: any) => /\.md$/i.test(e.path) && e.path !== "SPACE.md"));
const NEW = computed(() => knowledge.value
  ? [["+ Page Markdown", () => create("nouvelle-page.md", { content: "# Nouvelle page\n" })]] as const
  : coding.value
  ? [["+ Fichier", () => create("index.html", { content: "<!doctype html>\n<html lang=\"fr\">\n<body>\n  <h1>Bonjour</h1>\n</body>\n</html>\n" })]] as const
  : ws.type === "Communication"
  ? [] as const
  : isDesign(ws.type)
  ? [["+ Plan de travail", board]] as const
  : ws.type === "Custom"
  ? [["+ Page web", () => create("index.html", { content: "<!doctype html>\n<html lang=\"fr\">\n<body>\n  <h1>Bonjour</h1>\n</body>\n</html>\n" })]] as const
  // Un Space de médias reçoit des fichiers : on n'y crée pas de document de bureau.
  : ["Image", "3D", "Movie", "Audio"].includes(ws.type) ? [] as const
  : [["+ Document Word", () => create("document.docx", { html: "<h1>Nouveau document</h1><p></p>" }, "docx")], ["+ Tableur Excel", () => create("tableau.xlsx", { sheets: [{ name: "Feuille 1", rows: [] }] }, "table")]] as const);
// La messagerie occupe le Space Communication ; un fichier qui n'est pas un message s'ouvre normalement.
const mail = computed(() => ws.type === "Communication");
const mailing = computed(() => mail.value && (!ws.open || /^(Reçus|Brouillons|Envoyés)\/.*\.md$/.test(ws.open)));
const montage = () => create("montage.montage.json", { content: JSON.stringify(ws.type === "Audio" ? { clips: [] } : { size: "1280x720", clips: [] }, null, 2) });
const model3d = () => create(`${STARTERS[0]![0]}.sculta`, { content: STARTERS[0]![1] });
const sounding = computed(() => { try { return isSound(JSON.parse(loaded.value?.text ?? ""), ws.type); } catch { return ws.type === "Audio"; } });
// Un workflow se crée dans tout Space, sauf Knowledge.
const MAKE = computed(() => (knowledge.value ? NEW.value : [...NEW.value, ...(["Movie", "Audio", "Image"].includes(ws.type) ? [["+ Montage", montage] as const] : ws.type === "3D" ? [["+ Modèle 3D", model3d] as const] : []), ["+ Workflow", workflow] as const]));
const importFiles = () => ws.pickFiles(async (files: File[]) => { const added = await ws.upload(files); if (added[0]) ws.openFile(added[0]); });

</script>
<template>
  <div :class="['editor', { plein: ws.full, courrier: mail && ws.full, design: graphic && isDesign(ws.type) && !ws.open }]">
    <KnowledgePanel v-if="knowledge" :ws="ws" :open="(p: string) => ws.openFile(p)" :create="makeNote" :before="flush" :state="state">
      <button v-if="hasNotes" type="button" class="plain" @click="NEW[0]?.[1]()">+ Nouvelle note</button>
    </KnowledgePanel>
    <Crumbs v-if="knowledge && ws.open" :ws="ws" :open="(p: string) => ws.openFile(p)" />
    <Crumbs v-else-if="ws.open && !ws.full && ['Office', 'Coding', 'Custom'].includes(ws.type)" :ws="ws" :open="(p: string) => ws.openFile(p)" :space="spaceFiles.name(ws.space)" />
    <Peek v-if="peek" :path="peek.path" :src="spaceFiles.raw(peek.space, peek.path)" :space="spaceFiles.name(peek.space)" @close="peek = null" @go="ws.openIn(peek.space, peek.path)" />
    <MailApp v-if="mailing" :ws="ws" />
        <div v-else-if="!ws.open && hasNotes" class="notes">
          <KnowledgeGraph :ws="ws" :open="(p: string) => ws.openFile(p)" :show="showFile" />
        </div>
        <div v-else-if="!ws.open && knowledge" class="empty">
          <p>Importe tes documents, ou crée une page.</p>
          <div class="row">
            <button v-for="[label, make] in MAKE" :key="label" type="button" class="act" @click="make">{{ label }}</button>
            <button type="button" class="act main" @click="importFiles">Importer des fichiers</button>
          </div>
        </div>
        <SpaceHome v-else-if="mode === 'home' || (!ws.open && (ws.full || graphic))" :ws="ws" :make="MAKE" />
        <div v-else-if="!ws.open" class="empty"><p>Choisis un fichier à gauche.</p></div>
        <ImageEditor v-else-if="kind === 'image' && extOf(ws.open) !== 'gif'" :key="ws.open" :ws="ws" :path="ws.open" />
        <div v-else-if="kind === 'image'" class="view"><img :src="ws.raw(ws.open)" :alt="ws.open" /></div>
        <PdfView v-else-if="kind === 'pdf'" :key="ws.open" :ws="ws" :path="ws.open" />
        <SlidesView v-else-if="kind === 'slides'" :key="ws.open" :ws="ws" :path="ws.open" />
        <ModelStudio v-else-if="kind === 'model'" :key="ws.open" :ws="ws" :path="ws.open" />
        <div v-else-if="kind === 'binary'" class="empty"><p>Ce type de fichier ne s'ouvre pas encore ici.</p><a class="act main" :href="ws.raw(ws.open)" :download="ws.open.split('/').pop()">Télécharger</a></div>
        <template v-else-if="loaded">
          <component :is="kind === 'audio' || (kind === 'montage' && sounding) ? SoundStudio : MovieStudio" v-if="['montage', 'audio', 'video'].includes(kind)" :key="'m' + loaded.key" :text="loaded.text" :path="loaded.path" :ws="ws" :flush="flush" @change="change" />
          <PageView v-else-if="kind === 'page'" :key="'p' + loaded.key" :ws="ws" :path="loaded.path" :text="loaded.text" @change="change" />
          <FlowEditor v-else-if="kind === 'flow'" :key="'f' + loaded.key" :text="loaded.text" :path="loaded.path" :ws="ws" :flush="flush" @change="change" />
          <DesignCanvas v-else-if="kind === 'canvas'" :key="loaded.key" :text="loaded.text" :name="loaded.path" :ws="ws" @change="change" />
          <SvgFile v-else-if="kind === 'svg'" :key="'v' + loaded.key" :text="loaded.text" :src="ws.raw(ws.open)" :name="loaded.path" @change="change" />
          <DocEditor v-else-if="kind === 'doc'" :key="'d' + loaded.key" :text="loaded.text" :wiki="knowledge" :pages="knowledge ? notePages : undefined" :values="knowledge ? factValues : undefined" :files="knowledge ? spaceFiles : undefined" @change="change" @link="followLink" />
          <DocEditor v-else-if="kind === 'docx'" :key="'w' + loaded.key" :text="loaded.text" html @change="changeDocx" />
          <TableEditor v-else-if="kind === 'table'" :key="'t' + loaded.key" :sheets="loaded.sheets!" :csv="loaded.path.endsWith('.csv')" @change="changeTable" />
          <ModelStudio v-else-if="/\.sculta$/i.test(loaded.path)" :key="'s' + loaded.key" :ws="ws" :path="model?.path ?? ''" :at="model?.at" :script="loaded.text" :flaw="flaw" @change="change" />
          <CodeEditor v-else :key="'c' + loaded.key" :text="loaded.text" :ext="extOf(loaded.path)" :line="ws.reveal?.path === loaded.path ? ws.reveal.line : 0" @change="(c: string) => { loaded!.text = c; change(c); }" />
        </template>
        <div v-else class="empty"><p>{{ state || "Ouverture…" }}</p></div>
    <div v-if="ws.open && !mailing && !knowledge" class="foot"><ArtefactBar :ws="ws" :before="flush" /><span aria-live="polite">{{ state }}</span><a :href="ws.raw(ws.open)" :download="ws.open.split('/').pop()">Télécharger</a></div>
  </div>
</template>
<style scoped>
.editor { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; position: relative; overflow: hidden; background: #0B0A12; }
.foot { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 2px 12px; padding: 3px 26px 3px 10px; font-size: 11.5px; color: #8C89A8; } .foot a { color: #A79EFA; text-decoration: none; }
.act { border: 0; border-radius: 9px; background: #1C1A2E; color: #E8E6F5; padding: 7px 13px; cursor: pointer; font-size: 13px; text-decoration: none; margin-bottom: 4px; } .act.main { background: #7B6EF6; color: #0B0A12; font-weight: 600; }
.empty { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 12px; color: #A9A6C6; text-align: center; padding: 20px; }
.notes { position: relative; flex: 1; min-height: 0; display: flex; }
.plain { border: 0; border-radius: 7px; background: transparent; color: #C7C4DE; padding: 4px 8px; font: inherit; cursor: pointer; white-space: nowrap; } .plain:hover { background: #1C1A2E; }
.row { display: flex; gap: 8px; flex-wrap: wrap; justify-content: center; }
.view { flex: 1; min-height: 0; overflow: auto; display: flex; padding: 20px; } .view img { margin: auto; max-width: 100%; max-height: 100%; object-fit: contain; }
.frame { flex: 1; min-height: 0; border: 0; width: 100%; }
</style>
