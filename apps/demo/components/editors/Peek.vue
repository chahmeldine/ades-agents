<script setup lang="ts">
// L'aperçu d'un fichier cité dans Knowledge, sans quitter la page. Rien n'est copié : c'est l'original, lu dans son Space.
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import Ico from "./Ico.vue";
import { peekOf } from "./wiki";
const props = defineProps<{ path: string; src: string; space: string }>();
const emit = defineEmits<{ close: []; go: [] }>();
const kind = computed(() => peekOf(props.path)), lost = ref(false), shut = ref<HTMLButtonElement>();
const from = document.activeElement as HTMLElement | null;
const key = (e: KeyboardEvent) => { if (e.key === "Escape") { e.stopPropagation(); emit("close"); } };
onMounted(() => { window.addEventListener("keydown", key, true); shut.value?.focus({ preventScroll: true }); });
onBeforeUnmount(() => { window.removeEventListener("keydown", key, true); from?.focus?.({ preventScroll: true }); });
</script>
<template>
  <div class="peek" role="dialog" aria-modal="true" :aria-label="`Aperçu de ${path.split('/').pop()}`" @click.self="emit('close')">
    <header><b>{{ path.split("/").pop() }}</b><button type="button" class="go" @click="emit('go')">Ouvrir dans {{ space }}</button><button ref="shut" type="button" title="Fermer (Échap)" aria-label="Fermer" @click="emit('close')"><Ico name="close" /></button></header>
    <div class="what" @click.self="emit('close')">
      <p v-if="lost">Ce fichier est introuvable.</p>
      <img v-else-if="kind === 'image'" :src="src" :alt="path" @error="lost = true" />
      <video v-else-if="kind === 'video'" :src="src" controls @error="lost = true"></video>
      <audio v-else :src="src" controls @error="lost = true"></audio>
    </div>
  </div>
</template>
<style scoped>
.peek { position: absolute; inset: 0; z-index: 40; display: flex; flex-direction: column; background: #0B0A12; color: #E8E6F5; font-size: 13px; }
header { flex: none; display: flex; align-items: center; gap: 8px; padding: 10px 12px; } b { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; }
button { flex: none; height: 32px; min-width: 32px; display: grid; place-items: center; border: 0; border-radius: 8px; background: #1C1A2E; color: #E8E6F5; font: inherit; cursor: pointer; } button:hover { background: #252238; } .go { max-width: 60%; padding: 0 13px; background: #7B6EF6; color: #0B0A12; font-weight: 600; } .go:hover { background: #A79EFA; }
.what { flex: 1; min-height: 0; display: flex; align-items: center; justify-content: center; padding: 8px 24px 28px; }
/* Une petite icône s'agrandit aussi ; le damier montre ce qui est transparent. */
img { width: 100%; height: 100%; object-fit: contain; border-radius: 10px; background: repeating-conic-gradient(#DCDAE8 0 25%, #F1F0F7 0 50%) 0 0 / 24px 24px; } video { max-width: 100%; max-height: 100%; } audio { width: min(460px, 100%); } p { color: #A9A6C6; }
</style>
