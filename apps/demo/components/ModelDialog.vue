<script setup lang="ts">
// Ajouter une famille : tous les moyens sont montrés, les indisponibles avec leur raison.
import { KINDS } from "~/proto/live";
const props = defineProps<{ family: any }>();
const emit = defineEmits<{ close: []; changed: [] }>();
const options = ref<any[]>([]), method = ref(""), secret = ref(""), message = ref(""), error = ref(""), busy = ref(false);
const clean = ({ active, via, ...m }: any) => m;
const chosen = computed(() => options.value.find((o) => o.method === method.value));
async function load() {
  const all = await $fetch<any[]>("/api/models/options", { method: "POST", body: { model: clean(props.family.models[0]) } });
  options.value = all;
}
onMounted(load);
async function add() {
  busy.value = true; error.value = ""; message.value = "";
  try {
    if (secret.value && chosen.value.secret) { await $fetch("/api/vault", { method: "POST", body: { key: chosen.value.secret, value: secret.value } }); secret.value = ""; await load(); }
    message.value = (await $fetch<any>("/api/models/add", { method: "POST", body: { models: props.family.models.slice(0, 100).map(clean), method: method.value } })).message;
    emit("changed");
  } catch (e: any) { error.value = e.data?.message ?? e.message; }
  busy.value = false;
}
</script>
<template>
  <div class="veil" @click.self="emit('close')">
    <div class="box" role="dialog" :aria-label="`Ajouter ${family.family}`">
      <h2><img v-if="family.logo" :src="family.logo" alt="" />Ajouter {{ family.family }}</h2>
      <p class="sub">{{ family.publisher }} · {{ KINDS[family.kind] }} · {{ family.models.length }} version(s) · {{ family.models.every((m: any) => m.open) ? "Open source" : "Propriétaire" }}</p>
      <a v-if="family.models[0].hf" class="ok" :href="`https://huggingface.co/${family.models[0].hf}`" target="_blank" rel="noreferrer">Page Hugging Face ↗</a>
      <button v-for="o in options" :key="o.method" class="opt" :class="{ on: method === o.method }" :disabled="!o.ready" @click="method = o.method; error = ''; message = ''"><b>{{ o.label }}</b><span>{{ o.note }}</span></button>
      <template v-if="chosen?.secret">
        <p v-if="chosen.hasSecret" class="sub">La clé <code>{{ chosen.secret }}</code> est déjà dans le Vault.</p>
        <input v-else v-model="secret" type="password" autocomplete="off" :placeholder="chosen.secret" :aria-label="chosen.secret" />
      </template>
      <p v-if="message" class="ok">{{ message }}</p>
      <p v-if="error" class="sub">⚠ {{ error }}</p>
      <div class="foot"><button class="ghost" @click="emit('close')">Fermer</button><button class="main" :disabled="!method || busy" @click="add">{{ busy ? "Test du modèle…" : "Tester et ajouter" }}</button></div>
    </div>
  </div>
</template>
<style scoped>
.veil { position: fixed; inset: 0; background: rgba(5,4,10,.7); display: grid; place-items: center; z-index: 50; font-family: -apple-system, BlinkMacSystemFont, "Inter", sans-serif; color: #E8E6F5; }
.box { width: 440px; max-height: 86vh; overflow: auto; background: #151423; border-radius: 16px; padding: 20px; box-shadow: inset 0 0 0 1px rgba(123,110,246,.3); display: flex; flex-direction: column; gap: 8px; }
h2 { margin: 0; font: 700 20px Syne, sans-serif; display: flex; align-items: center; gap: 10px; } h2 img { width: 30px; height: 30px; background: #fff; border-radius: 7px; padding: 3px; box-sizing: border-box; }
.sub { margin: 0; color: #A9A6C6; font-size: 13.5px; } .ok { margin: 0; color: #D9D5FF; font-size: 14px; }
.opt { text-align: left; background: #1C1A2E; border: 1px solid transparent; border-radius: 12px; padding: 11px 13px; color: inherit; cursor: pointer; display: flex; flex-direction: column; gap: 3px; font-family: inherit; }
.opt span { font-size: 13px; color: #A9A6C6; } .opt.on { border-color: #7B6EF6; } .opt:disabled { opacity: .45; cursor: default; }
input { background: #252238; border: 0; border-radius: 10px; padding: 11px 13px; color: inherit; }
.foot { display: flex; justify-content: flex-end; gap: 8px; margin-top: 8px; }
.foot button { border: 0; border-radius: 10px; padding: 10px 16px; cursor: pointer; font-weight: 600; font-family: inherit; }
.main { background: #7B6EF6; color: #0B0A12; } .main:disabled { opacity: .5; } .ghost { background: #252238; color: #E8E6F5; }
</style>
