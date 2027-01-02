<script setup lang="ts">
// Un fichier SVG, retouché sur place : seul ce que l'on change est réécrit dans le fichier.
import { createSvgEditor, type SvgEditor, type Tool } from "@grida/svg-editor";
import { attach_dom_surface, type DomSurfaceHandle } from "@grida/svg-editor/dom";
import { onBeforeUnmount, onMounted, ref, shallowRef } from "vue";
import Ico from "./Ico.vue";
import { apply, inspect, leaves, toHex } from "./svg";

const props = defineProps<{ text: string; src: string; name: string }>();
const emit = defineEmits<{ change: [text: string] }>();
const host = ref<HTMLElement>(), why = ref(""), zoom = ref(1), tool = ref("cursor"), inside = ref(false);
type Look = { ids: readonly string[]; tag: string; fill: string; stroke: string; width: number; opacity: number; w: number; h: number; sized: boolean };
const look = shallowRef<Look | null>(null), undo = ref(false), redo = ref(false);
let editor: SvgEditor | null = null, surface: DomSurfaceHandle | null = null, last = props.text, held = "";

// Ce que l'on colle est examiné comme un fichier.
const clipboard = {
  async read() {
    const text = await navigator.clipboard.readText().catch(() => held) || held;
    return /^\s*<(\?xml|!--|svg)/.test(text) && !inspect(text) ? text : null;
  },
  async write(text: string) { held = text; await navigator.clipboard.writeText(text).catch(() => {}); },
};
const tools: [string, string, string, string, Tool][] = [
  ["cursor", "Sélection", "M5 3l14 8-6 2-3 6z", "V", { type: "cursor" }], ["rect", "Rectangle", "M4 5h16v14H4z", "R", { type: "insert", tag: "rect" }], ["ellipse", "Ellipse", "M12 4a8 8 0 1 0 .1 0z", "O", { type: "insert", tag: "ellipse" }],
  ["line", "Trait", "M5 19L19 5", "L", { type: "insert", tag: "line" }], ["insert-text", "Texte", "M5 6V4h14v2M12 4v16M9 20h6", "T", { type: "insert-text" }],
];
function read() {
  const e = editor!, s = e.state;
  undo.value = s.can_undo; redo.value = s.can_redo; inside.value = s.mode === "edit-content";
  tool.value = "tag" in s.tool ? s.tool.tag : s.tool.type;
  const ids = s.selection.filter((id) => id !== e.document.root), all = leaves(e, ids);
  if (!all.length) { look.value = null; return; }
  const css = (n: string) => { const of = all.map((id) => e.dom_computed_property(id, n)); return of.find((v) => v !== "none") ?? null; }, box = ids.length === 1 ? e.geometry?.bounds_of(ids[0]!) : null;
  look.value = { ids, tag: ids.length > 1 ? "" : e.document.tag_of(ids[0]!), fill: toHex(css("fill")), stroke: toHex(css("stroke")), width: parseFloat(css("stroke-width") ?? "") || 0, opacity: Math.round(Number(e.dom_computed_property(ids[0]!, "opacity") ?? 1) * 100), w: Math.round((box?.width ?? 0) * 100) / 100, h: Math.round((box?.height ?? 0) * 100) / 100, sized: !!box };
}
function open() {
  why.value = inspect(props.text);
  if (why.value) return;
  try { editor = createSvgEditor({ svg: props.text, providers: { clipboard }, style: { chrome_color: "#7B6EF6", measurement_color: "#7B6EF6", handle_stroke: "#7B6EF6", handle_size: 8, pixel_grid: false, snap_to_pixel_grid: false } }); } catch { why.value = "Ce fichier n'est pas un SVG lisible."; return; }
  surface = attach_dom_surface(editor, { container: host.value!, clipboard: false, fit: true });
  surface.camera.subscribe(() => { zoom.value = surface!.camera.zoom; });
  editor.subscribe(() => read());
  editor.subscribe_with_selector((s) => s.content_version, () => { const now = editor!.serialize(); if (now !== last) { last = now; emit("change", now); } });
  see(); read();
}
function see() { surface?.camera.fit("<root>", { margin: 70 }); zoom.value = surface?.camera.zoom ?? 1; }
const scale = (k: number) => { const v = surface!.camera.viewport_size; surface!.camera.zoom_at(k, { x: v.width / 2, y: v.height / 2 }); };
// La couleur d'un groupe ne remplit pas ses formes vides, et son opacité reste la sienne.
function touched(name: string) {
  const e = editor!, all = leaves(e), side = name.startsWith("stroke") ? "stroke" : name;
  if (name === "opacity") return [...e.state.selection];
  const worn = all.filter((id) => e.dom_computed_property(id, side) !== "none");
  return worn.length ? worn : all;
}
// Tant que le curseur glisse, un seul pas d'historique.
let steps = 0, sliding = "";
function slide(name: string, value: string, done = false) {
  if (!editor) return;
  if (sliding === name) for (; steps > 0; steps--) editor.commands.undo();
  steps = apply(editor, name, value, touched(name)); sliding = done ? "" : name;
  if (done) steps = 0;
}
const val = (e: Event) => (e.target as HTMLInputElement).value;
function paint(name: "fill" | "stroke", on: boolean) { slide(name, on ? "#7b6ef6" : "none", true); if (on && name === "stroke" && !look.value?.width) slide("stroke-width", "2", true); }
function size(k: "w" | "h", v: number) {
  const l = look.value, box = l && editor!.geometry?.bounds_of(l.ids[0]!);
  if (box && v > 0) editor!.commands.resize_to({ x: box.x, y: box.y, width: k === "w" ? v : box.width, height: k === "h" ? v : box.height });
}
const points = () => editor?.enter_content_edit();
const order = (d: "bring_forward" | "send_backward") => editor?.commands.reorder(d);
onMounted(open);
onBeforeUnmount(() => { surface?.detach(); editor?.dispose(); });
</script>
<template>
  <div v-if="why" class="only"><img :src="src" :alt="name" @error="($event.target as HTMLElement).hidden = true" /><p>{{ why }} Il ne se modifie pas ici.</p></div>
  <div v-else class="svgfile">
    <div ref="host" class="plane" tabindex="0" :aria-label="`Dessin ${name}`"></div>
    <div class="float tools" role="toolbar" aria-label="Outils">
      <button v-for="[id, title, d, k, t] in tools" :key="id" type="button" :title="`${title} (${k})`" :aria-label="title" :aria-pressed="tool === id" :class="{ on: tool === id }" @click="editor?.set_tool(t)"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path :d="d" /></svg></button>
    </div>
    <div v-if="look" class="float bar" role="toolbar" aria-label="Élément choisi">
      <template v-if="inside"><span class="tip">Tire un point ou une courbe · Suppr : retirer le point</span><button type="button" title="Échap" @click="editor?.commands.set_mode('select')">Terminer</button></template>
      <template v-else>
        <button v-if="look.ids.length === 1 && !['g', 'image', 'use'].includes(look.tag)" type="button" class="ico" :title="look.tag === 'text' ? 'Modifier le texte (Entrée)' : 'Modifier les points (Entrée)'" :aria-label="look.tag === 'text' ? 'Modifier le texte' : 'Modifier les points'" @click="points"><Ico v-if="look.tag === 'text'" name="text" /><svg v-else width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="M5 17C6 8 18 8 19 17M3 17h4v4H3zM17 17h4v4h-4zM10 5h4v4h-4z" /></svg></button>
        <label class="tip" title="Couleur"><input type="color" aria-label="Couleur" :value="look.fill || '#7b6ef6'" @input="slide('fill', val($event))" @change="slide('fill', val($event), true)" /></label>
        <button type="button" class="ico" :title="look.fill ? 'Retirer la couleur' : 'Mettre une couleur'" :aria-label="look.fill ? 'Retirer la couleur' : 'Mettre une couleur'" @click="paint('fill', !look.fill)"><Ico :name="look.fill ? 'close' : 'plus'" /></button>
        <label v-if="look.stroke" class="tip" title="Contour"><input type="color" aria-label="Couleur du contour" :value="look.stroke" @input="slide('stroke', val($event))" @change="slide('stroke', val($event), true)" /></label>
        <label v-if="look.stroke" class="f n" title="Épaisseur du contour"><input type="number" min="0" step="0.5" aria-label="Épaisseur du contour" :value="look.width" @change="slide('stroke-width', val($event), true)" /></label>
        <button type="button" class="ico" :title="look.stroke ? 'Retirer le contour' : 'Ajouter un contour'" :aria-label="look.stroke ? 'Retirer le contour' : 'Ajouter un contour'" @click="paint('stroke', !look.stroke)"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="M5 5h14v14H5z" /><path v-if="look.stroke" d="M4 20L20 4" /></svg></button>
        <label class="f n" title="Opacité"><i>%</i><input type="number" min="0" max="100" aria-label="Opacité" :value="look.opacity" @change="slide('opacity', String(Math.min(100, Math.max(0, Number(val($event)))) / 100), true)" /></label>
        <template v-if="look.sized"><label class="f n" title="Largeur"><i>L</i><input type="number" aria-label="Largeur" :value="look.w" @change="size('w', Number(val($event)))" /></label><label class="f n" title="Hauteur"><i>H</i><input type="number" aria-label="Hauteur" :value="look.h" @change="size('h', Number(val($event)))" /></label></template>
        <button type="button" class="ico" title="Passer devant" aria-label="Passer devant" @click="order('bring_forward')"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 19V5M6 11l6-6 6 6" /></svg></button><button type="button" class="ico" title="Passer derrière" aria-label="Passer derrière" @click="order('send_backward')"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 5v14M6 13l6 6 6-6" /></svg></button>
        <button type="button" class="ico" title="Dupliquer (Ctrl+D)" aria-label="Dupliquer" @click="editor?.commands.duplicate()"><Ico name="copy" /></button><button type="button" class="ico" title="Supprimer (Suppr)" aria-label="Supprimer" @click="editor?.commands.remove()"><Ico name="trash" /></button>
      </template>
    </div>
    <div class="float history">
      <button type="button" title="Zoom arrière" aria-label="Zoom arrière" @click="scale(1 / 1.2)">−</button><span class="pct">{{ Math.round(zoom * 100) }} %</span><button type="button" title="Zoom avant" aria-label="Zoom avant" @click="scale(1.2)">+</button>
      <button type="button" title="Annuler" aria-label="Annuler" :disabled="!undo" @click="editor?.commands.undo()">↶</button><button type="button" title="Rétablir" aria-label="Rétablir" :disabled="!redo" @click="editor?.commands.redo()">↷</button><button type="button" title="Tout voir" aria-label="Tout voir" @click="see">⤢</button>
    </div>
  </div>
