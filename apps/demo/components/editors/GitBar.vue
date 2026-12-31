<script setup lang="ts">
// Relie le Space de code à un dépôt GitHub ou GitLab, puis récupère ou envoie.
import { ref, watch } from "vue";
const props = defineProps<{ ws: any }>();
const linked = ref<{ provider: string; repo: string; branch: string } | null>(null);
const tokens = ref<Record<string, boolean>>({});
const available = ref(false), open = ref(false), busy = ref(false), note = ref("");
const branches = ref<string[]>([]), fresh = ref(""), naming = ref(false);
const provider = ref("github"), repo = ref(""), token = ref(""), message = ref("");
const query = () => ({ project: props.ws.project, space: props.ws.space });
const NAMES: Record<string, string> = { github: "GitHub", gitlab: "GitLab" };

async function send(body: Record<string, string>) {
  return await $fetch<any>("/api/ui/git", { method: "POST", query: query(), headers: { "x-acrom": "git" }, body });
}
/** Les branches du dépôt distant, demandées quand un dépôt est relié. */
async function listBranches() {
  branches.value = linked.value ? (await send({ action: "branches" }).catch((e) => { note.value = e.data?.message ?? e.message; return null; }))?.branches ?? [] : [];
}
async function move(action: "switch" | "branch", branch: string) {
  busy.value = true; note.value = "";
  try {
    linked.value = (await send({ action, branch })).linked;
    fresh.value = ""; naming.value = false;
    await listBranches();
  } catch (e: any) { note.value = e.data?.message ?? e.message; await load(); }
  finally { busy.value = false; await props.ws.refresh?.(); }
}
/** La page du service où ouvrir une demande de fusion pour la branche courante. */
const review = () => {
  const l = linked.value!;
  return l.provider === "gitlab" ? `https://gitlab.com/${l.repo}/-/merge_requests/new?merge_request%5Bsource_branch%5D=${encodeURIComponent(l.branch)}` : `https://github.com/${l.repo}/compare/${encodeURIComponent(l.branch)}?expand=1`;
};
async function load() {
  const r = await $fetch<any>("/api/ui/git", { query: query() }).catch(() => null);
  available.value = !!r && typeof r === "object" && "linked" in r;
  linked.value = r?.linked ?? null;
  tokens.value = r?.tokens ?? {};
  await listBranches();
}
async function run(action: string) {
  busy.value = true; note.value = "";
  try {
    const r = await $fetch<any>("/api/ui/git", { method: "POST", query: query(), headers: { "x-acrom": "git" }, body: { action, provider: provider.value, repo: repo.value, token: token.value, message: message.value } });
    if (action === "connect") { open.value = false; linked.value = r.linked; tokens.value = r.tokens; await listBranches(); }
    else { note.value = r.message; message.value = ""; }
  } catch (e: any) { note.value = e.data?.message ?? e.message; }
  finally { token.value = ""; busy.value = false; await props.ws.refresh?.(); }
}
watch(() => props.ws.spaceKey, load, { immediate: true });
</script>
<template>
  <div v-if="available" class="git">
    <template v-if="linked">
      <span class="repo">{{ NAMES[linked.provider] }} · {{ linked.repo }}</span>
      <select :value="linked.branch" aria-label="Branche" :disabled="busy" @change="move('switch', ($event.target as HTMLSelectElement).value)">
        <option v-for="b in [...new Set([linked.branch, ...branches])]" :key="b" :value="b">{{ b }}</option>
      </select>
      <form v-if="naming" @submit.prevent="move('branch', fresh)">
        <input v-model="fresh" aria-label="Nom de la nouvelle branche" placeholder="nom-de-branche" required />
        <button type="submit" :disabled="busy">Créer</button>
        <button type="button" class="quiet" @click="naming = false">Annuler</button>
      </form>
      <button v-else type="button" @click="naming = true">+ Branche</button>
      <input v-model="message" aria-label="Message du commit" placeholder="Qu'as-tu changé ?" />
      <button type="button" :disabled="busy" @click="run('pull')">Récupérer</button>
      <button type="button" :disabled="busy" @click="run('push')">Envoyer</button>
      <a :href="review()" target="_blank" rel="noopener noreferrer">Demande de fusion ↗</a>
      <button type="button" class="quiet" @click="linked = null; open = true">Changer de dépôt</button>
    </template>
    <button v-else-if="!open" type="button" @click="open = true">Connecter GitHub ou GitLab</button>
    <form v-else @submit.prevent="run('connect')">
      <select v-model="provider" aria-label="Service"><option value="github">GitHub</option><option value="gitlab">GitLab</option></select>
      <input v-model="repo" aria-label="Dépôt" placeholder="compte/depot" required />
      <input v-model="token" type="password" autocomplete="off" aria-label="Clé d'accès" :placeholder="tokens[provider] ? 'Clé déjà dans le Vault' : 'Clé d\'accès (dépôt privé)'" />
      <button type="submit" :disabled="busy">{{ busy ? "Connexion…" : "Connecter" }}</button>
      <button type="button" class="quiet" @click="open = false; load()">Annuler</button>
    </form>
    <span v-if="note" role="status" class="note">{{ note }}</span>
  </div>
</template>
<style scoped>
.git, form { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
.git { padding: 6px 12px; font-size: 13px; color: #A9A6C6; }
button { border: 0; background: transparent; color: #A79EFA; padding: 4px 6px; font: inherit; cursor: pointer; } button:disabled { opacity: .5; cursor: default; } .quiet { color: #8C89A8; }
input, select { border: 0; border-radius: 8px; background: #151423; color: #E8E6F5; padding: 6px 10px; font: inherit; min-width: 0; }
.note { color: #D9D5FF; }
a { color: #A79EFA; text-decoration: none; }
</style>
