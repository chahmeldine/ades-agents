<script setup lang="ts">
// Traitement de texte : Markdown (.md) ou Word (.docx, échangé en HTML).
import Image from "@tiptap/extension-image";
import { TaskItem, TaskList } from "@tiptap/extension-list";
import { TableKit } from "@tiptap/extension-table";
import { Placeholder } from "@tiptap/extensions";
import StarterKit from "@tiptap/starter-kit";
import { EditorContent, useEditor } from "@tiptap/vue-3";
import { Decoration, DecorationSet } from "@tiptap/pm/view";
import { Markdown } from "tiptap-markdown";
import { nextTick, onBeforeUnmount, ref, watch } from "vue";
import { asked, BLOCKS, linkTo, matching, type Asked, type Page } from "./menu";
import MarkdownIt from "markdown-it";
import { fileOf, filesIn, fromEditor, isPicture, onlyFiles, peekOf, refKey, refsIn, toEditor } from "./wiki";

const props = defineProps<{ text: string; html?: boolean; wiki?: boolean; pages?: () => Promise<Page[]>; values?: (refs: ReturnType<typeof refsIn>) => Promise<Record<string, string>>; files?: { list: () => Promise<{ space: string; spaceName: string; path: string }[]>; raw: (space: string, path: string) => string; name: (space: string) => string } }>();
const emit = defineEmits<{ change: [content: string]; link: [title: string] }>();
// Les liens [[titre]] d'un Space Knowledge : un clic ouvre le fichier visé.
const WIKI = /\[\[([^[\]|\n]{1,300})(?:\|([^[\]\n]{1,300}))?\]\]/g;
function wikiAt(text: string, at: number) {
  WIKI.lastIndex = 0;
  for (let m = WIKI.exec(text); m; m = WIKI.exec(text)) if (at >= m.index && at <= m.index + m[0].length) return m[1]!.trim();
  return "";
}
/** Le fichier d'un autre Space, montré là où il est cité : une image, un texte mis en forme ou du code. Un clic ouvre l'original. */
function card(space: string, path: string, big: boolean) {
  const make = (tag: string, name: string, text = "") => Object.assign(document.createElement(tag), { className: name, textContent: text });
  const box = make("span", `carte ${big ? "grand" : "petit"}`), url = props.files!.raw(space, path), file = path.split("/").pop()!, md = /\.(md|txt)$/i.test(path);
  box.contentEditable = "false"; box.title = peekOf(path) ? "Voir en grand" : `Ouvrir dans ${props.files!.name(space)}`;
  const lost = () => { box.classList.add("perdu"); box.replaceChildren(make("span", "nom", `${file} : introuvable`)); };
  if (isPicture(path)) { const img = document.createElement("img"); img.alt = file; img.loading = "lazy"; img.onerror = lost; img.src = url; box.append(img); }
  else if (big) {
    box.classList.add("large");
    const body = make(md ? "div" : "pre", "corps");
    box.append(body);
    // Le HTML écrit dans le fichier cité reste du texte (html: false).
    fetch(url).then((r) => (r.ok ? r.text() : Promise.reject())).then((t) => { if (md) body.innerHTML = new MarkdownIt({ html: false }).render(t.slice(0, 20_000)); else body.textContent = t.slice(0, 6_000); }).catch(lost);
  }
  box.append(make("span", "nom", file));
  if (big) box.append(make("span", "ou", props.files!.name(space)));
  box.addEventListener("mousedown", (e) => { if (e.button === 0 && !(e.target as HTMLElement).closest("a")) { e.preventDefault(); emit("link", `${space}:${path}`); } });
  box.addEventListener("click", (e) => e.preventDefault());
  return box;
}
// Comme Obsidian : on lit le titre seul ; les crochets réapparaissent quand le curseur est dans le lien.
const wikiProps = {
  decorations: (state: any) => {
    const marks: Decoration[] = [], { from: start, to: end } = state.selection;
    state.doc.descendants((node: any, pos: number) => {
      if (!node.isText) return;
      if (/^⟦auto:(start|end)⟧$/.test(node.text)) return void marks.push(Decoration.inline(pos, pos + node.text.length, { class: "wiki-hide" }));
      // Une valeur partagée se lit en clair ; son écriture revient quand le curseur est dessus.
      for (const r of refsIn(node.text)) {
        const from = pos + r.from, to = pos + r.to, value = shown[refKey(r)];
        if (value === undefined || (editing && start <= to && end >= from)) continue;
        marks.push(Decoration.widget(from, () => Object.assign(document.createElement("span"), { className: "fact", textContent: value, title: `Valeur de ${r.path}` }), { key: refKey(r) + value }), Decoration.inline(from, to, { class: "wiki-hide" }));
      }
      if (props.files) for (const f of filesIn(node.text)) {
        const from = pos + f.from, to = pos + f.to;
        if (editing && start <= to && end >= from) { marks.push(Decoration.inline(from, to, { class: "wiki-raw" })); continue; }
        const $p = state.doc.resolve(from), big = $p.depth === 1 && onlyFiles($p.parent.textContent);
        marks.push(Decoration.widget(from, () => card(f.space, f.path, big), { key: `${f.space}:${f.path}:${big}`, stopEvent: () => true }), Decoration.inline(from, to, { class: "wiki-hide" }));
      }
      WIKI.lastIndex = 0;
      for (let m = WIKI.exec(node.text); m; m = WIKI.exec(node.text)) {
        const from = pos + m.index, to = from + m[0].length;
        if (editing && start <= to && end >= from) { marks.push(Decoration.inline(from, to, { class: "wiki-raw" })); continue; }
        const label = from + (m[2] ? m[0].indexOf("|") + 1 : 2);
        marks.push(Decoration.inline(from, label, { class: "wiki-hide" }), Decoration.inline(label, to - 2, { class: fileOf(m[1]!) ? "wiki ailleurs" : "wiki" }), Decoration.inline(to - 2, to, { class: "wiki-hide" }));
      }
    });
    return DecorationSet.create(state.doc, marks);
  },
  handleDOMEvents: {
    focus: () => ((editing = true), false),
    blur: () => ((editing = false), false),
    // Dès l'appui : ensuite le curseur entre dans le lien et son écriture complète prend sa place.
    mousedown: (view: any, event: MouseEvent) => {
      const label = (event.target as HTMLElement).closest(".wiki");
      if (!label || event.button !== 0) return false;
      const $p = view.state.doc.resolve(view.posAtDOM(label, 0)), title = wikiAt($p.parent.textContent, $p.parentOffset + 1);
      if (!title) return false;
      event.preventDefault();
      emit("link", title);
      return true;
    },
  },
  handleKeyDown: (_: any, event: KeyboardEvent) => {
    const m = menu.value;
    if (!m || event.isComposing) return false;
    if (event.key === "Escape") { shut = m.at; menu.value = null; return true; }
    if (event.key === "Enter" || event.key === "Tab") { choose(m.rows[m.on]!); return true; }
    const way = event.key === "ArrowDown" ? 1 : event.key === "ArrowUp" ? -1 : 0;
    if (!way) return false;
    m.on = (m.on + way + m.rows.length) % m.rows.length;
    void nextTick(() => scroll.value?.querySelector(".propose .on")?.scrollIntoView({ block: "nearest" }));
    return true;
  },
  handleClick: (view: any, pos: number, event: MouseEvent) => {
    if (!event.ctrlKey && !event.metaKey) return false;
    const $p = view.state.doc.resolve(pos), title = wikiAt($p.parent.textContent, $p.parentOffset);
    if (title) emit("link", title);
    return !!title;
  },
};
let editing = false;
let shown: Record<string, string> = {};
const editor = useEditor({
  content: props.html ? props.text : toEditor(props.text),
  extensions: [StarterKit, TableKit, Image.configure({ allowBase64: true }), ...(props.html ? [] : [Markdown.configure({ transformPastedText: true }), TaskList, TaskItem.configure({ nested: true })]), ...(props.wiki ? [Placeholder.configure({ placeholder: "Écris, « / » pour un bloc, « [[ » pour un lien, « {{ » pour une image" })] : [])],
  editorProps: props.wiki ? wikiProps : {},
  onUpdate: ({ editor }) => emit("change", props.html ? editor.getHTML() : fromEditor((editor.storage as any).markdown.getMarkdown())),
});
// Les valeurs citées sont lues à l'ouverture, puis quand le texte change.
let reading: any;
async function readValues() {
  if (!props.values || !editor.value) return;
  const found = await props.values(refsIn(editor.value.getText()));
  if (!editor.value || editor.value.isDestroyed) return;
  shown = found;
  editor.value.view.dispatch(editor.value.state.tr.setMeta("addToHistory", false));
}
// Comme Notion : pas de barre fixe, la mise en forme apparaît au-dessus du texte sélectionné.
const scroll = ref<HTMLElement>(), bubble = ref<{ left: number; top: number } | null>(null);
function place() {
  const e = editor.value, box = scroll.value;
  if (!props.wiki || !e || !box || e.state.selection.empty || !e.isFocused) return void (bubble.value = null);
  const at = e.view.coordsAtPos(e.state.selection.from), r = box.getBoundingClientRect(), zoom = r.width / box.offsetWidth || 1;
  const top = (at.top - r.top) / zoom + box.scrollTop;
  bubble.value = { left: Math.max(8, Math.min((at.left - r.left) / zoom, box.offsetWidth - 300)), top: top > 52 ? top - 44 : top + 30 };
}
// En tapant « / » ou « [[ », les choix s'ouvrent sous le curseur.
interface Row { name: string; pic?: string; side?: string; run: (c: any) => any }
const menu = ref<{ left: number; top: number; at: number; length: number; kind: Asked["kind"]; rows: Row[]; on: number } | null>(null);
let shut = -1, pages: Page[] | null = null, others: { space: string; spaceName: string; path: string }[] | null = null;
function suggest() {
  const e = editor.value, box = scroll.value;
  if (!e || !box) return;
  const { $from, empty } = e.state.selection;
  const want = empty && e.isFocused && !$from.parent.type.spec.code ? asked($from.parent.textBetween(0, $from.parentOffset, "\n", "\ufffc")) : null;
  if (!want) { shut = -1; pages = null; others = null; return void (menu.value = null); }
  const at = $from.pos - want.length;
  if (shut === at) return;
  let rows: Row[];
  if (want.kind === "bloc") rows = matching(BLOCKS, want.query, (b) => [b.name, ...b.words]);
  else if (want.kind === "fichier") {
    if (!props.files) return void (menu.value = null);
    if (!others) { others = []; void props.files.list().then((found) => { others = found; suggest(); }); }
    // Les images d'abord : c'est surtout elles qu'on vient chercher.
    const found = matching(others, want.query, (f) => [f.path.split("/").pop()!, f.path, f.spaceName]).sort((a, b) => Number(isPicture(b.path)) - Number(isPicture(a.path)));
    rows = found.slice(0, 40).map((f) => ({ name: f.path.split("/").pop()!, side: f.spaceName, pic: isPicture(f.path) ? props.files!.raw(f.space, f.path) : "", run: (c) => c.insertContent({ type: "text", text: `{{${f.space}:${f.path}}} ` }) }));
  }
  else {
    if (!pages) { pages = []; void props.pages?.().then((found) => { pages = found; suggest(); }); }
    const typed = want.query.trim(), found = matching(pages, typed, (p) => [p.title, p.path]);
    rows = found.slice(0, 30).map((p) => ({ name: p.title, run: (c) => c.insertContent({ type: "text", text: linkTo(p) + " " }) }));
    if (typed && !found.some((p) => p.title.toLowerCase() === typed.toLowerCase())) rows.push({ name: `Nouvelle page « ${typed} »`, run: (c) => c.insertContent({ type: "text", text: `[[${typed}]] ` }) });
  }
  if (!rows.length) return void (menu.value = null);
  const c = e.view.coordsAtPos(at), r = box.getBoundingClientRect(), zoom = r.width / box.offsetWidth || 1, height = Math.min(280, rows.length * 34 + 8);
  const under = (c.bottom - r.top) / zoom + 6, top = under + height > box.clientHeight ? (c.top - r.top) / zoom - height - 6 : under;
  const same = menu.value?.at === at && menu.value.rows.length === rows.length;
  menu.value = { left: Math.max(8, Math.min((c.left - r.left) / zoom, box.offsetWidth - 260)), top: Math.max(0, top) + box.scrollTop, at, length: want.length, kind: want.kind, rows, on: same ? menu.value!.on : 0 };
}
function choose(row: Row) {
  const e = editor.value, m = menu.value;
  if (!e || !m) return;
  menu.value = null;
  row.run(e.chain().focus().deleteRange({ from: m.at, to: m.at + m.length })).run();
}
watch(editor, (e) => {
  if (!e || !props.wiki) return;
  e.on("transaction", suggest); e.on("blur", () => (menu.value = null));
  e.on("selectionUpdate", place); e.on("focus", place); e.on("blur", () => (bubble.value = null));
  e.on("update", () => { clearTimeout(reading); reading = setTimeout(readValues, 600); });
  void readValues();
}, { immediate: true });
onBeforeUnmount(() => clearTimeout(reading));
const TOOLS = [
  ["G", "Gras", (c: any) => c.toggleBold(), "bold"], ["I", "Italique", (c: any) => c.toggleItalic(), "italic"],
  ["T1", "Titre", (c: any) => c.toggleHeading({ level: 1 }), "heading", { level: 1 }], ["T2", "Sous-titre", (c: any) => c.toggleHeading({ level: 2 }), "heading", { level: 2 }],
  ["• Liste", "Liste", (c: any) => c.toggleBulletList(), "bulletList"], ["1. Liste", "Liste numérotée", (c: any) => c.toggleOrderedList(), "orderedList"],
  ["❝", "Citation", (c: any) => c.toggleBlockquote(), "blockquote"], ["↶", "Annuler", (c: any) => c.undo(), ""], ["↷", "Rétablir", (c: any) => c.redo(), ""],
] as const;
const apply = (f: (c: any) => any) => f(editor.value!.chain().focus()).run();
</script>
<template>
  <div v-if="!wiki" class="bar" role="toolbar" aria-label="Mise en forme">
    <button v-for="[label, title, f, mark, attrs] in TOOLS" :key="title" type="button" :title="title" :class="{ on: mark && editor?.isActive(mark, attrs) }" @click="apply(f)">{{ label }}</button>
  </div>
  <div ref="scroll" :class="['scroll', { note: wiki }]">
    <EditorContent :editor="editor" class="page" />
    <div v-if="bubble" class="bar bubble" role="toolbar" aria-label="Mise en forme" :style="{ left: bubble.left + 'px', top: bubble.top + 'px' }" @mousedown.prevent>
      <button v-for="[label, title, f, mark, attrs] in TOOLS.slice(0, 7)" :key="title" type="button" :title="title" :class="{ on: mark && editor?.isActive(mark, attrs) }" @click="apply(f)">{{ label }}</button>
    </div>
    <div v-if="menu" class="propose" role="listbox" :aria-label="{ page: 'Pages', bloc: 'Blocs', fichier: 'Fichiers des Spaces' }[menu.kind]" :style="{ left: menu.left + 'px', top: menu.top + 'px' }" @mousedown.prevent>
      <button v-for="(row, i) in menu.rows" :key="i" type="button" role="option" tabindex="-1" :aria-selected="i === menu.on" :class="{ on: i === menu.on }" @mousemove="menu.on = i" @click="choose(row)"><img v-if="row.pic" :src="row.pic" alt="" loading="lazy" /><span>{{ row.name }}</span><i v-if="row.side">{{ row.side }}</i></button>
    </div>
  </div>
