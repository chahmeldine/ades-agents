<script setup lang="ts">
// Créer un projet sans ONE : remplir la fiche soi-même, ou partir d'un dossier existant.
import { computed, ref } from "vue";

const props = defineProps<{ importer: any }>();
const asking = ref(false), path = ref("");
const busy = computed(() => props.importer.state.busy !== "");
function send() {
  if (path.value.trim()) props.importer.fromFolder(path.value.trim());
}
</script>
<template>
  <div class="depart">
    <p>Écris ton idée à ONE, ou fais-le toi-même :</p>
    <div class="choix">
      <button type="button" :disabled="busy" @click="importer.byHand()">Remplir la fiche moi-même</button>
      <button type="button" :disabled="busy" :aria-expanded="asking" @click="asking = !asking">Importer un projet existant</button>
    </div>
    <form v-if="asking" @submit.prevent="send">
      <input v-model="path" aria-label="Dossier ou dépôt GitHub à importer" placeholder="C:\Mes projets\site  ou  https://github.com/nom/depot">
      <button type="submit" class="plein" :disabled="busy || !path.trim()">Lire</button>
    </form>
  </div>
</template>
<style scoped>
.depart { display: flex; flex-direction: column; align-items: center; gap: 10px; color: #a9a6c6; font-size: 14px; }
p { margin: 0; }
.choix { display: flex; flex-wrap: wrap; justify-content: center; gap: 10px; }
button { font: inherit; font-size: 14px; padding: 10px 16px; border: 0; border-radius: 12px; background: #1c1a2e; color: #e8e6f5; cursor: pointer; }
button:disabled { opacity: .5; cursor: not-allowed; }
.plein { background: #7b6ef6; color: #0b0a12; font-weight: 700; }
form { display: flex; gap: 8px; width: min(520px, 90vw); }
input { flex: 1; min-width: 0; padding: 10px 12px; border: 0; border-radius: 12px; background: #151423; color: #e8e6f5; font: inherit; font-size: 14px; }
</style>
