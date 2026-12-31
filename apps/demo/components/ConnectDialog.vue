<script setup lang="ts">
const props = defineProps<{ tool: string; kind: string }>();
const emit = defineEmits<{ close: []; done: [message: string] }>();
// Une commande installée sur la machine ne prend qu'un jeton.
const WAYS = props.kind === "Commande" ? ([["token", "Access token"]] as const) : props.kind === "API" ? ([["api", "Clé API"], ["token", "Access token"]] as const) : ([["mcp", "MCP"], ["api", "Clé API"], ["token", "Access token"]] as const);
const method = ref<"mcp" | "api" | "token">(WAYS[0]![0]), url = ref(""), value = ref(""), error = ref("");
async function connect() {
  error.value = "";
  try {
    const r = await $fetch<any>("/api/tools/connect", { method: "POST", body: { tool: props.tool, method: method.value, url: url.value.trim(), value: value.value } });
    value.value = "";
    emit("done", r.message);
  } catch (e: any) { error.value = e.data?.message ?? e.message; }
}
</script>
<template>
  <div class="veil" @click.self="emit('close')">
    <form class="box" role="dialog" :aria-label="`Connecter ${tool}`" @submit.prevent="connect">
      <h2>Connecter {{ tool }}</h2>
      <div class="ways"><button v-for="[id, label] in WAYS" :key="id" type="button" :class="{ on: method === id }" @click="method = id">{{ label }}</button></div>
      <input v-if="method === 'mcp'" v-model="url" aria-label="Adresse du serveur MCP" placeholder="Adresse du serveur MCP (https://…)" />
      <input v-model="value" type="password" autocomplete="off" aria-label="Secret" :placeholder="method === 'mcp' ? 'Jeton (si le serveur en demande un)' : method === 'api' ? 'Clé API' : 'Access token'" />
      <p class="sub">La valeur est rangée dans le Vault et ne sera plus affichée.</p>
      <p v-if="error" class="sub">⚠ {{ error }}</p>
      <div class="foot"><button type="button" @click="emit('close')">Fermer</button><button class="main" type="submit">Connecter</button></div>
    </form>
  </div>
</template>
<style scoped>
.veil { position: fixed; inset: 0; background: rgba(5,4,10,.7); display: grid; place-items: center; z-index: 50; font-family: -apple-system, BlinkMacSystemFont, "Inter", sans-serif; color: #E8E6F5; }
.box { width: 420px; background: #151423; border-radius: 16px; padding: 22px; box-shadow: inset 0 0 0 1px rgba(123,110,246,.3); display: flex; flex-direction: column; gap: 10px; }
h2 { margin: 0; font: 700 20px Syne, sans-serif; } .sub { margin: 0; color: #A9A6C6; font-size: 13.5px; }
input { background: #252238; border: 0; border-radius: 10px; padding: 11px 13px; color: inherit; font-family: inherit; }
.ways { display: flex; gap: 6px; } .ways button { flex: 1; } .ways button.on { background: rgba(123,110,246,.25); box-shadow: inset 0 0 0 1px #7B6EF6; }
button { border: 0; border-radius: 10px; padding: 10px 16px; background: #252238; color: inherit; cursor: pointer; font-family: inherit; font-weight: 600; }
.foot { display: flex; justify-content: flex-end; gap: 8px; } button.main { background: #7B6EF6; color: #0B0A12; }
</style>
