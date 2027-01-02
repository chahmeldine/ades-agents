<script setup lang="ts">
// Le fil d'Ariane : d'une page de Knowledge, ou d'un fichier quand `space` est donné. Chaque étage ouvre la liste de ce qu'il contient.
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { fileTrail, trail } from "./wiki";
const props = defineProps<{ ws: any; open: (path: string) => void; space?: string }>();
const steps = computed(() => { const files = props.ws.entries.filter((e: any) => !e.folder).map((e: any) => e.path); return props.space ? fileTrail(props.ws.open, files, props.space) : trail(props.ws.open, files); });
const shown = ref(-1), box = ref<HTMLElement>();
watch(() => props.ws.open, () => { shown.value = -1; });
const pick = (i: number) => { const s = steps.value[i]!; if (s.path && i < steps.value.length - 1) props.open(s.path); else if (s.pages.length) shown.value = shown.value === i ? -1 : i; };
const away = (e: PointerEvent) => { if (!box.value?.contains(e.target as Node)) shown.value = -1; };
onMounted(() => document.addEventListener("pointerdown", away, true));
onBeforeUnmount(() => document.removeEventListener("pointerdown", away, true));
</script>
<template>
  <nav ref="box" :class="{ files: space }" :aria-label="space ? 'Chemin du fichier' : 'Fil d\'Ariane des pages'" @keydown.esc="shown = -1">
    <template v-for="(s, i) in steps" :key="i">
      <span v-if="i" class="sep" aria-hidden="true">/</span>
      <span class="step">
        <button type="button" :aria-current="i === steps.length - 1 ? 'page' : undefined" :aria-expanded="s.pages.length ? shown === i : undefined" :title="s.name" @click="pick(i)">{{ s.name }}</button>
        <span v-if="shown === i" class="list"><button v-for="p in s.pages" :key="p.path" type="button" :class="{ on: p.path === ws.open }" @click="shown = -1; open(p.path)">{{ p.name }}</button></span>
      </span>
    </template>
  </nav>
</template>
<style scoped>
nav { flex: none; display: flex; align-items: center; gap: 2px; height: 40px; box-sizing: border-box; padding: 6px 150px 0 12px; color: #8C89A8; font-size: 13px; min-width: 0; }
nav.files { height: 36px; padding: 2px 12px 2px 8px; border-bottom: 1px solid #1C1A2E; }
.step { position: relative; min-width: 0; } .sep { flex: none; color: #5E5B7A; }
button { max-width: 100%; border: 0; border-radius: 7px; background: transparent; color: #A9A6C6; padding: 4px 7px; font: inherit; cursor: pointer; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } button:hover, button[aria-expanded="true"] { background: #1C1A2E; color: #E8E6F5; } button[aria-current] { color: #E8E6F5; }
.list { position: absolute; z-index: 30; top: 32px; left: 0; display: flex; flex-direction: column; width: max-content; min-width: 170px; max-width: 300px; max-height: 320px; overflow: auto; padding: 4px; border-radius: 10px; background: #252238; box-shadow: 0 8px 24px rgba(0,0,0,.45); }
.list button { flex: none; padding: 7px 10px; text-align: left; color: #E8E6F5; } .list button:hover { background: rgba(232,230,245,.07); } .list button.on { color: #A79EFA; }
</style>
