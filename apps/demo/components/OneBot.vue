<script setup lang="ts">
// OneBot : ONE qui agit dans ADÈS quand la personne l'a activé. Toujours visible quand il est actif, avec un arrêt à un geste.
// Seule la personne l'active ; il lit la structure de cette fenêtre, jamais l'écran de l'ordinateur.
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { currentModel } from "~/proto/models";
import { canHear, hear, hush, say, voiceStatus, type Hearing } from "~/proto/mic";
const props = defineProps<{ ws: any; logic: any }>();
const ws = props.ws;
const MODES = [["act", "Agir"], ["simulate", "Simuler"], ["guide", "Guider"]] as const;
const open = ref(false), tab = ref<"talk" | "points">("talk"), mode = ref<string | null>(null), choice = ref("act");
const pending = ref<any[]>([]), messages = ref<any[]>([]), points = ref<any[]>([]), voice = ref<any>({ configured: false, local: false });
const text = ref(""), busy = ref(false), listening = ref(false), micOk = ref(false), confirming = ref(""), note = ref("");
let hearing: Hearing | null = null, lastEsc = 0;

const spaces = () => ws.names.spaces.map(({ key, name, type, specs }: any) => ({ key, name, type, specs: specs ?? "" }));
const fail = (e: any) => { note.value = e?.data?.message ?? e?.message ?? "Une erreur est survenue"; };
const when = (ts: string) => new Date(ts).toLocaleString("fr-FR", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
const voiceLine = computed(() => !voice.value.configured ? "Voix : celle du navigateur" : voice.value.local ? `Voix : ${voice.value.model}, sur cet ordinateur` : `Voix : ${voice.value.model} (le son part vers ${voice.value.host})`);

async function load() {
  if (!ws.project) return;
  const r = await $fetch<any>("/api/ui/onebot", { query: { project: ws.project } }).catch(() => null);
  if (r) { mode.value = r.mode; pending.value = r.pending; messages.value = r.messages; }
}
async function loadPoints() {
  if (ws.project) points.value = await $fetch<any[]>("/api/ui/snapshots", { query: { project: ws.project } }).catch(() => []);
}
watch(() => ws.project, () => { void load(); void loadPoints(); }, { immediate: true });
onMounted(async () => { voice.value = await voiceStatus(); micOk.value = await canHear(); window.addEventListener("keydown", onKey); });
onBeforeUnmount(() => window.removeEventListener("keydown", onKey));

// Échap deux fois : arrêt d'urgence, comme le bouton.
function onKey(e: KeyboardEvent) {
  if (e.key !== "Escape" || !mode.value) return;
  if (Date.now() - lastEsc < 1000) void stop();
  lastEsc = Date.now();
}

async function activate() {
  note.value = "";
  try { await $fetch("/api/ui/onebot/mode", { method: "POST", body: { project: ws.project, mode: choice.value } }); mode.value = choice.value; open.value = true; await Promise.all([load(), loadPoints()]); }
  catch (e) { fail(e); }
}
async function change(m: string) {
  choice.value = m;
  if (mode.value) await activate();
}
async function stop() {
  hearing?.stop(); hush(); listening.value = false;
  await $fetch("/api/ui/onebot/mode", { method: "POST", body: { project: ws.project } }).catch(fail);
  mode.value = null; busy.value = false; ws.toast("ONE n'agit plus.");
}

function show(a: any) {
  if (a.do === "open") {
    props.logic.setState({ page: "space", space: a.space, spTab: "files", toast: "", spMenu: false });
    if (a.path) setTimeout(() => ws.openFile(a.path), 700);
  } else if (a.do === "refresh") { ws.refresh(); ws.version++; }
}
async function send(t = text.value, spoken = false) {
  t = t.trim();
  if (!t || busy.value) return;
  text.value = ""; busy.value = true; note.value = "";
  messages.value.push({ role: "Toi", text: t });
  try {
    const r = await $fetch<any>("/api/ui/onebot/say", { method: "POST", body: { project: ws.project, projectName: ws.names.project, spaces: spaces(), text: t, ...currentModel() } });
    mode.value = r.mode; pending.value = r.pending;
    messages.value.push({ role: "ONE", text: r.reply });
    r.actions.forEach(show);
    if (spoken) say(r.reply);
  } catch (e) { fail(e); }
  finally { busy.value = false; }
}
async function talk() {
  if (listening.value) return void hearing?.stop();
  listening.value = true; note.value = "";
  try {
    hearing = await hear((t) => (text.value = t));
    const heard = await hearing.text;
    listening.value = false;
    if (heard) await send(heard, true);
  } catch (e) { fail(e); }
  finally { listening.value = false; hearing = null; }
}
async function decide(id: string, ok: boolean) {
  try {
    const r = await $fetch<any>("/api/ui/onebot/validate", { method: "POST", body: { id, ok } });
    if (r.ui) show(r.ui);
    ws.toast(ok ? "Fait." : "Refusé.");
  } catch (e) { fail(e); }
  await Promise.all([load(), loadPoints()]);
}
async function save() {
  try { await $fetch("/api/ui/snapshots", { method: "POST", body: { project: ws.project, cause: "Sauvegarde demandée" } }); ws.toast("Point de restauration pris."); } catch (e) { fail(e); }
  await loadPoints();
}
async function restore(p: any) {
  if (confirming.value !== p.id) { confirming.value = p.id; return; }
  confirming.value = "";
  try {
    await $fetch("/api/ui/restore", { method: "POST", body: { project: ws.project, projectName: ws.names.project, id: p.id, ...(p.space ? { space: p.space } : {}) } });
    ws.toast(p.space ? "Space restauré." : "Projet restauré."); ws.refresh(); ws.version++;
  } catch (e) { fail(e); }
  await loadPoints();
}

const reveal = () => { open.value = true; };
onMounted(() => window.addEventListener("ades:one-agit", reveal));
onBeforeUnmount(() => window.removeEventListener("ades:one-agit", reveal));
</script>
<template>
  <div class="ob" role="region" aria-label="ONE agit">
    <section v-if="open" class="panel">
      <header>
        <b>ONE agit</b>
        <span v-if="mode" class="on">actif</span>
        <button type="button" class="x" aria-label="Fermer" @click="open = false">×</button>
      </header>
      <div class="tabs"><button type="button" :aria-pressed="tab === 'talk'" @click="tab = 'talk'">Parler</button><button type="button" :aria-pressed="tab === 'points'" @click="tab = 'points'; loadPoints()">Points de restauration</button></div>
      <template v-if="tab === 'talk'">
        <div v-if="!mode" class="off">
          <p>ONE agira dans ADÈS avec tes droits, par les commandes d'ADÈS. Un point de restauration est pris maintenant. Tu peux l'arrêter à tout moment.</p>
          <div class="modes"><button v-for="m in MODES" :key="m[0]" type="button" :aria-pressed="choice === m[0]" @click="choice = m[0]">{{ m[1] }}</button></div>
          <p class="hint">{{ choice === "act" ? "Il fait ce que tu demandes." : choice === "simulate" ? "Il dit ce qu'il ferait, sans rien faire." : "Il explique et te montre, sans jamais agir." }}</p>
          <button type="button" class="go" @click="activate">Laisser ONE agir</button>
        </div>
        <template v-else>
          <div class="modes"><button v-for="m in MODES" :key="m[0]" type="button" :aria-pressed="mode === m[0]" @click="change(m[0])">{{ m[1] }}</button></div>
          <div class="log" aria-live="polite">
            <p v-if="!messages.length" class="hint">Dis-lui ce que tu veux : « ouvre le Space Docs », « écris une note de réunion », « où en est le site ? ».</p>
            <p v-for="m in messages" :key="m.id ?? m.text" :class="m.role === 'ONE' ? 'one' : 'me'"><i>{{ m.role }}</i> {{ m.text }}</p>
            <p v-if="busy" class="hint">ONE réfléchit…</p>
          </div>
          <div v-for="p in pending" :key="p.id" class="ask">
            <span><b>À valider</b> · {{ p.cmd }}{{ p.target ? ` · ${p.target}` : "" }}<em v-if="p.text"> — {{ p.text }}</em><i> ({{ p.why }})</i></span>
            <span class="acts"><button type="button" class="go" @click="decide(p.id, true)">Valider</button><button type="button" @click="decide(p.id, false)">Refuser</button></span>
          </div>
          <form class="say" @submit.prevent="send()">
            <input v-model="text" placeholder="Parle ou écris à ONE" aria-label="Message à ONE" :disabled="busy">
            <button v-if="micOk" type="button" class="mic" :aria-pressed="listening" aria-label="Parler" @click="talk">{{ listening ? "■" : "🎙" }}</button>
            <button type="submit" class="go" :disabled="busy || !text.trim()">Envoyer</button>
          </form>
          <p class="hint">{{ voiceLine }}</p>
        </template>
      </template>
      <div v-else class="points">
        <button type="button" class="go" @click="save">Sauvegarder maintenant</button>
        <p v-if="!points.length" class="hint">Aucun point pour l'instant. Un point est pris quand ONE prend la main et chaque semaine.</p>
        <div v-for="p in points" :key="p.id" class="line">
          <span><b>{{ p.cause }}</b><i> · {{ p.kind }}{{ p.space ? ` · Space ${p.space}` : "" }} · {{ when(p.ts) }}</i></span>
          <button type="button" @click="restore(p)">{{ confirming === p.id ? "Confirmer" : p.space ? "Restaurer le Space" : "Restaurer le Projet" }}</button>
        </div>
        <p class="hint">Une restauration prend d'abord un point « avant restauration » : elle se défait. Elle ne défait pas un mail déjà envoyé ni une mise en ligne.</p>
      </div>
      <p v-if="note" class="note" role="alert">{{ note }}</p>
    </section>
    <div class="bar">
      <button v-if="mode" type="button" class="stop" @click="stop">Arrêt</button>
      <button v-if="mode || open" type="button" class="pill" :class="{ live: mode }" :aria-expanded="open" @click="open = !open">ONE agit{{ mode ? ` · ${MODES.find((m) => m[0] === mode)?.[1]}` : "" }}</button>
    </div>
  </div>
</template>
<style scoped>
.ob { position: fixed; right: 20px; bottom: 88px; z-index: 60; display: flex; flex-direction: column; align-items: flex-end; gap: 8px; font: 13px -apple-system, BlinkMacSystemFont, "Inter", system-ui, sans-serif; color: #E8E6F5; }
.bar { display: flex; gap: 6px; }
button { border: 0; border-radius: 8px; background: #1C1A2E; color: #E8E6F5; padding: 6px 10px; font: inherit; cursor: pointer; }
button:hover { background: #252238; } button:disabled { opacity: 0.5; cursor: default; }
button[aria-pressed="true"] { background: rgba(123,110,246,0.3); color: #D9D5FF; }
.pill { border-radius: 999px; padding: 8px 14px; background: #252238; } .pill.live { background: #7B6EF6; color: #0B0A12; font-weight: 600; }
.stop { border-radius: 999px; background: #0B0A12; color: #D9D5FF; border: 1px solid #7B6EF6; font-weight: 600; }
.go { background: #7B6EF6; color: #0B0A12; font-weight: 600; } .go:hover { background: #A79EFA; }
.panel { width: min(380px, 92vw); max-height: 72vh; overflow: auto; display: flex; flex-direction: column; gap: 8px; padding: 12px; border-radius: 14px; background: #151423; box-shadow: 0 8px 30px rgba(0,0,0,0.5); }
header { display: flex; align-items: center; gap: 8px; } header b { font-family: Syne, system-ui, sans-serif; font-size: 15px; } .on { padding: 0 8px; border-radius: 999px; background: rgba(123,110,246,0.25); color: #D9D5FF; font-size: 11.5px; } .x { margin-left: auto; padding: 2px 8px; }
.tabs, .modes, .acts { display: flex; gap: 4px; }
.log { display: flex; flex-direction: column; gap: 6px; min-height: 90px; max-height: 280px; overflow: auto; }
.log p, .off p { margin: 0; } .log i { font-style: normal; color: #9A97B5; margin-right: 4px; } .one { color: #D9D5FF; }
.hint { color: #9A97B5; font-size: 12px; margin: 0; } .note { margin: 0; color: #D9D5FF; background: rgba(123,110,246,0.18); padding: 6px 8px; border-radius: 8px; }
.ask { display: flex; flex-direction: column; gap: 6px; padding: 8px; border-radius: 10px; background: #252238; } .ask i, .ask em { color: #A9A6C6; font-style: normal; }
.say { display: flex; gap: 6px; } input { min-width: 0; flex: 1; border: 0; border-radius: 8px; background: #0B0A12; color: #E8E6F5; padding: 7px 9px; font: inherit; }
.line { display: flex; align-items: center; justify-content: space-between; gap: 8px; min-height: 30px; } .line i { color: #9A97B5; font-style: normal; }
.points, .off { display: flex; flex-direction: column; gap: 8px; }
</style>
