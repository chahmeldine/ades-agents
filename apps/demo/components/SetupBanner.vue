<script setup lang="ts">
// Au lancement, ADÈS installe lui-même ce qui manque au montage : on montre où il en est.
import { onBeforeUnmount, onMounted, ref } from "vue";
const state = ref<{ state: string; percent: number; error: string } | null>(null), hidden = ref(false);
let timer: any;
async function poll() {
  clearTimeout(timer);
  state.value = await $fetch<any>("/api/ui/ffmpeg").catch(() => null);
  if (state.value?.state === "installe") timer = setTimeout(poll, 700);
}
async function retry() {
  await $fetch("/api/ui/ffmpeg", { method: "POST" }).catch(() => null);
  poll();
}
onMounted(poll);
onBeforeUnmount(() => clearTimeout(timer));
</script>

<template>
  <div v-if="!hidden && (state?.state === 'installe' || state?.state === 'erreur')" class="setup" role="status">
    <template v-if="state.state === 'installe'">
      <span>Préparation du montage vidéo et son… {{ state.percent }} %</span>
      <progress :value="state.percent" max="100" aria-label="Installation"></progress>
    </template>
    <template v-else>
      <span>{{ state.error }}</span>
      <button type="button" @click="retry">Réessayer</button>
      <button type="button" aria-label="Fermer" @click="hidden = true">×</button>
    </template>
  </div>
</template>

<style scoped>
.setup { position: fixed; z-index: 90; left: 16px; bottom: 16px; max-width: min(340px, calc(100vw - 32px)); display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 12px 14px; border-radius: 12px; background: #1C1A2E; color: #E8E6F5; font-size: 13px; box-shadow: 0 12px 40px rgba(0,0,0,.5); }
progress { width: 100%; height: 6px; accent-color: #7B6EF6; }
button { border: 0; border-radius: 8px; padding: 5px 10px; background: #252238; color: inherit; cursor: pointer; }
</style>
