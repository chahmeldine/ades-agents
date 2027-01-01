<script setup lang="ts">
// La fiche du projet : ce que ONE a compris, ce qui manque, et la seule porte vers la création.
import { computed, ref } from "vue";

// `manual` : la page « Créer à la main », qui a sa propre fiche, sans conversation.
const props = defineProps<{ logic: any; importer: any; manual?: boolean }>();
const fiche = computed(() => (props.manual ? props.logic.state.manual?.fiche : props.logic.state.draft?.fiche));
// Rien à montrer tant que la conversation ne parle pas d'un projet.
const shown = computed(() => fiche.value && (props.manual || fiche.value.filled > 0 || props.logic.state.draft?.folder));
// Le minimum pour créer d'abord ; le reste est replié.
const groups = computed(() => {
  const at = (level: number) => (fiche.value?.fields || []).filter((f: any) => f.level === level);
  const later = at(2), filled = later.filter((f: any) => f.filled).length;
  return [{ title: "minimum", later: false, rows: at(1) }, { title: `Pour plus tard, sans obligation : ${filled} sur ${later.length} déjà connus`, later: true, rows: later }].filter((g) => g.rows.length);
});
const busy = computed(() => props.importer.state.busy !== "");
const editing = ref(""), text = ref(""), picked = ref<string[]>([]);

function open(f: any) {
  editing.value = f.id;
  text.value = f.type === "list" ? (f.value || []).join("\n") : f.type === "needs" ? "" : f.value || "";
  picked.value = f.type === "needs" ? [...(f.value || [])] : [];
}
async function save(f: any) {
  // La même définition que le serveur, pour le dire avant d'envoyer ; le serveur reste juge.
  const s = f.schema || {}, typed = text.value.trim();
  if (f.type === "text" && typed && ((s.minLength && typed.length < s.minLength) || (s.pattern && !new RegExp(s.pattern).test(typed)))) {
    props.logic.setState({ toast: `${f.label} : attendu ${s.description || `au moins ${s.minLength} caractères`}.` });
    return;
  }
  const value = f.type === "needs" ? picked.value : f.type === "list" ? text.value.split("\n").map((l) => l.trim()).filter(Boolean) : text.value.trim();
  editing.value = "";
  await (props.manual ? props.importer.byHand(f.id, value) : props.importer.edit(f.id, value));
}
const SOURCE: Record<string, string> = { toi: "de la conversation", document: "d'un document", lien: "d'un lien", ONE: "proposé par ONE", main: "écrit par toi", recherche: "trouvé par ONE" };
</script>
<template>
  <section v-if="shown" class="fiche" aria-label="Fiche du projet">
    <header>
      <h2>Fiche du projet</h2>
      <span>Minimum pour créer : {{ fiche.filled }} sur {{ fiche.total }}</span>
    </header>
    <progress :value="fiche.filled" :max="fiche.total" />
    <component :is="g.later ? 'details' : 'div'" v-for="g in groups" :key="g.title">
      <summary v-if="g.later">{{ g.title }}</summary>
      <ul>
        <li v-for="f in g.rows" :key="f.id" :class="{ vide: !f.filled }">
          <div class="tete">
            <strong>{{ f.label }}</strong>
            <small v-if="f.filled">{{ SOURCE[f.source] || "" }}</small>
            <small v-else-if="f.level === 1" class="manque">à remplir</small>
            <small v-else>sert à {{ f.sert }}</small>
            <button v-if="editing !== f.id" type="button" :aria-label="`${f.filled ? 'Modifier' : 'Remplir'} : ${f.label}`" @click="open(f)">{{ f.filled ? "Modifier" : "Remplir" }}</button>
          </div>
          <template v-if="editing === f.id">
            <div v-if="f.type === 'needs'" class="choix">
              <label v-for="o in f.options" :key="o.id"><input v-model="picked" type="checkbox" :value="o.id"> {{ o.label }}</label>
            </div>
            <select v-else-if="f.type === 'choice'" v-model="text" :aria-label="f.label">
              <option v-for="o in f.options" :key="o.id" :value="o.id">{{ o.label }}</option>
            </select>
            <textarea v-else v-model="text" rows="3" :aria-label="f.label" :placeholder="f.type === 'list' ? 'Une ligne par élément' : f.ask" :minlength="f.schema?.minLength" :maxlength="f.schema?.maxLength" />
            <small v-if="f.schema?.description" class="attendu">Attendu : {{ f.schema.description }}.</small>
            <div class="actions">
              <button type="button" class="plein" @click="save(f)">Enregistrer</button>
              <button type="button" @click="editing = ''">Annuler</button>
            </div>
          </template>
          <p v-else-if="f.filled || f.level === 1">{{ f.filled ? f.text : f.ask }}</p>
        </li>
      </ul>
    </component>
    <div v-if="fiche.spaces?.length" class="spaces">
      <strong>Spaces qui seront créés</strong>
      <small>Calculés depuis « Ce que tu veux faire ». Tu pourras les renommer.</small>
      <ul>
        <li v-for="s in fiche.spaces" :key="s.type">
          <b>{{ s.name }}</b>
          <p>{{ s.needs.length ? s.needs.join(", ") : "La mémoire du projet, toujours créée" }}</p>
        </li>
      </ul>
    </div>
    <p v-if="!fiche.ready" class="note">Il manque {{ fiche.missing.length }} information{{ fiche.missing.length > 1 ? "s" : "" }} pour créer le projet. {{ manual ? "Remplis-les ici." : "Réponds dans la conversation, colle un lien, joins un document, ou remplis ici." }}</p>
    <p v-else class="note">Le minimum est là. Le reste se complète au fil du projet : les agents le demanderont quand ils en auront besoin.</p>
    <button type="button" class="creer" :disabled="!fiche.ready || busy" @click="manual ? importer.confirmByHand() : importer.confirm()">Je valide cette fiche : créer le projet</button>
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
select { margin-top: 8px; padding: 8px 10px; border: 0; border-radius: 10px; background: #0b0a12; color: #e8e6f5; font: inherit; font-size: 14px; }
.spaces { display: flex; flex-direction: column; gap: 6px; }
.spaces ul { flex-direction: row; flex-wrap: wrap; }
.spaces li { flex: 1 1 200px; }
.attendu { display: block; margin-top: 4px; }
summary { cursor: pointer; font-size: 13.5px; color: #a79efa; margin-bottom: 8px; }
.choix { display: flex; flex-wrap: wrap; gap: 6px 14px; margin-top: 8px; font-size: 13.5px; }
.actions { display: flex; gap: 8px; margin-top: 8px; }
.plein { background: #7b6ef6; color: #0b0a12; font-weight: 700; }
.creer { padding: 12px 18px; border-radius: 12px; background: #7b6ef6; color: #0b0a12; font-size: 14.5px; font-weight: 700; }
.creer:disabled { background: #252238; color: #8c89a8; cursor: not-allowed; }
</style>
