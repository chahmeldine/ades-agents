<script setup lang="ts">
// En haut d'un Space Knowledge : publier la documentation, la voir, la mettre à jour, partager son adresse.
import { computed, onBeforeUnmount, ref } from "vue";
import { behind, onlyHere, type Online } from "~/proto/docs";
const props = defineProps<{ ws: any }>();
const ws = props.ws;
const site = ref<Online>({}), own = ref(""), open = ref(false), busy = ref(false), note = ref(""), root = ref<HTMLElement>();
// Vercel d'abord : son adresse marche partout.
const url = computed(() => (site.value.url ? site.value.url : own.value));
const late = computed(() => behind(site.value, ws.entries));
async function load() {
  const s = await $fetch<any>("/api/ui/knowledge/published", { query: { project: ws.project } }).catch(() => ({}));
  // Derrière la porte d'entrée, l'adresse publique porte l'identifiant de l'espace ; sans elle, c'est l'adresse directe.
  const lieu = s.token ? await $fetch<any>("/_porte/lieu").catch(() => null) : null;
  own.value = s.token ? `${location.origin}${lieu?.id ? `/d/${lieu.id}.${s.token}/` : `/docs/${s.token}/`}` : "";
  site.value = s;
}
async function publish(targets: string[]) {
  if (busy.value) return;
  busy.value = true; note.value = "";
  try {
    await ws.settle?.(); // la dernière frappe part avec
    for (const target of targets) {
      const r = await $fetch<any>("/api/ui/knowledge/publish", { method: "POST", body: { project: ws.project, target } });
      if (!r.ok) note.value = r.detail;
    }
    await ws.refresh();
    await load();
    if (!note.value) ws.toast("Documentation en ligne.");
  } catch (e: any) { note.value = e.data?.message ?? e.message; } finally { busy.value = false; open.value = !!note.value || (open.value && targets.length === 1); }
}
const update = () => publish([...(site.value.token ? ["acrom"] : []), ...(site.value.url ? ["vercel"] : [])]);
async function copy() {
  try { await navigator.clipboard.writeText(url.value); ws.toast("Lien copié."); } catch { ws.toast("Sélectionne le lien pour le copier."); }
}
const away = (e: PointerEvent) => { if (!root.value?.contains(e.target as Node)) open.value = false; };
document.addEventListener("pointerdown", away);
onBeforeUnmount(() => document.removeEventListener("pointerdown", away));
void load();
</script>
<template>
  <div ref="root" class="pub">
    <template v-if="url">
      <button v-if="late || busy" type="button" class="main" :disabled="busy" @click="update">{{ busy ? "Mise en ligne…" : "Mettre à jour" }}</button>
      <a :href="url" target="_blank" rel="noopener">Voir</a>
      <button type="button" :aria-expanded="open" @click="open = !open">Partager</button>
    </template>
    <button v-else type="button" class="main" :disabled="busy" :aria-expanded="open" @click="open = !open">{{ busy ? "Mise en ligne…" : "Publier" }}</button>
    <div v-if="open" class="pop">
      <template v-if="url">
        <div class="link"><input :value="url" readonly aria-label="Adresse de la documentation" @focus="($event.target as HTMLInputElement).select()" /><button type="button" class="main" @click="copy">Copier</button></div>
        <p>{{ onlyHere(url) ? "Cette adresse marche seulement sur cet ordinateur. Pour l'envoyer à quelqu'un, publie sur Vercel." : "Toute personne qui a ce lien peut lire la documentation." }}</p>
        <button v-if="onlyHere(url)" type="button" class="choice" :disabled="busy" @click="publish(['vercel'])">Publier sur Vercel</button>
      </template>
      <template v-else>
        <p>Toutes les notes du projet deviennent un site, avec une adresse. Les notes protégées n'y sont pas.</p>
        <button type="button" class="choice" :disabled="busy" @click="publish(['acrom'])">Adresse d'ADES SYSTEM</button>
        <button type="button" class="choice" :disabled="busy" @click="publish(['vercel'])">Vercel</button>
      </template>
      <p v-if="note" role="status" class="bad">{{ note }}</p>
    </div>
  </div>
</template>
<style scoped>
.pub { position: relative; display: flex; align-items: center; gap: 4px; margin-bottom: 6px; font-size: 13.5px; }
button, a { border: 0; border-radius: 10px; background: transparent; color: #E8E6F5; padding: 7px 12px; font: inherit; font-weight: 600; text-decoration: none; cursor: pointer; white-space: nowrap; }
button:hover, a:hover, button[aria-expanded="true"] { background: #1C1A2E; } button:disabled { opacity: .6; cursor: default; }
button.main { background: #7B6EF6; color: #0B0A12; font-weight: 700; padding: 7px 14px; }
.pop { position: absolute; right: 0; top: calc(100% + 8px); z-index: 40; width: 320px; display: flex; flex-direction: column; gap: 4px; padding: 10px; border-radius: 14px; background: #252238; box-shadow: 0 8px 28px rgba(0,0,0,.5); }
.link { display: flex; gap: 6px; } input { flex: 1; min-width: 0; border: 0; border-radius: 8px; background: #0B0A12; color: #E8E6F5; padding: 7px 9px; font: inherit; font-size: 12.5px; }
.choice { text-align: left; } .choice:hover { background: rgba(232,230,245,.07); }
p { margin: 2px 4px 6px; color: #A9A6C6; font-size: 12.5px; line-height: 1.5; } .bad { color: #D9D5FF; }
</style>
