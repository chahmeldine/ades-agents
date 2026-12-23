<script setup lang="ts">
// Corps du widget Navigateur de la maquette : barre d'adresse et page réelle, à la largeur d'écran choisie.
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";

const props = defineProps<{ ws: any }>();
const index = () => props.ws.entries.find((e: any) => /(^|\/)index\.html$/.test(e.path))?.path ?? "";
const address = ref(index()), current = ref(address.value), version = ref(0);
const external = computed(() => /^https?:\/\//i.test(current.value));
// Aperçu d'un fichier du Space : page par défaut dès qu'elle existe, rechargée quand le code change.
watch(index, (path) => { if (path && !current.value) address.value = current.value = path; });
watch(() => Math.max(0, ...props.ws.entries.filter((e: any) => /\.(html|css|js|json|svg)$/i.test(e.path)).map((e: any) => e.at)), (at, before) => { if (before && at > before && !external.value) version.value++; });
const src = computed(() => !current.value ? "" : external.value ? current.value : `/api/ui/preview/${props.ws.project}/${props.ws.space}/${current.value.split("/").map(encodeURIComponent).join("/")}?v=${version.value}`);
// Les pages du Space sont isolées par le serveur (CSP sandbox) : aucun attribut ici, certains navigateurs bloquent le cadre sinon.
// Une adresse tapée qui vise Acrom lui-même reste en bac à sable.
const sandbox = computed(() => (!external.value ? undefined : new URL(current.value).host === location.host ? "allow-scripts allow-forms" : "allow-scripts allow-forms allow-modals allow-popups allow-same-origin"));
function go() {
  let a = address.value.trim();
  if (/^(localhost|127\.0\.0\.1)(:|\/|$)/.test(a)) a = `http://${a}`;
  // Une adresse de site tapée sans « https:// » n'est pas un fichier du Space.
  else if (/^[\w-]+(\.[\w-]+)+(:\d+)?(\/|$)/.test(a) && !/\.(html?|svg|css|js|json|md)$/i.test(a) && !props.ws.entries.some((e: any) => e.path === a)) a = `https://${a}`;
  current.value = address.value = a || index();
  version.value++;
}
// La page garde sa vraie largeur (1440, 390…) ; elle est réduite si le widget est plus étroit.
const stage = ref<HTMLElement>(), size = ref({ w: 0, h: 0 });
let observer: ResizeObserver;
onMounted(() => { observer = new ResizeObserver(([e]) => (size.value = { w: e!.contentRect.width, h: e!.contentRect.height })); observer.observe(stage.value!); });
onBeforeUnmount(() => observer?.disconnect());
const scale = computed(() => (props.ws.web.px && size.value.w ? Math.min(1, (size.value.w - 6) / props.ws.web.px) : 1));
const box = computed(() => (props.ws.web.px ? { width: `${props.ws.web.px * scale.value}px`, border: props.ws.web.bd, borderRadius: props.ws.web.rad } : { width: "100%" }));
const frame = computed(() => (props.ws.web.px ? { width: `${props.ws.web.px}px`, height: `${size.value.h / scale.value}px`, transform: `scale(${scale.value})` } : { width: "100%", height: "100%" }));
</script>
<template>
  <form @submit.prevent="go">
    <button type="button" title="Recharger" aria-label="Recharger" @click="version++">⟳</button>
    <input v-model="address" aria-label="Adresse" placeholder="index.html ou localhost:5173" />
  </form>
  <div ref="stage" class="stage" :style="{ background: ws.web.bg }">
    <div v-if="src" class="box" :style="box"><iframe :key="src + version" :src="src" :sandbox="sandbox" :style="frame" title="Aperçu"></iframe></div>
    <p v-else>Crée un index.html, ou lance ton serveur dans le terminal puis tape son adresse.</p>
  </div>
</template>
<style scoped>
form { display: flex; gap: 8px; padding: 10px 12px; flex: 0 0 auto; }
input, button { border: 0; border-radius: 999px; background: #0B0A12; color: #A9A6C6; padding: 7px 12px; font-family: "DM Mono", monospace; font-size: 12.5px; } input { flex: 1; min-width: 0; } button { cursor: pointer; }
.stage { flex: 1; min-height: 0; margin: 0 12px 12px; display: flex; justify-content: center; border-radius: 10px; overflow: hidden; }
.box { height: 100%; overflow: hidden; background: #fff; } iframe { border: 0; background: #fff; transform-origin: 0 0; display: block; }
p { align-self: center; max-width: 260px; text-align: center; color: #A9A6C6; font-size: 13px; }
</style>
