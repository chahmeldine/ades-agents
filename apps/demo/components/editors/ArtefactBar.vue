<script setup lang="ts">
// L'artefact du fichier ouvert : brouillon ou stable, versions, facts, liens. Vit dans le pied de l'éditeur.
import { LOCALE } from "~/proto/lang";
import { computed, onBeforeUnmount, ref, watch } from "vue";
const props = defineProps<{ ws: any; before?: () => Promise<void>; menu?: boolean }>();
const ws = props.ws;
const art = ref<any>(null), review = ref<{ toConfirm: any[]; obsolete: any[] }>({ toConfirm: [], obsolete: [] }), tab = ref(""), target = ref(""), mode = ref("vivant");
const entry = computed(() => ws.entries.find((e: any) => e.path === ws.open));
// Protection du fichier ouvert et de ses facts : lecture, écriture, ou les deux.
const prot = ref<any[]>([]);
async function loadProt() { const r = await $fetch<any>("/api/ui/protection", { query: { project: ws.project } }).catch(() => null); prot.value = r?.items ?? []; }
const protOf = (fact = "") => prot.value.find((i: any) => i.space === ws.space && i.path === ws.open && i.fact === fact) ?? { read: false, write: false };
async function setProt(fact: string, key: "read" | "write", on: boolean) {
  const cur = protOf(fact), body = { project: ws.project, space: ws.space, path: ws.open, fact, read: cur.read, write: cur.write, [key]: on };
  try { await $fetch("/api/ui/protection", { method: "POST", body }); ws.toast(body.read || body.write ? "Protection réglée." : "Plus de protection."); } catch { ws.toast("La protection n'a pas pu être réglée."); }
  await loadProt();
}
async function load() {
  const path = ws.open;
  if (!path) return void (art.value = null);
  const r = await $fetch<any>("/api/ui/artefact", { query: ws.query({ path }) }).catch(() => null);
  if (path === ws.open) art.value = r;
  await loadReview();
}
// Ce qui attend dans ce Space : des valeurs à confirmer, des éléments périmés.
async function loadReview() {
  const spaces = ws.names.spaces.map(({ key, name, type }: any) => ({ key, name, type }));
  const r = await $fetch<any>("/api/ui/review", { method: "POST", query: ws.query(), body: { spaces } }).catch(() => null);
  if (r) review.value = r;
}
// Dans une note, tout tient dans le menu « ··· ».
const opened = ref(false), root = ref<HTMLElement>();
const away = (e: PointerEvent) => { if (props.menu && !root.value?.contains(e.target as Node)) { opened.value = false; tab.value = ""; } };
if (typeof document !== "undefined") document.addEventListener("pointerdown", away);
onBeforeUnmount(() => document.removeEventListener("pointerdown", away));
const waiting = computed(() => review.value.toConfirm.length + review.value.obsolete.length);
const unconfirmed = (a: any) => (a?.facts ?? []).filter((f: any) => (f.status !== "stable" && f.author !== "SIX") || f.proposal).length;
async function factAct(path: string, name: string, action: string, why = "") {
  await props.before?.();
  if (await ws.post("fact", { path, name, action, why })) ws.toast(action === "confirm" ? "Confirmé : c'est bien un fact." : action === "reject" ? "Refusé." : "Retiré : ce fact est obsolète.");
  await load();
}
let timer: any;
watch(() => ws.open, () => { art.value = null; tab.value = ""; opened.value = false; load(); }, { immediate: true });
watch(() => entry.value?.at, () => { clearTimeout(timer); timer = setTimeout(load, 500); });
async function act(body: any) {
  await props.before?.();
  const ok = await ws.post("artefact", { path: ws.open, ...body });
  await load();
  return ok;
}
async function stable() { if (await act({ action: "stable" })) ws.toast("Validé : c'est la version de référence."); }
async function restore(version: number) { if (await act({ action: "restore", version })) { tab.value = ""; ws.version++; ws.toast(`Version ${version} restaurée.`); } }
async function addLink() { if (target.value && (await act({ action: "link", target: target.value, mode: mode.value }))) target.value = ""; }
const when = (ts: string) => new Date(ts).toLocaleString(LOCALE, { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
const spaceName = (key: string) => ws.names.spaces.find((s: any) => s.key === key)?.name ?? key;
const show = (t: string) => { tab.value = tab.value === t ? "" : t; if (tab.value) { void load(); if (t === "p") void loadProt(); } };
</script>
<template>
  <div v-if="art || menu" ref="root" :class="['art', { menu }]">
    <span v-if="art && !menu" class="badge" :class="{ on: art.stable }">{{ art.stable ? "Stable" : "En cours" }}</span>
    <button v-if="art && !art.stable && !menu" type="button" class="ok" @click="stable">Valider</button>
    <slot />
    <button v-if="menu" type="button" class="dots" :aria-expanded="opened" :aria-label="waiting ? `Plus, ${waiting} à revoir` : 'Plus'" title="Plus" @click="opened = !opened; tab = ''">···<span v-if="art && waiting" class="dot"></span></button>
    <div v-if="!menu || opened" class="items">
    <template v-if="art">
    <button v-if="menu && !tab && !art.stable" type="button" @click="stable">Valider cette note</button>
    <button v-if="!menu || !tab || tab === 'v'" type="button" :aria-expanded="tab === 'v'" @click="show('v')">Versions</button>
    <button v-if="!menu || !tab || tab === 'f'" type="button" :aria-expanded="tab === 'f'" @click="show('f')">Facts{{ art.facts.length ? ` (${art.facts.length})` : "" }}{{ unconfirmed(art) ? ` · ${unconfirmed(art)} à confirmer` : "" }}</button>
    <button v-if="!menu || !tab || tab === 'p'" type="button" :aria-expanded="tab === 'p'" @click="show('p')">Protection</button>
    <button v-if="!menu || !tab || tab === 'l'" type="button" :aria-expanded="tab === 'l'" @click="show('l')">Liens{{ art.links.length + art.usedBy.length ? ` (${art.links.length + art.usedBy.length})` : "" }}</button>
    <button v-if="waiting && (!menu || !tab || tab === 'r')" type="button" class="due" :aria-expanded="tab === 'r'" @click="show('r')">À revoir ({{ waiting }})</button>
    <div v-if="tab" class="pop">
      <template v-if="tab === 'v'">
        <div v-for="v in art.versions" :key="v.version" class="line">
          <span><b>Version {{ v.version }}</b> · {{ v.author }} · {{ when(v.ts) }}{{ v.version === art.stable_version ? " · stable" : "" }}</span>
          <button v-if="v.version !== art.version" type="button" @click="restore(v.version)">Restaurer</button>
          <i v-else>actuelle</i>
        </div>
      </template>
      <template v-else-if="tab === 'p'">
        <p>Protéger ce fichier ou une de ses valeurs. Lecture : les autres Spaces ne le voient pas. Écriture : rien ne devient stable sans toi.</p>
        <div class="line"><span><b>{{ ws.open }}</b></span><span class="acts"><label><input type="checkbox" :checked="protOf().read" @change="setProt('', 'read', ($event.target as HTMLInputElement).checked)" /> lecture</label><label><input type="checkbox" :checked="protOf().write" @change="setProt('', 'write', ($event.target as HTMLInputElement).checked)" /> écriture</label></span></div>
        <div v-for="f in art.facts" :key="'p' + f.name" class="line"><span><b>{{ f.name }}</b></span><span class="acts"><label><input type="checkbox" :checked="protOf(f.name).read" @change="setProt(f.name, 'read', ($event.target as HTMLInputElement).checked)" /> lecture</label><label><input type="checkbox" :checked="protOf(f.name).write" @change="setProt(f.name, 'write', ($event.target as HTMLInputElement).checked)" /> écriture</label></span></div>
        <p>Tout le Space se règle dans l'onglet Specs.</p>
      </template>
      <template v-else-if="tab === 'r'">
        <template v-if="review.toConfirm.length">
          <p><b>À confirmer</b> : est-ce bien un fact ?</p>
          <div v-for="r in review.toConfirm" :key="r.path + r.name" class="line">
            <span><b>{{ r.name }}</b> {{ r.value }} <i>· {{ r.label || r.path }} · proposé par {{ r.by }}{{ r.was ? `, remplacerait « ${r.was} »` : "" }}</i></span>
            <span class="acts"><button type="button" @click="factAct(r.path, r.name, 'confirm')">Confirmer</button><button type="button" @click="factAct(r.path, r.name, 'reject')">Refuser</button></span>
          </div>
        </template>
        <template v-if="review.obsolete.length">
          <p><b>Obsolète</b> : à mettre à jour ou à retirer.</p>
          <div v-for="r in review.obsolete" :key="r.kind + r.path + r.name + r.why" class="line">
            <span><b>{{ r.path }}</b>{{ r.name ? ` · ${r.name}` : "" }} <i>· {{ r.why }}</i></span>
            <span v-if="r.kind === 'fact' && r.name" class="acts"><button type="button" @click="factAct(r.path, r.name, 'retire', r.why)">Retirer</button></span>
          </div>
        </template>
        <p v-if="!waiting">Rien à revoir.</p>
      </template>
      <template v-else-if="tab === 'f'">
        <section v-for="r in art.records ?? []" :key="r.id">
          <p><b>{{ r.title }}</b> <i>· {{ r.id }}</i></p>
          <div v-for="f in r.facts" :key="r.id + f.name" class="line">
            <span><b>{{ f.name }}</b> {{ f.value }} <i v-if="f.source && f.source !== `${ws.space}/${ws.open}`">· {{ f.source.slice(f.source.indexOf("/") + 1) }}</i> <em v-if="f.status !== 'stable' && f.author !== 'SIX'" class="tag">à confirmer</em>
              <template v-if="f.proposal"><br /><em class="tag">proposé</em> {{ f.proposal }}</template></span>
            <span v-if="(f.status !== 'stable' && f.author !== 'SIX') || f.proposal" class="acts"><button type="button" @click="factAct(r.id, f.name, 'confirm')">Confirmer</button><button type="button" @click="factAct(r.id, f.name, 'reject')">Refuser</button></span>
          </div>
        </section>
        <p v-if="art.records?.length && art.facts.length"><b>Dans le document</b></p>
        <p v-if="!art.facts.length">Aucune valeur repérée. Écris par exemple « Prix : 129 € » dans le document : elle apparaîtra ici toute seule.</p>
        <div v-for="f in art.facts" :key="f.name" class="line">
          <span><b>{{ f.name }}</b> {{ f.value }} <i>· {{ f.human ? "fixé par toi" : f.author === "SIX" ? "lu dans le document" : f.author }}</i> <em v-if="f.status !== 'stable' && f.author !== 'SIX'" class="tag">à confirmer</em>
            <template v-if="f.proposal"><br /><em class="tag">proposé</em> {{ f.proposal }} <i>· {{ f.proposal_by }}</i></template>
            <details v-if="f.history?.length > 1"><summary>Anciennes valeurs ({{ f.history.length - 1 }})</summary><div v-for="(h, i) in f.history.slice(1)" :key="i">{{ h.value }} <i>· {{ h.author === "Toi" ? "toi" : h.author }} · {{ when(h.ts) }}</i></div></details></span>
          <span class="acts">
            <template v-if="(f.status !== 'stable' && f.author !== 'SIX') || f.proposal"><button type="button" @click="factAct(ws.open, f.name, 'confirm')">Confirmer</button><button type="button" @click="factAct(ws.open, f.name, 'reject')">Refuser</button></template>
            <button v-else-if="f.author !== 'SIX'" type="button" :aria-label="`Retirer ${f.name}`" @click="act({ action: 'unfact', name: f.name })">✕</button>
          </span>
        </div>
      </template>
      <template v-else>
        <div v-for="l in art.usedBy" :key="'u' + l.id" class="line"><span>Utilisé par <b>{{ spaceName(l.from) }}</b> · {{ l.mode === "figé" ? `figé, version ${l.version}` : "vivant" }}</span></div>
        <div v-for="l in art.links" :key="l.id" class="line">
          <span>Ce Space utilise <b>{{ l.path || "un fichier supprimé" }}</b><template v-if="l.space"> ({{ spaceName(l.space) }})</template> · {{ l.mode === "figé" ? `figé, version ${l.version}` : "vivant" }}</span>
          <button type="button" aria-label="Retirer le lien" @click="act({ action: 'unlink', target: l.id })">✕</button>
        </div>
        <p v-if="!art.others.length && !art.links.length && !art.usedBy.length">Aucun fichier dans les autres Spaces de ce projet.</p>
        <form v-if="art.others.length" @submit.prevent="addLink">
          <select v-model="target" aria-label="Fichier à relier"><option value="">Relier un fichier d'un autre Space…</option><option v-for="o in art.others" :key="o.id" :value="o.id">{{ spaceName(o.space) }} / {{ o.path }}</option></select>
          <select v-model="mode" aria-label="Type de lien"><option value="vivant">vivant</option><option value="figé">figé</option></select>
          <button type="submit">Relier</button>
        </form>
      </template>
    </div>
    </template>
    <slot name="more" />
    </div>
  </div>
</template>
<style scoped>
.art { display: flex; flex-wrap: wrap; min-width: 0; align-items: center; gap: 6px; margin-right: auto; position: relative; }
.items { display: contents; }
.menu { margin: 0; } .menu .dots { position: relative; font-weight: 700; letter-spacing: 1px; color: #C7C4DE; } .dot { position: absolute; top: 2px; right: 1px; width: 6px; height: 6px; border-radius: 50%; background: #7B6EF6; }
.menu .items { position: absolute; top: calc(100% + 8px); right: 0; z-index: 30; width: min(340px, 80vw); max-height: 60vh; overflow: auto; display: flex; flex-direction: column; padding: 6px; border-radius: 12px; background: #252238; box-shadow: 0 12px 32px rgba(0,0,0,.5); font-size: 13px; }
.menu .items > button { text-align: left; color: #E8E6F5; padding: 7px 10px; } .menu .items > button:hover, .menu .items > button[aria-expanded="true"] { background: rgba(232,230,245,.07); } .menu .items > button.due { background: transparent; color: #A79EFA; }
.badge { white-space: nowrap; padding: 1px 8px; border-radius: 999px; background: rgba(141,138,171,0.2); color: #E8E6F5; } .badge.on { background: rgba(123,110,246,0.25); color: #D9D5FF; }
button { border: 0; border-radius: 7px; background: transparent; color: #A79EFA; padding: 3px 7px; font: inherit; white-space: nowrap; cursor: pointer; }
button:hover, button[aria-expanded="true"] { background: #1C1A2E; }
.tag { padding: 0 7px; border-radius: 999px; background: rgba(123,110,246,0.25); color: #D9D5FF; font-style: normal; font-size: 11.5px; }
button.due { color: #D9D5FF; background: rgba(123,110,246,0.25); } .acts { display: flex; gap: 2px; flex: none; }
label { display: flex; align-items: center; gap: 4px; color: #D9D5FF; cursor: pointer; } input[type="checkbox"] { flex: none; accent-color: #7B6EF6; }
button.ok { background: #7B6EF6; color: #0B0A12; font-weight: 600; }
.pop { position: absolute; bottom: calc(100% + 6px); left: 0; z-index: 30; width: min(440px, 80vw); max-height: 300px; overflow: auto; display: flex; flex-direction: column; gap: 4px; padding: 10px; border-radius: 12px; background: #252238; color: #E8E6F5; font-size: 12.5px; }
.line { display: flex; align-items: center; justify-content: space-between; gap: 8px; min-height: 26px; } .line b { font-weight: 600; } summary { color: #A79EFA; cursor: pointer; } i { color: #9A97B5; font-style: normal; }
p { margin: 2px 0 6px; color: #A9A6C6; }
form { display: flex; gap: 6px; margin-top: 4px; } input, select { min-width: 0; flex: 1; border: 0; border-radius: 8px; background: #0B0A12; color: #E8E6F5; padding: 6px 8px; font: inherit; }
form select:last-of-type { flex: 0 0 auto; }
.menu .pop { position: static; width: auto; max-height: none; overflow: visible; padding: 4px 10px 10px; background: transparent; }
</style>