</template>
<style scoped>
.bar { display: flex; gap: 4px; padding: 8px 14px; border-bottom: 1px solid rgba(123,110,246,.16); }
.bar button { min-width: 34px; padding: 5px 9px; border: 0; border-radius: 8px; background: #1C1A2E; color: #E8E6F5; cursor: pointer; font-weight: 600; }
.bar button.on { background: #7B6EF6; color: #0B0A12; }
.scroll { flex: 1; min-height: 0; overflow: auto; padding: 20px; }
.page { max-width: 780px; margin: 0 auto; min-height: 100%; background: #F3F2FA; color: #1A1830; border-radius: 6px; padding: 40px 52px; line-height: 1.65; }
.page :deep(table) { border-collapse: collapse; } .page :deep(td), .page :deep(th) { border: 1px solid #B9B6D3; padding: 6px 9px; } .page :deep(img) { max-width: 100%; }
.page :deep(.ProseMirror) { outline: none; min-height: 360px; }
.page :deep(.wiki) { color: #5B4BD6; text-decoration: underline; text-decoration-style: dotted; cursor: pointer; }
/* La note remplit l'écran, sur le fond de l'application. */
.note { position: relative; padding: 0; }
.note .page { max-width: 760px; min-height: 0; background: transparent; color: #E8E6F5; border-radius: 0; padding: 28px clamp(22px, 7%, 64px) 80px; font-size: 15.5px; line-height: 1.65; }
.note .page :deep(h1) { font-size: 30px; line-height: 1.25; margin: 0 0 18px; } .note .page :deep(h2) { font-size: 21px; margin: 32px 0 8px; } .note .page :deep(h3) { font-size: 17px; margin: 24px 0 6px; }
.note .page :deep(p) { margin: 6px 0; } .note .page :deep(ul), .note .page :deep(ol) { margin: 6px 0; padding-left: 24px; } .note .page :deep(li p) { margin: 3px 0; }
.note .page :deep(hr) { border: 0; border-top: 1px solid rgba(232,230,245,.12); margin: 28px 0; }
.note .page :deep(blockquote) { margin: 10px 0; padding-left: 14px; border-left: 3px solid #7B6EF6; }
.note .page :deep(code) { background: #1C1A2E; border-radius: 5px; padding: 1px 5px; font-size: .88em; } .note .page :deep(pre) { background: #151423; border-radius: 10px; padding: 14px; overflow: auto; } .note .page :deep(pre code) { background: none; padding: 0; }
.note .page :deep(table) { width: 100%; margin: 12px 0; table-layout: fixed; } .note .page :deep(td), .note .page :deep(th) { border-color: rgba(232,230,245,.14); text-align: left; padding: 7px 10px; } .note .page :deep(th) { background: rgba(232,230,245,.04); }
.note .page :deep(a), .note .page :deep(.wiki), .note .page :deep(.wiki-raw) { color: #A79EFA; text-decoration-style: solid; text-underline-offset: 3px; text-decoration-color: rgba(167,158,250,.4); }
.bubble { position: absolute; z-index: 20; gap: 2px; padding: 4px; border: 0; border-radius: 10px; background: #252238; box-shadow: 0 8px 24px rgba(0,0,0,.45); white-space: nowrap; } .bubble button { background: transparent; }
.propose { position: absolute; z-index: 21; width: 250px; max-height: 280px; box-sizing: border-box; overflow: auto; padding: 4px; border-radius: 10px; background: #252238; box-shadow: 0 8px 24px rgba(0,0,0,.45); }
.propose button { display: flex; align-items: center; gap: 8px; width: 100%; box-sizing: border-box; height: 34px; padding: 0 10px; border: 0; border-radius: 7px; background: transparent; color: #E8E6F5; font: inherit; font-size: 14px; text-align: left; cursor: pointer; } .propose span { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } .propose i { flex: 0 1 auto; max-width: 45%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-style: normal; font-size: 12px; color: #9A97B5; } .propose img { flex: none; width: 24px; height: 24px; object-fit: contain; border-radius: 4px; background: #DCDAE8; } .propose button.on { background: rgba(232,230,245,.1); }
.page :deep(ul[data-type="taskList"]) { list-style: none; padding-left: 2px; } .page :deep(ul[data-type="taskList"] li) { display: flex; gap: 9px; align-items: flex-start; } .page :deep(ul[data-type="taskList"] li > div) { flex: 1; min-width: 0; }
.page :deep(ul[data-type="taskList"] input) { width: 16px; height: 16px; margin: 6px 0 0; accent-color: #7B6EF6; cursor: pointer; } .page :deep(li[data-checked="true"] > div > p) { opacity: .55; text-decoration: line-through; }
.page :deep(p.is-editor-empty:first-child)::before, .page :deep(p.is-empty)::before { content: attr(data-placeholder); float: left; height: 0; color: #6F6C8C; pointer-events: none; }
/* Un fichier cité, montré depuis son Space. */
.page :deep(.carte) { display: inline-flex; cursor: pointer; vertical-align: top; color: #C7C4DE; font-size: 13px; line-height: 1.4; }
.page :deep(.carte.petit) { align-items: center; gap: 6px; padding: 1px 7px; border-radius: 7px; background: #1C1A2E; } .page :deep(.petit img) { width: 18px; height: 18px; object-fit: contain; border-radius: 3px; background: #DCDAE8; }
.page :deep(.carte.grand) { flex-direction: column; width: 168px; margin: 0 10px 12px 0; padding: 8px; box-sizing: border-box; border-radius: 12px; background: #151423; } .page :deep(.carte.large) { width: 100%; margin-right: 0; } .page :deep(.carte:hover) { background: #252238; }
.page :deep(.grand img) { width: 100%; height: 118px; object-fit: contain; border-radius: 8px; background: repeating-conic-gradient(#DCDAE8 0 25%, #CBC9DA 0 50%) 0 0 / 16px 16px; }
.page :deep(.grand .nom) { margin-top: 7px; color: #E8E6F5; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } .page :deep(.ou) { font-size: 12px; color: #9A97B5; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } .page :deep(.perdu) { opacity: .7; }
.page :deep(.corps) { max-height: 340px; overflow: auto; } .note .page :deep(pre.corps) { margin: 0; padding: 10px 12px; background: #0B0A12; color: #D9D5FF; font: 12px/1.55 "DM Mono", monospace; white-space: pre-wrap; }
.page :deep(div.corps) { padding: 4px 10px; } .note .page :deep(div.corps h1) { font-size: 20px; margin: 6px 0 8px; } .note .page :deep(div.corps h2) { font-size: 16px; margin: 14px 0 4px; }
.page :deep(.ailleurs)::after { content: " ↗"; }
.page :deep(.wiki-raw) { color: #5B4BD6; } .page :deep(.wiki-hide) { display: none; }
</style>
