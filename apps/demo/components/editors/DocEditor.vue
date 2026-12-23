<script setup lang="ts">
// Traitement de texte : Markdown (.md) ou Word (.docx, échangé en HTML).
import Image from "@tiptap/extension-image";
import { TableKit } from "@tiptap/extension-table";
import StarterKit from "@tiptap/starter-kit";
import { EditorContent, useEditor } from "@tiptap/vue-3";
import { Decoration, DecorationSet } from "@tiptap/pm/view";
import { Markdown } from "tiptap-markdown";

const props = defineProps<{ text: string; html?: boolean; wiki?: boolean }>();
const emit = defineEmits<{ change: [content: string]; link: [title: string] }>();
// Les liens [[titre]] d'un Space Knowledge : soulignés, et Ctrl+clic (ou Cmd+clic) pour ouvrir le fichier visé.
const WIKI = /\[\[([^[\]|\n]{1,120})(?:\|[^[\]\n]{1,120})?\]\]/g;
function wikiAt(text: string, at: number) {
  WIKI.lastIndex = 0;
  for (let m = WIKI.exec(text); m; m = WIKI.exec(text)) if (at >= m.index && at <= m.index + m[0].length) return m[1]!.trim();
  return "";
}
const wikiProps = {
  decorations: (state: any) => {
    const marks: Decoration[] = [];
    state.doc.descendants((node: any, pos: number) => {
      if (!node.isText) return;
      WIKI.lastIndex = 0;
      for (let m = WIKI.exec(node.text); m; m = WIKI.exec(node.text)) marks.push(Decoration.inline(pos + m.index, pos + m.index + m[0].length, { class: "wiki" }));
    });
    return DecorationSet.create(state.doc, marks);
  },
  handleClick: (view: any, pos: number, event: MouseEvent) => {
    if (!event.ctrlKey && !event.metaKey) return false;
    const $p = view.state.doc.resolve(pos), title = wikiAt($p.parent.textContent, $p.parentOffset);
    if (title) emit("link", title);
    return !!title;
  },
};
const editor = useEditor({
  content: props.text,
  extensions: [StarterKit, TableKit, Image.configure({ allowBase64: true }), ...(props.html ? [] : [Markdown])],
  editorProps: props.wiki ? wikiProps : {},
  onUpdate: ({ editor }) => emit("change", props.html ? editor.getHTML() : (editor.storage as any).markdown.getMarkdown()),
});
const TOOLS = [
  ["G", "Gras", (c: any) => c.toggleBold(), "bold"], ["I", "Italique", (c: any) => c.toggleItalic(), "italic"],
  ["T1", "Titre", (c: any) => c.toggleHeading({ level: 1 }), "heading", { level: 1 }], ["T2", "Sous-titre", (c: any) => c.toggleHeading({ level: 2 }), "heading", { level: 2 }],
  ["• Liste", "Liste", (c: any) => c.toggleBulletList(), "bulletList"], ["1. Liste", "Liste numérotée", (c: any) => c.toggleOrderedList(), "orderedList"],
  ["❝", "Citation", (c: any) => c.toggleBlockquote(), "blockquote"], ["↶", "Annuler", (c: any) => c.undo(), ""], ["↷", "Rétablir", (c: any) => c.redo(), ""],
] as const;
const apply = (f: (c: any) => any) => f(editor.value!.chain().focus()).run();
</script>
<template>
  <div class="bar" role="toolbar" aria-label="Mise en forme">
    <button v-for="[label, title, f, mark, attrs] in TOOLS" :key="title" type="button" :title="title" :class="{ on: mark && editor?.isActive(mark, attrs) }" @click="apply(f)">{{ label }}</button>
  </div>
  <div class="scroll"><EditorContent :editor="editor" class="page" /></div>
</template>
<style scoped>
.bar { display: flex; gap: 4px; padding: 8px 14px; border-bottom: 1px solid rgba(123,110,246,.16); }
.bar button { min-width: 34px; padding: 5px 9px; border: 0; border-radius: 8px; background: #1C1A2E; color: #E8E6F5; cursor: pointer; font-weight: 600; }
.bar button.on { background: #7B6EF6; color: #0B0A12; }
.scroll { flex: 1; min-height: 0; overflow: auto; padding: 20px; }
.page { max-width: 780px; margin: 0 auto; min-height: 100%; background: #F3F2FA; color: #1A1830; border-radius: 6px; padding: 40px 52px; line-height: 1.65; }
.page :deep(table) { border-collapse: collapse; } .page :deep(td), .page :deep(th) { border: 1px solid #B9B6D3; padding: 6px 9px; } .page :deep(img) { max-width: 100%; }
.page :deep(.ProseMirror) { outline: none; min-height: 360px; }
.page :deep(.wiki) { color: #5B4BD6; text-decoration: underline; text-decoration-style: dotted; }
</style>
