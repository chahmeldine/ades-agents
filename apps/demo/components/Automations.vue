<script setup lang="ts">
// Ce qui se répète : à heure fixe, ou quand une page change. Vu par projet (TWO exécute) ou pour tout le compte.
import { computed, onMounted, ref, watch } from "vue";
const props = defineProps<{ logic: any; ws: any }>();
const EVERY = [[60, "Toutes les heures"], [1440, "Chaque jour"], [10080, "Chaque semaine"]] as const;
const project = computed(() => (props.logic.state.page === "project" ? props.logic.state.project : ""));
const projects = computed(() => (props.logic.state.pNew || []).filter((p: any) => !(props.logic.state.pGone || []).includes(p.id)));
const rules = ref<any[]>([]), text = ref(""), when = ref("1440"), url = ref(""), note = ref(""), removing = ref("");
const shown = computed(() => rules.value.filter((r) => !project.value || r.project === project.value));
const post = async (body: any) => {
  note.value = "";
  try { await $fetch("/api/ui/automations", { method: "POST", body }); return true; }
  catch (e: any) { note.value = e?.data?.message ?? "Une erreur est survenue"; return false; }
  finally { await load(); }
};
async function load() { rules.value = await $fetch<any[]>("/api/ui/automations/all").catch(() => []); }
const spaces = () => JSON.stringify(props.ws.names.spaces ?? []);
// Les Spaces ont pu changer depuis la création d'une automatisation : on les lui redonne.
async function refresh() {
  await load();
  if (project.value && props.ws.names.spaces?.length && rules.value.some((r) => r.project === project.value && !r.space)) await post({ action: "spaces", id: project.value, specs: spaces() });
}
onMounted(refresh);
watch(project, refresh);
async function add() {
  const page = when.value === "page";
  const ok = await post({ action: "add", rule: { project: project.value, project_name: props.ws.names.project, space: "", space_name: "", space_type: "", specs: spaces(), trigger: page ? "page" : "every", filter: page ? url.value.trim() : "", minutes: page ? 60 : Number(when.value), instruction: text.value.trim() } });
  if (ok) { text.value = ""; url.value = ""; }
}
const often = (m: number) => EVERY.find((e) => e[0] === m)?.[1] ?? `Toutes les ${m} min`;
const label = (r: any) => r.trigger === "every" ? often(r.minutes) : r.trigger === "page" ? `Quand ${r.filter} change` : `À chaque mail${r.filter ? ` « ${r.filter} »` : ""}`;
const open = (id: string) => props.logic.setState({ page: "project", project: id, sub: "autos" });
</script>
<template>
  <div class="autos">
    <h1>Automatisations</h1>
    <p class="sous">{{ project ? "Ce que TWO refait sans que tu le demandes." : "Tout ce qui se répète, sur tous tes projets." }} Elles tournent tant qu'ADES SYSTEM est ouvert.</p>
    <form v-if="project" @submit.prevent="add">
      <textarea v-model="text" rows="3" aria-label="Que doit faire TWO ?" placeholder="Que doit faire TWO ? Ex. : fais le point sur l'avancement et prépare le message de la semaine." />
      <div class="ligne">
        <select v-model="when" aria-label="Quand">
          <option v-for="e in EVERY" :key="e[0]" :value="String(e[0])">{{ e[1] }}</option>
          <option value="page">Quand une page web change</option>
        </select>
        <input v-if="when === 'page'" v-model="url" aria-label="Adresse de la page" placeholder="https://…">
        <button type="submit" class="plein" :disabled="!text.trim() || (when === 'page' && !url.trim())">Ajouter</button>
      </div>
    </form>
    <div v-else-if="projects.length" class="ligne">
      <span class="sous">Ajouter dans :</span>
      <button v-for="p in projects" :key="p.id" type="button" @click="open(p.id)">{{ p.name }}</button>
    </div>
    <p v-if="note" class="note" role="alert">{{ note }}</p>
    <p v-if="!shown.length" class="sous">Aucune automatisation pour l'instant.</p>
    <ul>
      <li v-for="r in shown" :key="r.id" :class="{ off: !r.enabled }">
        <div class="corps">
          <strong>{{ r.instruction.replace(/^workflow:/, "Workflow ") }}</strong>
          <small>{{ label(r) }}<template v-if="!project"> · {{ r.project_name }}</template><template v-if="r.space"> · Space {{ r.space_name }}</template><template v-if="!r.enabled"> · en pause</template></small>
        </div>
        <button v-if="r.trigger === 'every' && r.enabled" type="button" @click="post({ action: 'now', id: r.id })">Lancer</button>
        <button type="button" @click="post({ action: r.enabled ? 'off' : 'on', id: r.id })">{{ r.enabled ? "Pause" : "Reprendre" }}</button>
        <button type="button" @click="removing === r.id ? post({ action: 'delete', id: r.id }) : (removing = r.id)">{{ removing === r.id ? "Confirmer" : "Supprimer" }}</button>
      </li>
    </ul>
  </div>
</template>
<style scoped>
.autos { flex: 1; min-width: 0; min-height: 0; overflow-y: auto; padding: 30px 36px 60px; display: flex; flex-direction: column; gap: 14px; color: #e8e6f5; }
h1 { margin: 0; font-size: 28px; font-weight: 700; }
p { margin: 0; }
.sous { color: #a9a6c6; font-size: 14.5px; }
.note { color: #a79efa; font-size: 14px; }
form { max-width: 760px; display: flex; flex-direction: column; gap: 8px; padding: 14px; border-radius: 16px; background: #151423; }
textarea, input, select { padding: 10px 12px; border: 0; border-radius: 10px; background: #1c1a2e; color: #e8e6f5; font: inherit; font-size: 14.5px; }
textarea { resize: vertical; }
input { flex: 1; min-width: 180px; }
.ligne { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
ul { list-style: none; margin: 0; padding: 0; max-width: 760px; display: flex; flex-direction: column; gap: 8px; }
li { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 13px 16px; border-radius: 14px; background: #151423; }
li.off strong { color: #a9a6c6; }
.corps { flex: 1 1 260px; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
strong { font-size: 14.5px; font-weight: 600; overflow-wrap: anywhere; }
small { color: #a9a6c6; font-size: 12.5px; overflow-wrap: anywhere; }
button { font: inherit; font-size: 13.5px; padding: 8px 12px; border: 0; border-radius: 9px; background: #1c1a2e; color: #a79efa; cursor: pointer; }
.plein { background: #7b6ef6; color: #0b0a12; font-weight: 700; }
.plein:disabled { background: #252238; color: #8c89a8; cursor: not-allowed; }
</style>
