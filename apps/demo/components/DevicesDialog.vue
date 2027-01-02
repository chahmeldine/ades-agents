<script setup lang="ts">
// ADÈS Connect : montrer le QR code, approuver un appareil, retirer sa clé.
import { onBeforeUnmount, onMounted, ref } from "vue";
const emit = defineEmits<{ close: [] }>();
const state = ref<any>({ host: null, pending: [], devices: [] }), qr = ref(""), url = ref(""), note = ref(""), busy = ref(false);
let timer: ReturnType<typeof setInterval>;
const picture = () => `data:image/svg+xml;charset=utf-8,${encodeURIComponent(qr.value)}`;
async function load() {
  try { state.value = await $fetch<any>("/api/ui/connect"); } catch (e: any) { note.value = e.data?.message ?? e.message; }
}
async function act(action: string, id = "") {
  busy.value = true;
  note.value = action === "start" ? "Ouverture de l'accès…" : "";
  try {
    const r = await $fetch<any>("/api/ui/connect", { method: "POST", body: { action, id } });
    if (action === "start") { qr.value = r.qr; url.value = r.url; note.value = ""; }
    else state.value = r;
    if (action === "stop" || action === "approve") { qr.value = ""; url.value = ""; }
    await load();
  } catch (e: any) { note.value = e.data?.message ?? e.message; } finally { busy.value = false; }
}
onMounted(() => { load(); timer = setInterval(load, 2500); });
onBeforeUnmount(() => clearInterval(timer));
</script>
<template>
  <div class="veil" @click.self="emit('close')">
    <div class="box" role="dialog" aria-label="Appareils">
      <h2>Appareils</h2>
      <p class="sub">Ouvre ton ADES SYSTEM depuis un téléphone ou une tablette. Cet ordinateur reste allumé. La connexion passe par un tunnel Cloudflare, qui peut voir ce qui y circule.</p>
      <div v-for="p in state.pending" :key="p.id" class="row ask">
        <span>« {{ p.name }} » demande l'accès</span>
        <button type="button" @click="act('refuse', p.id)">Refuser</button>
        <button type="button" class="main" @click="act('approve', p.id)">Approuver</button>
      </div>
      <template v-if="qr">
        <img :src="picture()" alt="QR code à scanner avec le téléphone" width="220" height="220" />
        <p class="sub">Scanne avec l'appareil. Le code marche une fois, pendant 5 minutes.</p>
        <code>{{ url }}</code>
      </template>
      <div v-for="d in state.devices" :key="d.id" class="row">
        <span>{{ d.name }} <small>depuis le {{ d.at.slice(0, 10) }}</small></span>
        <button type="button" @click="act('revoke', d.id)">Retirer</button>
      </div>
      <p v-if="note" class="sub" role="status">{{ note }}</p>
      <p class="sub">Depuis un autre appareil : lire, discuter avec les agents, ajouter des fichiers. Le Vault, le terminal, l'envoi, la mise en ligne et la suppression restent ici.</p>
      <div class="foot">
        <button v-if="state.host" type="button" @click="act('stop')">Couper l'accès</button>
        <button type="button" @click="emit('close')">Fermer</button>
        <button type="button" class="main" :disabled="busy" @click="act('start')">Ajouter un appareil</button>
      </div>
    </div>
  </div>
</template>
<style scoped>
.veil { position: fixed; inset: 0; background: rgba(5,4,10,.7); display: grid; place-items: center; z-index: 50; font-family: -apple-system, BlinkMacSystemFont, "Inter", sans-serif; color: #E8E6F5; }
.box { width: min(520px, 92vw); max-height: 88vh; overflow: auto; background: #151423; border-radius: 16px; padding: 22px; box-shadow: inset 0 0 0 1px rgba(123,110,246,.3); display: flex; flex-direction: column; gap: 10px; }
h2 { margin: 0; font: 700 20px Syne, sans-serif; } .sub { margin: 0; color: #A9A6C6; font-size: 13.5px; line-height: 1.5; }
img { align-self: center; background: #fff; border-radius: 10px; padding: 8px; } code { font-size: 12px; color: #D9D5FF; word-break: break-all; user-select: all; }
.row { display: flex; align-items: center; gap: 8px; padding: 10px 12px; border-radius: 10px; background: #1C1A2E; } .row span { flex: 1; } small { color: #9B98B8; } .ask { box-shadow: inset 0 0 0 1px #7B6EF6; }
.foot { display: flex; justify-content: flex-end; gap: 10px; flex-wrap: wrap; }
button { border: 0; border-radius: 10px; padding: 9px 14px; background: #252238; color: inherit; cursor: pointer; font-family: inherit; font-weight: 600; }
button.main { background: #7B6EF6; color: #0B0A12; } button:disabled { opacity: .5; }
</style>
