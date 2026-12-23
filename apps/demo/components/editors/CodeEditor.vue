<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import * as monaco from "monaco-editor/editor/editor.api.js";
import "monaco-editor/basic-languages/monaco.contribution.js";
import EditorWorker from "monaco-editor/editor/editor.worker?worker";

const props = defineProps<{ text: string; ext: string; line?: number }>();
const emit = defineEmits<{ change: [content: string] }>();
(self as any).MonacoEnvironment = { getWorker: () => new EditorWorker() };
const LANG: Record<string, string> = { js: "javascript", mjs: "javascript", ts: "typescript", vue: "html", html: "html", css: "css", json: "json", py: "python", md: "markdown", yml: "yaml", yaml: "yaml", sh: "shell", sql: "sql", dart: "dart", svg: "xml", xml: "xml" };
const el = ref<HTMLElement>();
let editor: any;
onMounted(() => {
  editor = monaco.editor.create(el.value!, { value: props.text, language: LANG[props.ext] ?? "plaintext", theme: "vs-dark", automaticLayout: true, fontSize: 13.5, minimap: { enabled: false }, wordWrap: "on" });
  editor.onDidChangeModelContent(() => emit("change", editor.getValue()));
  watch(() => props.line, show, { immediate: true });
});
/** Ligne modifiée par un agent : centrée, sélectionnée et surlignée. */
let marks: string[] = [];
function show(line?: number) {
  if (!editor || !line) return;
  editor.revealLineInCenter(line);
  editor.setPosition({ lineNumber: line, column: 1 });
  marks = editor.deltaDecorations(marks, [{ range: new monaco.Range(line, 1, line, 1), options: { isWholeLine: true, className: "acrom-touched", linesDecorationsClassName: "acrom-touched-bar" } }]);
  editor.focus();
}
onBeforeUnmount(() => { editor?.getModel()?.dispose(); editor?.dispose(); });
</script>
<template><div ref="el" style="flex: 1; min-height: 0"></div></template>
<style>.acrom-touched { background: rgba(123,110,246,.22); } .acrom-touched-bar { background: #7B6EF6; width: 3px !important; margin-left: 3px; }</style>
