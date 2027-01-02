<script setup lang="ts">
// Corps du widget Navigateur de la maquette : barre d'adresse et page réelle, à la largeur d'écran choisie.
// Un fichier du Space s'affiche dans un cadre ; un site, ou une page que l'agent pilote, dans un vrai navigateur (LiveWeb).
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { target } from "~/proto/site";
import LiveWeb from "./LiveWeb.vue";

const props = defineProps<{ ws: any; dir?: string }>();
// La page du projet ouvert, jamais celle d'un autre ; sans projet, la première du Space.
const index = () => { const all = props.ws.entries.filter((e: any) => /(^|\/)index\.html$/.test(e.path)); return (props.dir ? all.filter((e: any) => e.path.startsWith(`${props.dir}/`)) : all).sort((a: any, b: any) => a.path.split("/").length - b.path.split("/").length)[0]?.path ?? ""; };
const address = ref(index()), current = ref(address.value), version = ref(0), driven = ref(false), failed = ref(""), typing = ref(false), busy = ref(false);
const external = computed(() => /^https?:\/\//i.test(current.value));
const real = computed(() => !!current.value && !failed.value && (external.value || driven.value));
const encoded = computed(() => current.value.split("/").map(encodeURIComponent).join("/"));
const page = ref<InstanceType<typeof LiveWeb>>();
// Aperçu d'un fichier du Space : page par défaut dès qu'elle existe, rechargée quand le code change.
watch(index, (path) => { if (path && !current.value) address.value = current.value = path; });
watch(() => Math.max(0, ...props.ws.entries.filter((e: any) => /\.(html|css|js|json|svg)$/i.test(e.path)).map((e: any) => e.at)), (at, before) => { if (before && at > before && !external.value) reload(); });
const src = computed(() => !current.value ? "" : external.value ? current.value : `/api/ui/preview/${props.ws.project}/${props.ws.space}/${encoded.value}?v=${version.value}`);
// Les pages du Space sont isolées par le serveur (CSP sandbox) : aucun attribut ici, certains navigateurs bloquent le cadre sinon.
// Une adresse tapée qui vise Acrom lui-même reste en bac à sable.
const sandbox = computed(() => (!external.value ? undefined : new URL(current.value).host === location.host ? "allow-scripts allow-forms" : "allow-scripts allow-forms allow-modals allow-popups allow-same-origin"));
function go() {
  const next = target(address.value, props.ws.entries.map((e: any) => e.path)) || index();
  failed.value = ""; typing.value = false; address.value = next;
  // La page a pu suivre un lien depuis : la même adresse se rouvre vraiment.
  if (next === current.value) { if (real.value) void page.value?.visit(); else reload(); } else { current.value = next; version.value++; }
}
function reload() { if (real.value) void page.value?.reload(); else version.value++; }
/** La page a changé d'adresse toute seule (un lien suivi) : la barre la suit, sans la rouvrir. */
function moved(p: { url: string; loading: boolean }) { busy.value = p.loading; if (!typing.value && !p.url.includes("/apercu/")) address.value = p.url; }
// La page garde sa vraie largeur (1440, 390…) ; elle est réduite si le widget est plus étroit.
const stage = ref<HTMLElement>(), size = ref({ w: 0, h: 0 });
let observer: ResizeObserver;
/** Le pilote demande la page : un fichier du Space passe lui aussi dans le vrai navigateur, le temps qu'il conduise. */
const drive = async (on: boolean) => { driven.value = on; await nextTick(); };
onMounted(() => { observer = new ResizeObserver(([e]) => (size.value = { w: e!.contentRect.width, h: e!.contentRect.height })); observer.observe(stage.value!); props.ws.drive = drive; });
onBeforeUnmount(() => { observer?.disconnect(); if (props.ws.drive === drive) props.ws.drive = null; });
const scale = computed(() => (props.ws.web.px && size.value.w ? Math.min(1, (size.value.w - 6) / props.ws.web.px) : 1));
const box = computed(() => (props.ws.web.px ? { width: `${props.ws.web.px * scale.value}px`, border: props.ws.web.bd, borderRadius: props.ws.web.rad } : { width: "100%" }));
const frame = computed(() => (props.ws.web.px ? { width: `${props.ws.web.px}px`, height: `${size.value.h / scale.value}px`, transform: `scale(${scale.value})` } : { width: "100%", height: "100%" }));
</script>
<template>
  <form data-adresse @submit.prevent="go">
    <template v-if="real"><button type="button" title="Page précédente" aria-label="Page précédente" @click="page?.back()">‹</button><button type="button" title="Page suivante" aria-label="Page suivante" @click="page?.forward()">›</button></template>
    <button type="button" title="Recharger" aria-label="Recharger" :class="{ busy }" @click="reload">⟳</button>
    <input v-model="address" aria-label="Adresse" placeholder="index.html, un site ou localhost:5173" @focus="typing = true" @blur="typing = false" />
  </form>
  <div ref="stage" class="stage" :style="{ background: ws.web.bg }">
    <div v-if="real && size.w" class="box" :style="box"><LiveWeb ref="page" :ws="ws" :url="external ? current : `space:${encoded}`" :width="ws.web.px || size.w" :height="size.h / scale" :scale="scale" @at="moved" @fail="(why) => (failed = why)" /></div>
    <div v-else-if="src" class="box" :style="box"><iframe :key="src + version" :src="src" :sandbox="sandbox" :style="frame" title="Aperçu"></iframe></div>
    <p v-else>{{ dir ? "Lance ce projet dans le terminal, puis" : "Crée un index.html, ou" }} tape l'adresse d'un site ou de ton serveur.</p>
  </div>
</template>
<style scoped>
form { display: flex; gap: 8px; padding: 10px 12px; flex: 0 0 auto; }
input, button { border: 0; border-radius: 999px; background: #0B0A12; color: #A9A6C6; padding: 7px 12px; font-family: "DM Mono", monospace; font-size: 12.5px; } input { flex: 1; min-width: 0; } button { cursor: pointer; } .busy { color: #A79EFA; } input:focus-visible, button:focus-visible { outline: 2px solid #A79EFA; outline-offset: 1px; }
.stage { flex: 1; min-height: 0; margin: 0 12px 12px; display: flex; justify-content: center; border-radius: 10px; overflow: hidden; }
.box { height: 100%; overflow: hidden; background: #fff; } iframe { border: 0; background: #fff; transform-origin: 0 0; display: block; }
p { align-self: center; max-width: 260px; text-align: center; color: #A9A6C6; font-size: 13px; }
</style>
