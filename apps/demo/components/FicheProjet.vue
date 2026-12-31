<script setup lang="ts">
// La fiche du projet : ce que ONE a compris, ce qui manque, et la seule porte vers la création.
import { computed, ref } from "vue";

const props = defineProps<{ logic: any; importer: any }>();
const fiche = computed(() => props.logic.state.draft?.fiche);
// Rien à montrer tant que la conversation ne parle pas d'un projet.
const shown = computed(() => fiche.value && (fiche.value.filled > 0 || props.logic.state.draft?.folder));
const busy = computed(() => props.importer.state.busy !== "");
const editing = ref(""), text = ref(""), picked = ref<string[]>([]);

function open(f: any) {
  editing.value = f.id;
  text.value = f.type === "list" ? (f.value || []).join("\n") : f.type === "needs" ? "" : f.value || "";
  picked.value = f.type === "needs" ? [...(f.value || [])] : [];
}
async function save(f: any) {
  const value = f.type === "needs" ? picked.value : f.type === "list" ? text.value.split("\n").map((l) => l.trim()).filter(Boolean) : text.value.trim();
  editing.value = "";
  await props.importer.edit(f.id, value);
}
const SOURCE: Record<string, string> = { toi: "de la conversation", document: "d'un document", lien: "d'un lien", ONE: "proposé par ONE", main: "écrit par toi" };
</script>
<template>
  <section v-if="shown" class="fiche" aria-label="Fiche du projet">
    <header>
      <h2>Fiche du projet</h2>
      <span>{{ fiche.filled }} sur {{ fiche.total }} remplis</span>
    </header>
    <progress :value="fiche.filled" :max="fiche.total" />
    <ul>
      <li v-for="f in fiche.fields" :key="f.id" :class="{ vide: !f.filled }">
        <div class="tete">
          <strong>{{ f.label }}</strong>
          <small v-if="f.filled">{{ SOURCE[f.source] || "" }}</small>
          <small v-else class="manque">à remplir</small>
          <button v-if="editing !== f.id" type="button" :aria-label="`${f.filled ? 'Modifier' : 'Remplir'} : ${f.label}`" @click="open(f)">{{ f.filled ? "Modifier" : "Remplir" }}</button>
        </div>
        <template v-if="editing === f.id">
          <div v-if="f.type === 'needs'" class="choix">
            <label v-for="o in f.options" :key="o.id"><input v-model="picked" type="checkbox" :value="o.id"> {{ o.label }}</label>
          </div>
          <textarea v-else v-model="text" rows="3" :aria-label="f.label" :placeholder="f.type === 'list' ? 'Une ligne par élément' : f.ask" />
          <div class="actions">
            <button type="button" class="plein" @click="save(f)">Enregistrer</button>
            <button type="button" @click="editing = ''">Annuler</button>
          </div>
        </template>
        <p v-else>{{ f.filled ? f.text : f.ask }}</p>
      </li>
    </ul>
    <p v-if="!fiche.ready" class="note">ONE ne peut pas créer le projet : il manque {{ fiche.missing.length }} information{{ fiche.missing.length > 1 ? "s" : "" }}. Réponds dans la conversation, colle un lien, joins un document, ou remplis ici.</p>
    <p v-else class="note">La fiche est complète. Relis-la : elle deviendra le référentiel que tous les agents du projet respectent.</p>
    <button type="button" class="creer" :disabled="!fiche.ready || busy" @click="importer.confirm()">Je valide cette fiche : créer le projet</button>
  </section>
</template>
<style scoped>
.fiche { display: flex; flex-direction: column; gap: 12px; width: 100%; max-width: 780px; box-sizing: border-box; padding: 18px; border-radius: 16px; background: #151423; }
header { display: flex; justify-content: space-between; align-items: baseline; gap: 12px; }
h2 { margin: 0; font-size: 16px; }
header span, small { color: #a9a6c6; font-size: 12.5px; }
progress { width: 100%; height: 6px; border: 0; border-radius: 99px; overflow: hidden; background: #252238; appearance: none; }
progress::-webkit-progress-bar { background: #252238; }
progress::-webkit-progress-value { background: #7b6ef6; }
progress::-moz-progress-bar { background: #7b6ef6; }
ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 8px; }
li { padding: 10px 12px; border-radius: 12px; background: #1c1a2e; }
li.vide { background: transparent; box-shadow: inset 0 0 0 1px #2c2944; }
.tete { display: flex; align-items: baseline; gap: 10px; }
.tete strong { font-size: 13.5px; }
.tete button { margin-left: auto; }
.manque { color: #a79efa; }
p { margin: 4px 0 0; font-size: 14px; line-height: 1.5; white-space: pre-wrap; overflow-wrap: anywhere; color: #e8e6f5; }
li.vide p, .note { color: #a9a6c6; }
button { font: inherit; font-size: 13px; padding: 4px 10px; border: 0; border-radius: 8px; background: transparent; color: #a79efa; cursor: pointer; }
textarea { width: 100%; box-sizing: border-box; margin-top: 8px; padding: 10px; border: 0; border-radius: 10px; background: #0b0a12; color: #e8e6f5; font: inherit; font-size: 14px; resize: vertical; }
.choix { display: flex; flex-wrap: wrap; gap: 6px 14px; margin-top: 8px; font-size: 13.5px; }
.actions { display: flex; gap: 8px; margin-top: 8px; }
.plein { background: #7b6ef6; color: #0b0a12; font-weight: 700; }
.creer { padding: 12px 18px; border-radius: 12px; background: #7b6ef6; color: #0b0a12; font-size: 14.5px; font-weight: 700; }
.creer:disabled { background: #252238; color: #8c89a8; cursor: not-allowed; }
</style>
