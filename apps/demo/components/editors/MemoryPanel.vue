<script setup lang="ts">
// Ce que les agents ont appris du projet, et les fichiers devenus périmés. La personne valide, corrige ou retire.
import { ref, watch } from "vue";
const props = defineProps<{ ws: any }>();
const ws = props.ws;
const tab = ref<"" | "memory" | "stale">(""), entries = ref<any[]>([]), stale = ref<any[]>([]), editing = ref(""), rule = ref(""), note = ref("");
const spaceName = (key: string) => (key ? ws.names.spaces.find((s: any) => s.key === key)?.name ?? key : "Projet");
async function load() {
  const query = { project: ws.project };
  const [m, s] = await Promise.all([$fetch<any>("/api/ui/memory", { query }).catch(() => []), $fetch<any>("/api/ui/stale", { query }).catch(() => [])]);
  entries.value = Array.isArray(m) ? m : [];
  stale.value = Array.isArray(s) ? s : [];
}
async function act(id: string, action: "approve" | "retire" | "revise") {
  note.value = "";
  try {
    await $fetch("/api/ui/memory", { method: "POST", query: { project: ws.project }, headers: { "x-acrom": "memory" }, body: { id, action, rule: action === "revise" ? rule.value.trim() : "" } });
    editing.value = "";
  } catch (e: any) { note.value = e.data?.message ?? e.message; }
  await load();
}
const edit = (e: any) => { editing.value = e.id; rule.value = e.rule; };
watch(() => [ws.project, ws.entries.map((e: any) => e.at).join()], load, { immediate: true });
</script>
<template>
  <div class="mem">
    <div class="tabs">
      <button type="button" :aria-expanded="tab === 'memory'" @click="tab = tab === 'memory' ? '' : 'memory'">Mémoire des agents ({{ entries.length }})</button>
      <button type="button" :aria-expanded="tab === 'stale'" @click="tab = tab === 'stale' ? '' : 'stale'">Périmés ({{ stale.length }})</button>
    </div>
    <template v-if="tab === 'memory'">
      <p v-if="!entries.length">Les agents n'ont encore rien retenu de ce projet.</p>
      <div v-for="e in entries" :key="e.id" class="line">
        <form v-if="editing === e.id" @submit.prevent="act(e.id, 'revise')"><input v-model="rule" aria-label="Règle corrigée" required /><button type="submit">Enregistrer</button><button type="button" @click="editing = ''">Annuler</button></form>
        <template v-else>
          <span>{{ e.rule }} <i>· {{ spaceName(e.space) }} · {{ e.status === "stable" ? "validé" : "à valider" }}</i></span>
          <span class="acts"><button v-if="e.status !== 'stable'" type="button" @click="act(e.id, 'approve')">Valider</button><button type="button" @click="edit(e)">Corriger</button><button type="button" @click="act(e.id, 'retire')">Retirer</button></span>
        </template>
      </div>
    </template>
    <template v-if="tab === 'stale'">
      <p v-if="!stale.length">Rien n'est périmé.</p>
      <div v-for="s in stale" :key="s.artefact" class="line"><span><b>{{ s.path }}</b> <i>· {{ spaceName(s.space) }} · {{ s.why }}</i></span></div>
    </template>
    <p v-if="note" role="status">{{ note }}</p>
  </div>
</template>
<style scoped>
.mem { margin-top: 6px; padding-top: 4px; border-top: 1px solid rgba(232,230,245,.08); } .tabs { display: flex; flex-direction: column; } .tabs button { text-align: left; color: #E8E6F5; padding: 7px 10px; } .tabs button:hover, .tabs button[aria-expanded="true"] { background: rgba(232,230,245,.07); }
.line, .mem > p { padding: 0 10px; }
button { border: 0; border-radius: 7px; background: transparent; color: #A79EFA; padding: 3px 7px; font: inherit; cursor: pointer; } button[aria-expanded="true"], button:hover { background: #1C1A2E; }
.line { display: flex; justify-content: space-between; align-items: center; gap: 8px; min-height: 28px; } .acts { flex: none; }
i { color: #9A97B5; font-style: normal; } p { margin: 6px 0; color: #A9A6C6; }
form { display: flex; gap: 6px; flex: 1; } input { flex: 1; min-width: 0; border: 0; border-radius: 8px; background: #0B0A12; color: #E8E6F5; padding: 6px 8px; font: inherit; }
</style>