</template>
<style scoped>
.svgfile { flex: 1; min-height: 0; position: relative; font-size: 12px; }
.plane { position: absolute; inset: 0; overflow: hidden; contain: strict; outline: 0; background-color: #0B0A12; background-image: radial-gradient(rgba(123,110,246,.22) 1px, transparent 1px); background-size: 24px 24px; }
/* La page du dessin : un damier clair, pour voir le clair comme le foncé. Il n'est pas dans le fichier. */
.plane > :deep(svg) { background: repeating-conic-gradient(#DCDAE8 0 25%, #F1F0F7 0 50%) 0 0 / 10% 10%; }
.float { position: absolute; z-index: 2; display: flex; flex-wrap: wrap; justify-content: center; align-items: center; gap: 2px; padding: 5px; border-radius: 10px; background: #151423; box-shadow: 0 6px 20px rgba(0,0,0,.35); }
.tools { top: 12px; left: 12px; flex-direction: column; flex-wrap: nowrap; max-height: calc(100% - 100px); overflow-y: auto; } .history { left: 12px; bottom: 10px; }
.bar { top: 12px; right: 10px; left: 60px; width: fit-content; margin-left: auto; gap: 5px; }
button { border: 0; border-radius: 7px; background: transparent; color: #E8E6F5; cursor: pointer; font: inherit; min-width: 30px; height: 30px; display: grid; place-items: center; padding: 0; } button:hover { background: #1C1A2E; } button:disabled { opacity: .35; cursor: default; } button.on { background: #7B6EF6; color: #0B0A12; }
.bar button:not(.ico) { padding: 0 10px; font-weight: 600; }
.tip { display: flex; align-items: center; gap: 6px; color: #C7C4DE; padding: 0 4px; } .pct { min-width: 46px; text-align: center; color: #C7C4DE; }
.f { display: flex; align-items: center; gap: 5px; padding: 0 7px; border-radius: 7px; background: #1C1A2E; } .f i { font-style: normal; color: #8C89A8; } .f input { width: 46px; border: 0; background: transparent; color: #E8E6F5; padding: 6px 0; font: inherit; outline: 0; appearance: textfield; } .f input::-webkit-inner-spin-button { display: none; }
input[type="color"] { width: 30px; height: 28px; padding: 2px; border: 0; border-radius: 7px; background: #1C1A2E; cursor: pointer; }
.only { flex: 1; min-height: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 14px; padding: 20px; color: #A9A6C6; } .only img { max-width: 100%; max-height: 80%; object-fit: contain; } .only p { margin: 0; }
</style>
