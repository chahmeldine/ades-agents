<script setup lang="ts">
// Regarder une vidéo et en garder un extrait : « début ici », « fin ici », puis une copie coupée.
import { ref } from "vue";
const props = defineProps<{ ws: any; path: string }>();
const player = ref<HTMLVideoElement | null>(null);
const from = ref(0), to = ref(0), length = ref(0), mute = ref(false), busy = ref(false), note = ref("");
const clock = (s: number) => `${Math.floor(s / 60)}:${(s % 60).toFixed(1).padStart(4, "0")}`;
function ready() { length.value = to.value = Number.isFinite(player.value!.duration) ? player.value!.duration : 0; }
async function cut() {
  busy.value = true;
  note.value = "Découpe en cours…";
  try {
    const r = await $fetch<any>("/api/ui/media/cut", { method: "POST", body: { project: props.ws.project, space: props.ws.space, path: props.path, from: from.value, to: to.value, mute: mute.value } });
    await props.ws.refresh();
    props.ws.openFile(r.path);
  } catch (e: any) {
    note.value = e?.data?.message || "La découpe a échoué.";
  } finally {
    busy.value = false;
  }
}
</script>

<template>
  <div class="video">
    <video ref="player" :src="ws.raw(path)" controls @loadedmetadata="ready"></video>
    <div class="bar">
      <button type="button" @click="from = player!.currentTime">Début ici</button>
      <button type="button" @click="to = player!.currentTime">Fin ici</button>
      <span>{{ clock(from) }} → {{ clock(to) }}</span>
      <label><input v-model="mute" type="checkbox" /> Sans le son</label>
      <button type="button" class="main" :disabled="busy || to <= from || (from === 0 && to === length && !mute)" @click="cut">Enregistrer l'extrait</button>
    </div>
    <p v-if="note" role="status">{{ note }}</p>
  </div>
</template>

<style scoped>
.video { flex: 1; min-height: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; padding: 12px; color: #9B98B8; font-size: 13px; }
video { max-width: 100%; min-height: 0; flex: 0 1 auto; max-height: 52vh; }
.bar { display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 10px; }
.bar button { border: 0; border-radius: 8px; padding: 6px 11px; background: #1C1A2E; color: #E8E6F5; font: inherit; cursor: pointer; }
.bar button.main { background: #7B6EF6; color: #0B0A12; font-weight: 700; } .bar button:disabled { opacity: .4; cursor: default; }
input { accent-color: #7B6EF6; }
</style>
