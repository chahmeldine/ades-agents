<script setup lang="ts">
// « Importer mes mots de passe » : un navigateur, un bouton. Les valeurs ne s'affichent jamais.
// Si le navigateur exige ton accord, sa page s'ouvre et le fichier est pris puis supprimé tout seul.
// Aucun navigateur sur la machine (version web) : il reste le fichier exporté, lu ici même.
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { parsePasswords, type Login } from "../proto/passwords";
const emit = defineEmits<{ close: []; done: []; logins: [Login[]] }>();
const file = ref<HTMLInputElement>();
async function read(e: Event) {
  const box = e.target as HTMLInputElement, logins = parsePasswords((await box.files?.[0]?.text()) ?? "");
  box.value = "";
  if (logins?.length) emit("logins", logins); else note.value = "Ce fichier ne contient pas de mots de passe.";
}
const browsers = ref<{ id: string; name: string; direct: boolean }[]>([]), pick = ref(""), note = ref(""), loaded = ref(false);
const step = ref<"choose" | "busy" | "wait" | "done">("choose"), page = ref(""), opened = ref(true);
const chosen = computed(() => browsers.value.find((b) => b.id === pick.value));
const CLICKS: Record<string, string> = {
  chrome: "Télécharger le fichier", chromium: "Télécharger le fichier", brave: "Télécharger le fichier",
  edge: "···, puis Exporter les mots de passe", firefox: "···, puis Exporter les mots de passe",
};
let timer: any, began = 0;
onMounted(async () => {
  try {
    browsers.value = (await $fetch<any>("/api/vault/browsers")).browsers;
    pick.value = browsers.value[0]?.id ?? "";
  } catch (e: any) { note.value = e?.data?.message || "Navigateurs introuvables."; }
  loaded.value = true;
});
onBeforeUnmount(() => clearTimeout(timer));
const post = (body: object) => $fetch<any>("/api/vault/browsers", { method: "POST", body });
function finish(r: any) {
  note.value = `${r.saved} mot${r.saved > 1 ? "s" : ""} de passe dans le Vault.`
    + (r.unread ? ` ${r.unread} illisible${r.unread > 1 ? "s" : ""}.` : "")
    + (r.file && !r.deleted ? ` Supprime toi-même le fichier ${r.file}.` : "");
  step.value = "done";
  emit("done");
}
function fail(e: any) { note.value = e?.data?.message || "L'import a échoué."; step.value = "choose"; }
async function allow() {
  note.value = ""; step.value = "busy"; began = Date.now();
  try {
    const r = await post({ id: pick.value });
    if (!r.waiting) return finish(r);
    page.value = r.page; opened.value = r.opened; step.value = "wait";
    look();
  } catch (e) { fail(e); }
}
// Le fichier exporté est repéré, importé puis supprimé sans rien demander de plus.
function look() {
  timer = setTimeout(async () => {
    const since = Math.ceil((Date.now() - began) / 1000);
    if (since > 600) return fail({ data: { message: "Aucun export reçu. Recommence quand tu veux." } });
    try { const r = await post({ id: "", since }); if (step.value !== "wait") return; if (r.waiting) look(); else finish(r); } catch (e) { fail(e); }
  }, 1500);
}
</script>
<template>
  <div class="veil" @click.self="emit('close')">
    <div class="box" role="dialog" aria-label="Importer mes mots de passe">
      <h2>Importer mes mots de passe</h2>
      <template v-if="step === 'choose' || step === 'busy'">
        <p class="sub">Les agents pourront te connecter aux sites, dans tous les Spaces, sans jamais voir tes mots de passe.</p>
        <p v-if="browsers.length" class="ask">Depuis quel navigateur ?</p>
        <p v-else-if="loaded" class="sub">D'ici, ton navigateur n'est pas accessible. Dans ses réglages, exporte tes mots de passe, puis choisis le fichier.</p>
        <div class="list" role="radiogroup" aria-label="Navigateur">
          <button v-for="b in browsers" :key="b.id" type="button" role="radio" :aria-checked="pick === b.id" :class="{ on: pick === b.id }" :disabled="step === 'busy'" @click="pick = b.id"><img :src="`/logos/${b.id}.svg`" alt="" width="30" height="30" />{{ b.name }}</button>
        </div>
      </template>
      <template v-else-if="step === 'wait' && chosen">
        <div class="now"><img :src="`/logos/${chosen.id}.svg`" alt="" width="44" height="44" /><div><strong>{{ chosen.name }} attend ton accord</strong><p class="sub">Clique « {{ CLICKS[chosen.id] }} », puis Enregistrer.</p></div></div>
        <p v-if="!opened" class="sub">La page ne s'est pas ouverte. Colle cette adresse dans {{ chosen.name }} : <code>{{ page }}</code></p>
        <p class="sub wait" role="status"><span class="vit"></span>La suite est automatique. Le fichier est supprimé juste après.</p>
      </template>
      <p v-if="note" class="sub" role="status">{{ note }}</p>
      <div class="foot">
        <button type="button" :class="{ main: step === 'done' }" @click="emit('close')">{{ step === "done" ? "Fermer" : step === "wait" ? "Annuler" : "Plus tard" }}</button>
        <button v-if="loaded && !browsers.length" type="button" class="main" @click="file?.click()">Choisir le fichier</button>
        <input ref="file" type="file" accept=".csv" aria-label="Fichier de mots de passe" hidden @change="read" />
        <button v-if="chosen && (step === 'choose' || step === 'busy')" type="button" class="main" :disabled="step === 'busy'" @click="allow">{{ step === "busy" ? "Ouverture…" : "Importer" }}</button>
      </div>
    </div>
  </div>
</template>
<style scoped>
.veil { position: fixed; inset: 0; background: rgba(5,4,10,.7); display: grid; place-items: center; z-index: 50; font-family: -apple-system, BlinkMacSystemFont, "Inter", sans-serif; color: #E8E6F5; }
.box { width: min(460px, 92vw); background: #151423; border-radius: 16px; padding: 22px; box-shadow: inset 0 0 0 1px rgba(123,110,246,.3); display: flex; flex-direction: column; gap: 14px; }
h2 { margin: 0; font: 700 20px Syne, sans-serif; } .sub { margin: 0; color: #A9A6C6; font-size: 14px; line-height: 1.5; } .ask { margin: 0; font-weight: 600; } code { color: #D9D5FF; user-select: all; }
.list { display: flex; flex-direction: column; gap: 6px; } .list button { display: flex; align-items: center; gap: 13px; text-align: left; padding: 11px 15px; font-size: 16px; } .list button.on { box-shadow: inset 0 0 0 2px #7B6EF6; }
.now { display: flex; align-items: center; gap: 16px; } .now strong { display: block; margin-bottom: 3px; font-size: 16px; } .wait { display: flex; align-items: center; gap: 9px; }
.foot { display: flex; justify-content: flex-end; gap: 10px; }
button { border: 0; border-radius: 10px; padding: 10px 16px; background: #1C1A2E; color: inherit; cursor: pointer; font-family: inherit; font-weight: 600; }
button.main { background: #7B6EF6; color: #0B0A12; } button:disabled { opacity: .5; }
</style>
