<script setup lang="ts">
// Vrai terminal (PowerShell sur Windows) dans le dossier du Space, ou du projet ouvert.
import { say } from "../../proto/lang";
import { nextTick, onBeforeUnmount, onMounted, ref } from "vue";

const props = defineProps<{ ws: any; dir?: string }>();
const out = ref(""), cwd = ref(""), running = ref(false), command = ref(""), box = ref<HTMLElement>();
const history: string[] = [];
let back = 0, timer: any;
async function call(body?: object) {
  clearTimeout(timer);
  try {
    const r = await $fetch<any>("/api/ui/term", { method: body ? "POST" : "GET", query: props.ws.query({ dir: props.dir ?? "" }), headers: body ? { "x-acrom": "terminal" } : {}, body });
    const changed = r.output !== out.value, ended = running.value && !r.running;
    out.value = r.output; cwd.value = r.cwd; running.value = r.running;
    if (changed) nextTick(() => box.value && (box.value.scrollTop = box.value.scrollHeight));
    if (ended || (changed && body)) props.ws.refresh();
    if (r.running) timer = setTimeout(call, 700);
  } catch (e: any) { props.ws.toast(e.data?.message ?? e.message); }
}
function run() {
  const c = command.value.trim();
  if (!c || running.value) return;
  history.push(c); back = 0; command.value = "";
  call({ command: c });
}
function recall(step: number) { back = Math.max(0, Math.min(history.length, back + step)); command.value = back ? history[history.length - back]! : ""; }
onMounted(() => call());
onBeforeUnmount(() => clearTimeout(timer));
</script>
<template>
  <div class="term">
    <pre ref="box">{{ out || say("Tape une commande : ls, git init, npm install, npm run dev…") }}</pre>
    <form @submit.prevent="run"><span>{{ cwd ? `${cwd} ›` : "›" }}</span><input v-model="command" aria-label="Commande" spellcheck="false" autocomplete="off" :placeholder="running ? 'Commande en cours…' : ''" @keydown.up.prevent="recall(1)" @keydown.down.prevent="recall(-1)" /><button v-if="running" type="button" @click="call({ stop: true })">■ Arrêter</button></form>
  </div>
</template>
<style scoped>
.term { flex: 1; min-height: 0; min-width: 0; display: flex; flex-direction: column; background: #100F1A; font-family: "DM Mono", monospace; font-size: 12.5px; }
form button { border: 0; border-radius: 7px; background: #7B6EF6; color: #0B0A12; padding: 3px 9px; margin-right: 14px; cursor: pointer; }
pre { flex: 1; min-height: 0; margin: 0; padding: 8px 12px; overflow: auto; color: #C7C4DE; white-space: pre-wrap; overflow-wrap: anywhere; font: inherit; line-height: 1.55; }
form { display: flex; gap: 8px; align-items: center; padding: 6px 12px; border-top: 1px solid rgba(123,110,246,.16); color: #A79EFA; } input { flex: 1; border: 0; outline: 0; background: transparent; color: #E8E6F5; font: inherit; }
</style>
