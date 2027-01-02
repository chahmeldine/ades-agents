<script setup lang="ts">
// Le menu « ··· » d'une note, comme dans Notion : posé en haut à droite de la page.
import { ref, watch } from "vue";
import ArtefactBar from "./ArtefactBar.vue";
import MemoryPanel from "./MemoryPanel.vue";
const props = defineProps<{ ws: any; open: (path: string) => void; create: (title: string) => void; before: () => Promise<void>; state: string }>();
const ws = props.ws;
const links = ref<{ out: any[]; back: any[]; broken: string[] }>({ out: [], back: [], broken: [] });
async function load() {
  if (!ws.open || !/\.md$/i.test(ws.open)) return void (links.value = { out: [], back: [], broken: [] });
  const r = await $fetch<any>("/api/ui/knowledge/links", { query: { project: ws.project, path: ws.open } }).catch(() => null);
  if (r && ws.open) links.value = r;
}
// Un fichier créé ou modifié change les liens : on relit.
watch(() => [ws.open, ws.entries.map((e: any) => e.at).join()], () => void load(), { immediate: true });
</script>
<template>
  <div class="kp">
    <slot v-if="!ws.open" />
    <span class="state" aria-live="polite">{{ ws.open ? state : "" }}</span>
    <ArtefactBar :ws="ws" menu :before="before">
      <template #more>
        <MemoryPanel :ws="ws" />
        <div v-if="links.back.length" class="cited"><p>Cité par</p><button v-for="l in links.back" :key="l.path" type="button" @click="open(l.path)">{{ l.title }}</button></div>
        <div v-if="links.broken.length" class="cited"><p>Pages à créer</p><button v-for="t in links.broken" :key="t" type="button" @click="create(t)">{{ t }}</button></div>
        <a v-if="ws.open" class="get" :href="ws.raw(ws.open)" :download="ws.open.split('/').pop()">Télécharger</a>
      </template>
    </ArtefactBar>
  </div>
</template>
<style scoped>
.kp { position: absolute; top: 8px; right: 12px; z-index: 25; display: flex; align-items: center; gap: 6px; color: #C7C4DE; font-size: 13px; }
button { border: 0; border-radius: 7px; background: transparent; color: #C7C4DE; padding: 4px 8px; font: inherit; cursor: pointer; white-space: nowrap; } button:hover, button[aria-expanded="true"] { background: #1C1A2E; } button:disabled { opacity: .5; cursor: default; }
.state { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; text-align: right; color: #8C89A8; font-size: 12px; }
.cited button { text-align: left; color: #E8E6F5; padding: 7px 10px; } .cited button:hover, .get:hover { background: rgba(232,230,245,.07); }
p { margin: 0; padding: 6px 10px 3px; color: #9A97B5; font-size: 12px; }
.cited { display: flex; flex-direction: column; margin-top: 6px; padding-top: 4px; border-top: 1px solid rgba(232,230,245,.08); }
.get { display: block; margin-top: 6px; padding: 7px 10px; border-radius: 7px; color: #E8E6F5; text-decoration: none; }
</style>
