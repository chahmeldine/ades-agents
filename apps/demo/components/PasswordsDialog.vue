<script setup lang="ts">
// « Importer mes mots de passe » : choisir son navigateur, puis Importer. Les valeurs ne s'affichent jamais.
import { onMounted, ref } from "vue";
const emit = defineEmits<{ close: []; done: [] }>();
const browsers = ref<{ id: string; name: string; direct: boolean }[]>([]), pick = ref(""), note = ref(""), busy = ref(false), loaded = ref(false), finished = ref(false);
const chosen = () => browsers.value.find((b) => b.id === pick.value);
const STEPS: Record<string, string> = {
  firefox: "Dans Firefox : menu ☰, Mots de passe, les trois points, Exporter les mots de passe.",
  edge: "Dans Edge : Paramètres, Profils, Mots de passe, les trois points, Exporter.",
  other: "Dans le navigateur : Paramètres, Gestionnaire de mots de passe, Paramètres, Exporter les mots de passe.",
};
onMounted(async () => {
  try {
    browsers.value = (await $fetch<any>("/api/vault/browsers")).browsers;
    pick.value = browsers.value[0]?.id ?? "";
  } catch (e: any) { note.value = e?.data?.message || "Navigateurs introuvables."; }
  loaded.value = true;
});
async function run(id: string) {
  busy.value = true;
  note.value = "Import en cours… Si ton ordinateur demande un accord, accepte-le.";
  try {
    const r = await $fetch<any>("/api/vault/browsers", { method: "POST", body: { id } });
    note.value = `${r.saved} mot(s) de passe importé(s) dans le Vault.`
      + (r.unread ? ` ${r.unread} illisible(s).` : "")
      + (r.file ? (r.deleted ? " Le fichier exporté a été supprimé." : ` Supprime toi-même le fichier ${r.file}.`) : "");
    finished.value = true;
    emit("done");
  } catch (e: any) { note.value = e?.data?.message || "L'import a échoué."; } finally { busy.value = false; }
}
</script>
<template>
  <div class="veil" @click.self="emit('close')">
    <div class="box" role="dialog" aria-label="Importer mes mots de passe">
      <h2>Importer mes mots de passe</h2>
      <p class="sub">Ils vont dans le Vault. Les agents peuvent te connecter avec, sans jamais les voir.</p>
      <p v-if="loaded && !browsers.length" class="sub">Aucun navigateur trouvé. Exporte tes mots de passe en CSV, puis clique « J'ai exporté ».</p>
      <div class="list" role="radiogroup" aria-label="Navigateur">
        <button v-for="b in browsers" :key="b.id" type="button" role="radio" :aria-checked="pick === b.id" :class="{ on: pick === b.id }" @click="pick = b.id">{{ b.name }}</button>
      </div>
      <p v-if="loaded && !chosen()?.direct" class="sub">{{ STEPS[pick] ?? STEPS.other }} Enregistre le fichier dans Téléchargements, puis clique « J'ai exporté ».</p>
      <p v-if="note" class="sub" role="status">{{ note }}</p>
      <div class="foot">
        <button type="button" @click="emit('close')">{{ finished ? "Fermer" : "Plus tard" }}</button>
        <button v-if="chosen()?.direct" type="button" class="main" :disabled="busy" @click="run(pick)">Importer</button>
        <button v-else type="button" class="main" :disabled="busy || !loaded" @click="run('')">J'ai exporté</button>
      </div>
      <button v-if="chosen()?.direct" type="button" class="link" :disabled="busy" @click="run('')">J'ai plutôt un fichier exporté</button>
    </div>
  </div>
</template>
<style scoped>
.veil { position: fixed; inset: 0; background: rgba(5,4,10,.7); display: grid; place-items: center; z-index: 50; font-family: -apple-system, BlinkMacSystemFont, "Inter", sans-serif; color: #E8E6F5; }
.box { width: min(460px, 92vw); background: #151423; border-radius: 16px; padding: 22px; box-shadow: inset 0 0 0 1px rgba(123,110,246,.3); display: flex; flex-direction: column; gap: 12px; }
h2 { margin: 0; font: 700 20px Syne, sans-serif; } .sub { margin: 0; color: #A9A6C6; font-size: 14px; line-height: 1.5; }
.list { display: flex; flex-direction: column; gap: 6px; } .list button { text-align: left; padding: 13px 15px; font-size: 16px; } .list button.on { box-shadow: inset 0 0 0 2px #7B6EF6; }
.foot { display: flex; justify-content: flex-end; gap: 10px; }
button { border: 0; border-radius: 10px; padding: 10px 16px; background: #1C1A2E; color: inherit; cursor: pointer; font-family: inherit; font-weight: 600; }
button.main { background: #7B6EF6; color: #0B0A12; } button:disabled { opacity: .5; } .link { background: transparent; color: #A79EFA; padding: 0; align-self: flex-end; font-size: 13px; }
</style>
