<script setup lang="ts">
// Space Custom : une page web est une interface faite pour la personne. On s'en sert ici ; son code reste à un clic.
import { computed, defineAsyncComponent, ref } from "vue";
import Ico from "./Ico.vue";
const CodeEditor = defineAsyncComponent(() => import("./CodeEditor.vue"));
const props = defineProps<{ ws: any; path: string; text: string }>();
defineEmits<{ change: [string] }>();
const code = ref(false), again = ref(0);
// Comme dans le widget Navigateur, la page est isolée par le serveur (CSP sandbox) ; elle est relue dès qu'un fichier change.
const at = computed(() => Math.max(0, ...props.ws.entries.filter((e: any) => /\.(html|css|js|json|csv|svg)$/i.test(e.path)).map((e: any) => e.at)));
const src = computed(() => `/api/ui/preview/${props.ws.project}/${props.ws.space}/${props.path.split("/").map(encodeURIComponent).join("/")}?v=${at.value}-${again.value}`);
</script>
<template>
  <div class="bar"><span class="seg"><button type="button" :aria-pressed="!code" @click="code = false">Interface</button><button type="button" :aria-pressed="code" @click="code = true">Code</button></span><button v-if="!code" type="button" class="again" title="Recharger" aria-label="Recharger" @click="again++"><Ico name="turn" /></button></div>
  <CodeEditor v-if="code" :text="text" ext="html" :line="0" @change="(c: string) => $emit('change', c)" />
  <iframe v-else :key="src" :src="src" title="Interface"></iframe>
</template>
<style scoped>
.bar { flex: none; display: flex; align-items: center; justify-content: space-between; padding: 6px 10px; } .seg { display: inline-flex; padding: 3px; border-radius: 9px; background: #151423; }
button { border: 0; border-radius: 7px; padding: 5px 12px; background: transparent; color: #A9A6C6; font: inherit; font-size: 12.5px; cursor: pointer; } button[aria-pressed="true"] { background: #2E2A55; color: #fff; } .again { padding: 6px; } .again:hover { background: #1C1A2E; color: #fff; } button:focus-visible { outline: 2px solid #A79EFA; }
iframe { flex: 1; min-height: 0; width: 100%; border: 0; background: #fff; }
</style>
