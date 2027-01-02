<script setup lang="ts">
// « Importer » d'un Space : ce qui existe déjà dans un autre outil. Communication : Thunderbird ou un fichier
// de mails. Design : un projet Figma par son lien, ou un fichier Adobe XD.
import { computed, onMounted, ref } from "vue";
const props = defineProps<{ ws: any; mode: "mail" | "design" }>();
const emit = defineEmits<{ close: []; done: [number]; files: [File[]]; figma: [any] }>();
const here = () => ({ project: props.ws.project, space: props.ws.space });
const busy = ref(""), note = ref("");
const fail = (e: any) => { note.value = e?.data?.message || "L'import a échoué."; busy.value = ""; };

type Folder = { id: string; account: string; name: string; size: number };
const folders = ref<Folder[]>([]), picked = ref<string[]>([]), ready = ref(props.mode !== "mail");
const accounts = computed(() => [...new Set(folders.value.map((f) => f.account))].map((name) => ({ name, list: folders.value.filter((f) => f.account === name) })));
const weight = (n: number) => (n > 1e9 ? `${(n / 1e9).toFixed(1)} Go` : n > 1e6 ? `${Math.round(n / 1e6)} Mo` : `${Math.max(1, Math.round(n / 1e3))} Ko`);
onMounted(async () => {
  if (props.mode !== "mail") return;
  try { folders.value = (await $fetch<any>("/api/ui/mail/thunderbird", { method: "POST", body: here() })).folders; } catch (e) { fail(e); }
  ready.value = true;
});
async function thunderbird() {
  busy.value = "mail"; note.value = "";
  try { emit("done", (await $fetch<any>("/api/ui/mail/thunderbird", { method: "POST", body: { ...here(), ids: picked.value } })).added); } catch (e) { fail(e); }
}
const mailFiles = () => props.ws.pickFiles(async (files: File[]) => {
  busy.value = "mail"; note.value = "";
  let added = 0;
  try {
    for (const f of files) added += (await $fetch<any>("/api/ui/mail/file", { method: "POST", query: here(), body: f, headers: { "content-type": "application/octet-stream" } })).added;
    emit("done", added);
  } catch (e) { fail(e); }
});

const link = ref(""), token = ref(""), needs = ref(false);
async function figma() {
  busy.value = "figma"; note.value = "";
  try {
    if (needs.value) await $fetch("/api/vault", { method: "POST", body: { key: "FIGMA_TOKEN", value: token.value.trim() } });
    token.value = "";
    const r = await $fetch<any>("/api/ui/figma", { method: "POST", body: { ...here(), link: link.value } });
    if (r.needs) { needs.value = true; busy.value = ""; return; }
    emit("figma", r);
  } catch (e) { fail(e); needs.value ||= note.value.includes("FIGMA_TOKEN"); } // token refusé : on peut en coller un autre
}
const designFiles = () => props.ws.pickFiles((files: File[]) => emit("files", files));
</script>
<template>
  <div class="veil" @click.self="emit('close')" @keydown.esc="emit('close')">
    <div class="box" role="dialog" aria-label="Importer">
      <template v-if="mode === 'mail'">
        <h2>Importer des mails</h2>
        <section>
          <h3>Thunderbird</h3>
          <p v-if="!ready" class="sub">Recherche de tes dossiers…</p>
          <p v-else-if="!folders.length" class="sub">Thunderbird n'est pas accessible d'ici.</p>
          <template v-else>
            <p class="sub">Choisis les dossiers. Les 200 derniers mails de chacun sont copiés ici, rien ne change dans Thunderbird.</p>
            <div class="list">
              <div v-for="a in accounts" :key="a.name"><strong>{{ a.name }}</strong>
                <label v-for="f in a.list" :key="f.id"><input v-model="picked" type="checkbox" :value="f.id" />{{ f.name }}<small>{{ weight(f.size) }}</small></label>
              </div>
            </div>
            <button type="button" class="main" :disabled="!picked.length || !!busy" @click="thunderbird">{{ busy ? "Import en cours…" : "Importer" }}</button>
          </template>
        </section>
        <section class="line"><div><h3>Un fichier de mails</h3><p class="sub">.eml ou .mbox</p></div><button type="button" :disabled="!!busy" @click="mailFiles">Choisir</button></section>
      </template>
      <template v-else>
        <h2>Importer un design</h2>
        <section>
          <h3>Figma</h3>
          <form @submit.prevent="figma">
            <input v-model="link" type="url" required aria-label="Lien du fichier Figma" placeholder="Colle le lien du fichier ou d'une planche" />
            <template v-if="needs">
              <p class="sub">Figma demande un token, une seule fois. <a href="https://www.figma.com/settings" target="_blank" rel="noopener">Ouvre tes réglages Figma</a>, onglet Sécurité, crée un token qui peut lire le contenu des fichiers, puis colle-le. Il est rangé dans le Vault.</p>
              <input v-model="token" type="password" required autocomplete="off" aria-label="Token Figma" placeholder="Token Figma" />
            </template>
            <button type="submit" class="main" :disabled="!!busy">{{ busy ? "Import en cours…" : "Importer" }}</button>
          </form>
        </section>
        <section class="line"><div><h3>Un fichier</h3><p class="sub">Adobe XD (.xd), export Figma (.figacrom) ou image</p></div><button type="button" :disabled="!!busy" @click="designFiles">Choisir</button></section>
      </template>
      <p v-if="note" class="sub" role="status">{{ note }}</p>
      <button type="button" class="end" @click="emit('close')">Fermer</button>
    </div>
  </div>
</template>
<style scoped>
.veil { position: fixed; inset: 0; background: rgba(5,4,10,.7); display: grid; place-items: center; z-index: 50; color: #E8E6F5; font-family: -apple-system, BlinkMacSystemFont, "Inter", sans-serif; }
.box { width: min(480px, 92vw); max-height: 86vh; overflow: auto; box-sizing: border-box; background: #151423; border-radius: 16px; padding: 22px; display: flex; flex-direction: column; gap: 14px; }
h2 { margin: 0; font: 700 20px Syne, sans-serif; } h3 { margin: 0; font-size: 15px; } .sub { margin: 0; color: #A9A6C6; font-size: 13.5px; line-height: 1.5; } a { color: #A79EFA; }
section, form { display: flex; flex-direction: column; gap: 10px; } section { background: #1C1A2E; border-radius: 12px; padding: 14px; } .line { flex-direction: row; align-items: center; } .line div { flex: 1; }
.list { max-height: 260px; overflow: auto; display: flex; flex-direction: column; gap: 10px; font-size: 14px; } .list strong { font-size: 13px; color: #A79EFA; }
label { display: flex; align-items: center; gap: 9px; padding: 5px 0; cursor: pointer; } small { margin-left: auto; color: #8C89A8; } input[type="checkbox"] { accent-color: #7B6EF6; }
input[type="url"], input[type="password"] { border: 0; border-radius: 9px; background: #252238; color: inherit; font: inherit; font-size: 14px; padding: 11px 12px; }
button { border: 0; border-radius: 10px; padding: 10px 16px; background: #252238; color: inherit; cursor: pointer; font: inherit; font-size: 14px; font-weight: 600; } button.main { background: #7B6EF6; color: #0B0A12; align-self: flex-start; } button:disabled { opacity: .5; } .end { align-self: flex-end; background: transparent; }
</style>
