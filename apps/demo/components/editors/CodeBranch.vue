<script setup lang="ts">
// Dans la conversation avec THREE : la branche sur laquelle le Space travaille, la même que dans l'explorateur.
import { NAMES, act, machine, repo } from "~/proto/repo";
const props = defineProps<{ ws: any; say: (text: string) => void }>();
const here = machine(location.href);
async function change(e: Event) {
  const list = e.target as HTMLSelectElement;
  const error = await act(props.ws, { action: "switch", branch: list.value });
  list.value = repo.linked?.branch ?? "";
  if (error) props.say(error);
}
</script>
<template>
  <label v-if="repo.ready && repo.linked" class="branch" :title="`${NAMES[repo.linked.provider]} · ${repo.linked.repo}`">
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 4v16M6 15c8 0 11-2 11-7M17 8a2 2 0 1 0 0-4 2 2 0 0 0 0 4z" /></svg>
    <select :value="repo.linked.branch" aria-label="Branche de THREE" :disabled="repo.busy" @change="change"><option v-for="b in [...new Set([repo.linked.branch, ...repo.branches])]" :key="b" :value="b">{{ b }}</option></select>
  </label>
  <span v-else-if="repo.ready" class="branch"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5h16v11H4zM9 20h6M12 16v4" /></svg>{{ here }}</span>
</template>
<style scoped>
.branch { display: inline-flex; align-items: center; gap: 6px; min-width: 0; margin-left: auto; color: #D9D5FF; font-size: 13px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
svg { flex: 0 0 auto; width: 15px; height: 15px; fill: none; stroke: currentColor; stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
select { min-width: 0; max-width: 130px; border: 0; border-radius: 8px; background: #1C1A2E; color: inherit; padding: 5px 6px; font: inherit; cursor: pointer; text-overflow: ellipsis; }
</style>
