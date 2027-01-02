<script setup lang="ts">
// Dicter partout dans ADÈS, comme Wispr Flow : Ctrl + Maj + Espace, tu parles, la même touche écrit le texte là où est ton curseur.
import { onBeforeUnmount, onMounted, ref } from "vue";
import { hear, voiceNews, type Hearing } from "~/proto/mic";
import Ondes from "./Ondes.vue";

const state = ref<"" | "ecoute" | "ecrit" | "dit">(""), heard = ref(""), level = ref(0), note = ref("");
let ear: Hearing | null = null, run = 0;
const FIELD = "textarea, [contenteditable=true], input:not([type]), input[type=text], input[type=search], input[type=url], input[type=email]";

function tell(text: string) { const mine = ++run; note.value = text; state.value = "dit"; setTimeout(() => { if (mine === run) state.value = ""; }, 3200); }
async function toggle() {
  if (state.value === "ecoute") { ear?.stop(); return; }
  if (state.value === "ecrit") return;
  const field = document.activeElement as HTMLElement | null;
  if (!field?.matches(FIELD) && !field?.isContentEditable) return tell("Clique d'abord là où tu veux écrire, puis refais Ctrl + Maj + Espace.");
  const mine = ++run;
  state.value = "ecoute"; heard.value = ""; level.value = 0;
  try {
    const now = await hear({ partial: (t) => (heard.value = t), level: (v) => (level.value = v), pause: 300_000 });
    if (mine !== run) { now.text.catch(() => {}); now.cancel(); return; }
    ear = now;
    void now.text.catch(() => {});
    const text = (await now.text).trim();
    if (mine !== run) return;
    if (!text) { tell("Je n'ai rien entendu."); return; }
    insert(field, text); state.value = "";
  } catch (e: any) { if (mine === run) tell(e.message); }
  finally { if (mine === run) ear = null; }
}
/** Écrit au curseur : l'annulation (Ctrl + Z) du champ marche comme pour une frappe. */
function insert(field: HTMLElement, text: string) {
  if (!field.isConnected) return tell("Le champ a disparu : rien n'est écrit.");
  if (document.activeElement !== field) field.focus({ preventScroll: true });
  const before = field instanceof HTMLTextAreaElement || field instanceof HTMLInputElement ? field.value.slice(0, field.selectionStart ?? 0) : "";
  document.execCommand("insertText", false, before && !/\s$/.test(before) ? ` ${text}` : text);
}
function end() { ear?.stop(); state.value = "ecrit"; }
function drop() { run++; ear?.cancel(); ear = null; state.value = ""; }
const keys = (e: KeyboardEvent) => {
  if (e.ctrlKey && e.shiftKey && e.code === "Space") { e.preventDefault(); e.stopPropagation(); if (!e.repeat) { if (state.value === "ecoute") end(); else void toggle(); } }
  else if (e.key === "Escape" && state.value === "ecoute") { e.preventDefault(); e.stopPropagation(); drop(); }
};
onMounted(() => window.addEventListener("keydown", keys, true));
onBeforeUnmount(() => { drop(); window.removeEventListener("keydown", keys, true); });
</script>
<template>
  <Transition name="monte">
    <section v-if="state" class="dictee" aria-label="Dictée" @pointerdown.prevent>
      <p v-if="state === 'dit'" role="status">{{ note }}</p>
      <template v-else>
        <button type="button" aria-label="Annuler la dictée" title="Annuler (Échap)" @click="drop">×</button>
        <Ondes :mode="state === 'ecoute' ? 'voix' : 'pense'" :level="level" />
        <button type="button" class="plein" aria-label="Écrire ce que j'ai dit" title="Écrire (Ctrl + Maj + Espace)" @click="end">✓</button>
        <p v-if="heard || voiceNews" role="status">{{ heard || voiceNews }}</p>
      </template>
    </section>
  </Transition>
</template>
<style scoped>
.dictee { position: fixed; left: 50%; bottom: 26px; z-index: 950; transform: translateX(-50%); box-sizing: border-box; max-width: min(560px, calc(100vw - 32px)); display: flex; align-items: center; gap: 12px; padding: 8px 10px; border-radius: 999px; background: #1c1a2e; color: #e8e6f5; font: 14px/1.4 "DM Sans", sans-serif; box-shadow: 0 18px 50px rgba(0, 0, 0, .55); }
p { margin: 0; padding: 3px 10px 3px 2px; max-height: 60px; overflow: auto; overflow-wrap: anywhere; } p:first-child { padding-left: 10px; }
button { flex: none; width: 32px; height: 32px; padding: 0; border: 0; border-radius: 50%; background: #252238; color: #e8e6f5; font-size: 17px; cursor: pointer; } .plein { background: #7b6ef6; color: #0b0a12; }
button:focus-visible { outline: 2px solid #a79efa; outline-offset: 1px; }
.monte-enter-active, .monte-leave-active { transition: opacity .18s, translate .25s cubic-bezier(.2, .8, .2, 1); } .monte-enter-from, .monte-leave-to { opacity: 0; translate: 0 24px; }
@media (prefers-reduced-motion: reduce) { .monte-enter-active, .monte-leave-active { transition: none; } }
</style>
