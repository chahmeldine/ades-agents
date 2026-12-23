<script setup lang="ts">
import { SPACE_LABEL, type Project, type Space } from "../../domain/Project";

const props = defineProps<{ project: Project; space: Space }>();

const tab = ref<"files" | "agents">("files");
const explorerOpen = ref(true);
const chatOpen = ref(true);
const chatWidth = ref(360);

// Largeur du chat réglable à la souris : de 300 px à 60 % de l'écran.
function startResize(e: PointerEvent) {
  const startX = e.clientX, startW = chatWidth.value;
  const move = (ev: PointerEvent) => {
    const max = Math.floor(window.innerWidth * 0.6);
    chatWidth.value = Math.min(max, Math.max(300, startW + (startX - ev.clientX)));
  };
  const up = () => { window.removeEventListener("pointermove", move); window.removeEventListener("pointerup", up); };
  window.addEventListener("pointermove", move);
  window.addEventListener("pointerup", up);
}
const threeName = computed(() => `THREE-${props.space.name.replace(/\s+/g, "")}`);
</script>

<template>
  <div class="space">
    <div class="crumbs">
      <NuxtLink to="/">Accueil</NuxtLink> › <NuxtLink :to="`/projects/${project.id}`">{{ project.name }}</NuxtLink> ›
      <NuxtLink :to="`/projects/${project.id}/spaces`">Spaces</NuxtLink> › {{ space.name }}
    </div>
    <div class="cols">
      <aside v-if="explorerOpen" class="explorer" aria-label="Explorateur">
        <div class="tabs">
          <button type="button" :class="{ on: tab === 'files' }" @click="tab = 'files'">Fichiers</button>
          <button type="button" :class="{ on: tab === 'agents' }" @click="tab = 'agents'">Agents</button>
          <button type="button" class="fold" aria-label="Replier l'explorateur" @click="explorerOpen = false">‹</button>
        </div>
        <p v-if="tab === 'files'" class="empty">Dossier vide</p>
        <p v-else class="empty">Aucun agent pour l'instant.</p>
      </aside>
      <button v-else type="button" class="strip" aria-label="Ouvrir l'explorateur" @click="explorerOpen = true">›</button>

      <section class="center" :aria-label="SPACE_LABEL[space.type]">
        <h2>{{ space.name }} <span class="pill">{{ SPACE_LABEL[space.type] }}</span></h2>
        <div v-if="space.type === 'write'" class="stage">
          <p class="empty">Aucun document. Les documents créés par les agents ou par toi apparaîtront ici.</p>
        </div>
        <div v-else class="stage canvas">
          <p class="empty">Espace libre. Icônes, logos et formes géométriques arrivent ensuite.</p>
        </div>
      </section>

      <template v-if="chatOpen">
        <div class="grip" role="separator" aria-orientation="vertical" aria-label="Ajuster la largeur du chat" @pointerdown.prevent="startResize" />
        <aside class="chat" :style="{ width: chatWidth + 'px' }" aria-label="Chat">
          <header><span class="mono">{{ threeName }}</span>
            <button type="button" class="fold" aria-label="Replier le chat" @click="chatOpen = false">›</button></header>
          <div class="msgs"><p class="empty">Le chat s'active avec les agents.</p></div>
          <input disabled placeholder="Écris à l'agent…" aria-label="Message" />
        </aside>
      </template>
      <button v-else type="button" class="strip" aria-label="Ouvrir le chat" @click="chatOpen = true">‹</button>
    </div>
  </div>
</template>

<style scoped>
.cols { display: flex; gap: 0; height: calc(100vh - 110px); min-height: 360px; }
.explorer { width: 240px; background: var(--bg-card); border-radius: 14px; padding: 10px; flex: none; }
.tabs { display: flex; gap: 4px; margin-bottom: 12px; }
.tabs button { background: transparent; border: 0; padding: 6px 12px; border-radius: 8px; color: var(--t3); cursor: pointer; }
.tabs button.on { background: var(--bg-interactive); color: var(--t1); }
.fold { margin-left: auto; background: transparent; border: 0; color: var(--t3); cursor: pointer; font-size: 18px; }
.strip { width: 28px; flex: none; background: var(--bg-bar); border: 0; border-radius: 10px; color: var(--t3); cursor: pointer; }
.center { flex: 1; min-width: 0; padding: 0 20px; display: flex; flex-direction: column; gap: 12px; }
.stage { flex: 1; background: var(--bg-card); border-radius: 14px; display: grid; place-items: center; padding: 20px; }
.canvas { background: var(--bg-bar); }
.empty { color: var(--t4); font-size: 14px; margin: 0; }
.grip { width: 6px; cursor: col-resize; flex: none; border-radius: 3px; }
.grip:hover { background: var(--bg-float); }
.chat { background: var(--bg-card); border-radius: 14px; display: flex; flex-direction: column; padding: 12px; gap: 10px; flex: none; }
.chat header { display: flex; align-items: center; color: var(--violet-3); font-size: 14px; }
.msgs { flex: 1; }
</style>
