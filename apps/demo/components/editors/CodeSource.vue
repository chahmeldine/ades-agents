<script setup lang="ts">
// Au-dessus des fichiers d'un Space de code : où ils sont, quel dépôt, quelle branche, et ce qui n'est pas envoyé.
import { ref, watch } from "vue";
import { NAMES, act, loadRepo, machine, repo, review, waiting } from "~/proto/repo";
const props = defineProps<{ ws: any }>();
const open = ref(false), naming = ref(false), fresh = ref("");
const provider = ref("github"), name = ref(""), token = ref(""), message = ref("");
const here = machine(location.href);

async function connect() {
  const error = await act(props.ws, { action: "connect", provider: provider.value, repo: name.value, token: token.value });
  token.value = "";
  if (!error) open.value = false;
}
async function create() {
  if (!(await act(props.ws, { action: "branch", branch: fresh.value }))) { fresh.value = ""; naming.value = false; }
}
async function push() { if (!(await act(props.ws, { action: "push", message: message.value }))) message.value = ""; }
async function change(e: Event) {
  const list = e.target as HTMLSelectElement;
  await act(props.ws, { action: "switch", branch: list.value });
  list.value = repo.linked?.branch ?? "";
}
// Un fichier écrit par la personne ou par un agent change ce qui reste à envoyer.
watch(() => [props.ws.spaceKey, props.ws.entries], () => loadRepo(props.ws), { immediate: true });
</script>
<template>
  <div v-if="repo.ready" class="source" aria-label="Où est le code">
    <p class="line"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5h16v11H4zM9 20h6M12 16v4" /></svg><span>{{ here }}</span></p>
    <p v-if="repo.copy" class="line"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 18a4 4 0 0 1-.5-8A6 6 0 0 1 18 9a4.500 4.500 0 0 1-.5 9z" /></svg><span :title="repo.copy">Copié dans {{ repo.copy }}</span></p>
    <form v-if="open" @submit.prevent="connect">
      <select v-model="provider" aria-label="Service"><option value="github">GitHub</option><option value="gitlab">GitLab</option></select>
      <input v-model="name" aria-label="Dépôt" placeholder="compte/depot" required />
      <input v-model="token" type="password" autocomplete="off" aria-label="Clé d'accès" :placeholder="repo.tokens[provider] ? 'Clé déjà dans le Vault' : 'Clé d\'accès (dépôt privé)'" />
      <div class="row"><button type="submit" class="main" :disabled="repo.busy">{{ repo.busy ? "Connexion…" : "Connecter" }}</button><button type="button" class="quiet" @click="open = false">Annuler</button></div>
    </form>
    <template v-else-if="repo.linked">
      <p class="line"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 3h13v15H6a2 2 0 0 0-2 2V5a2 2 0 0 1 2-2zM4 20a2 2 0 0 0 2 2h13v-4" /></svg><span :title="repo.linked.repo">{{ NAMES[repo.linked.provider] }} · {{ repo.linked.repo }}</span></p>
      <form v-if="naming" @submit.prevent="create">
        <input v-model="fresh" aria-label="Nom de la nouvelle branche" placeholder="nom-de-branche" required />
        <div class="row"><button type="submit" class="main" :disabled="repo.busy">Créer</button><button type="button" class="quiet" @click="naming = false">Annuler</button></div>
      </form>
      <div v-else class="line"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 4v16M6 15c8 0 11-2 11-7M17 8a2 2 0 1 0 0-4 2 2 0 0 0 0 4z" /></svg>
        <select :value="repo.linked.branch" aria-label="Branche" :disabled="repo.busy" @change="change"><option v-for="b in [...new Set([repo.linked.branch, ...repo.branches])]" :key="b" :value="b">{{ b }}</option></select>
      </div>
      <p class="state" :class="{ due: repo.pending }">{{ waiting(repo.pending) }}</p>
      <input v-if="repo.pending" v-model="message" aria-label="Message du commit" placeholder="Qu'as-tu changé ?" />
      <div class="row"><button type="button" :class="{ main: repo.pending }" :disabled="repo.busy" @click="push">Envoyer</button><button type="button" :disabled="repo.busy" @click="act(ws, { action: 'pull' })">Récupérer</button><button v-if="!naming" type="button" @click="naming = true">+ Branche</button></div>
      <div class="row"><a :href="review(repo.linked)" target="_blank" rel="noopener noreferrer">Demande de fusion ↗</a><button type="button" class="quiet" @click="open = true">Changer</button></div>
    </template>
    <button v-else type="button" class="wide" @click="open = true">Connecter GitHub ou GitLab</button>
    <p v-if="repo.note" role="status" class="state due">{{ repo.note }}</p>
  </div>
</template>
<style scoped>
.source { display: flex; flex-direction: column; gap: 6px; margin: 10px 10px 2px; padding: 10px; border-radius: 12px; background: #1C1A2E; color: #E8E6F5; font-size: 13px; }
p { margin: 0; }
.line { display: flex; align-items: center; gap: 8px; min-width: 0; } .line span { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
svg { flex: 0 0 auto; width: 15px; height: 15px; fill: none; stroke: #A79EFA; stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
form { display: flex; flex-direction: column; gap: 6px; } .row { display: flex; align-items: center; gap: 0; white-space: nowrap; }
button { flex: 0 0 auto; border: 0; border-radius: 8px; background: transparent; color: #A79EFA; padding: 5px; font: inherit; cursor: pointer; } button:disabled { opacity: .5; cursor: default; }
.main { background: #7B6EF6; color: #0B0A12; font-weight: 700; padding: 5px 7px; } .quiet { color: #A9A6C6; } .wide { text-align: left; padding: 2px 0; }
input, select { box-sizing: border-box; width: 100%; min-width: 0; border: 0; border-radius: 8px; background: #0B0A12; color: #E8E6F5; padding: 6px 8px; font: inherit; } .line select { flex: 1; width: 0; }
.state { color: #A9A6C6; font-size: 12px; line-height: 1.4; } .due { color: #D9D5FF; }
a { color: #A79EFA; text-decoration: none; padding: 5px; }
</style>
