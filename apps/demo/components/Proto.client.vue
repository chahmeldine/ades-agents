<script setup lang="ts">
import { speak } from "~/proto/lang";
import Automations from "./Automations.vue";
import { watch, computed, h, onBeforeUnmount, onMounted, reactive } from "vue";
import DevicesDialog from "./DevicesDialog.vue";
import PasswordsDialog from "./PasswordsDialog.vue";
import ConnectDialog from "./ConnectDialog.vue";
import ModelDialog from "./ModelDialog.vue";
import Sheet from "./Sheet.vue";
import PublishDocs from "./editors/PublishDocs.vue";
import CodeSource from "./editors/CodeSource.vue";
import CodeBranch from "./editors/CodeBranch.vue";
import SpaceCenter from "./SpaceCenter.vue";
import SpaceNetwork from "./SpaceNetwork.vue";
import FicheProjet from "./FicheProjet.vue";
import BrowserPane from "./editors/BrowserPane.vue";
import TerminalPane from "./editors/TerminalPane.vue";
import UrlDialog from "./UrlDialog.vue";
import SetupBanner from "./SetupBanner.vue";
import Tour from "./Tour.vue";
import Pilot from "./Pilot.vue";
import Dictee from "./Dictee.vue";
import { useExplorer } from "~/proto/explorer";
import { useImporter } from "~/proto/importer";
import { useProtection } from "~/proto/protection";
import { useVoice } from "~/proto/voice";
import { useModels } from "~/proto/models";
import { useLive } from "~/proto/live";
import { createLogic, css, render, slots } from "~/proto/runtime";
const logic = createLogic();
// La vraie application, avec le moteur : aucune donnée d’exemple de la maquette.
logic.state.reel = true;
const { live, patch, loadModels, loadVault, loadStore, importLogins, ws } = useLive(logic);
const importer = useImporter(logic);
useExplorer(logic);
const voice = useVoice(logic, ws), models = useModels(logic, ws), protect = useProtection(logic, ws);
const pilot = reactive({ on: false, space: "" });
const piloted = (out: any) => Object.assign(out, { pilote: () => { pilot.space = out.spName ?? ""; pilot.on = !pilot.on; } });
const vals = computed(() => piloted(protect.patch(models.patch(voice.patch(importer.patch(patch(logic.renderVals())))))));
const View = () => render(vals.value);
// Les vrais outils vivent dans les widgets de la maquette (+ Widget, déplacer, redimensionner, réduire).
const center = (mode: string) => () => (ws.spaceKey && ws.space ? h(SpaceCenter, { key: `${ws.spaceKey}|${mode}`, ws, mode }) : null);
Object.assign(slots, {
  "acrom-autos": () => h(Automations, { logic, ws }),
      "acrom-fiche": () => h(FicheProjet, { logic, importer }),
  "acrom-reseau": () => { const pv = (vals.value as any).pv; return pv?.spaces ? h(SpaceNetwork, { key: pv.project, project: pv.project, spaces: pv.spaces, missions: pv.missions }) : null; },
  "acrom-accueil": center("home"),
  "acrom-ide": center("ide"),
  "acrom-read": center("read"),
  "acrom-depot": () => (ws.space ? h(CodeSource, { key: ws.spaceKey, ws }) : null),
  "acrom-branche": () => (ws.space ? h(CodeBranch, { key: ws.spaceKey, ws, say: (toast: string) => logic.setState({ toast }) }) : null),
  "acrom-publier": () => (ws.space ? h(PublishDocs, { key: ws.spaceKey, ws }) : null),
  "acrom-design": center("design"),
  "acrom-term": () => (ws.space ? h(TerminalPane, { key: `${ws.spaceKey}|${ws.tabDir()}`, ws, dir: ws.tabDir() }) : null),
  "acrom-web": () => (ws.space ? h(BrowserPane, { key: `${ws.spaceKey}|${ws.tabDir()}`, ws, dir: ws.tabDir() }) : null),
});
// Pendant qu'on étire ou déplace un widget, un cadre de page ne doit pas avaler la souris.
useHead({ style: [{ innerHTML: css + "\n#wgrid:active iframe { pointer-events: none }"
  // Space Design : tout l'écran sert à la maquette, sans barre d'onglet ni en-tête de widget.
  + "\ndiv:has(> #wgrid .design) > div:first-child { display: none !important }"
  + "\n#wgrid:has(.design) { padding: 0 !important }"
  + "\n#wgrid:has(.design) > section { border: 0 !important; border-radius: 0 !important }"
  + "\n#wgrid > section:has(.design) > div:first-child { display: none !important }"
  // Space sans widgets : ce qui est ouvert tient toute la place, sous ses onglets ; ni cadre, ni en-tête, ni fond à points.
  // La messagerie est un seul écran : elle n'a pas d'onglets non plus.
  + "\ndiv:has(> #wgrid .courrier) > div:first-child { display: none !important }"
  + "\n#wgrid:has(.plein) { padding: 0 !important; background-image: none !important }"
  + "\n#wgrid > section:has(.plein) { border-radius: 0 !important; background: #0B0A12 !important }"
  + "\n#wgrid > section:has(.plein) > div:not(.editor) { display: none !important }"
  // Téléphone (ADÈS Connect) : le menu puis le contenu occupent chacun l'écran et se font glisser ; le chat passe sous la page.
  + "\n@media (max-width: 760px) {"
  + " #__nuxt > div > div { overflow-x: auto; scroll-snap-type: x mandatory }"
  + " #__nuxt > div > div > nav { position: sticky; left: 0; z-index: 5 }"
  + " aside.panneau, #__nuxt > div > div > main { flex: 0 0 calc(100vw - 60px) !important; width: calc(100vw - 60px) !important; min-width: 0; scroll-snap-align: end }"
  + " #__nuxt main > div:has(> aside[aria-label^='Chat']) { flex-direction: column !important; overflow-y: auto }"
  + " #__nuxt main > div:has(> aside[aria-label^='Chat']) > div:first-child { flex: 0 0 auto !important; width: 100% !important; min-height: 75vh }"
  + " #__nuxt main > div > aside[aria-label^='Chat'] { flex: 0 0 70vh !important; width: 100% !important }"
  + " }" }] });
// Trop étroit pour deux widgets côte à côte : ils se rangent l'un sous l'autre.
let grid: HTMLElement | null = null;
const width = new ResizeObserver(([e]) => { const narrow = e!.contentRect.width < 640; if (!!logic.state.wNarrow !== narrow) logic.setState({ wNarrow: narrow }); });
watch(vals, () => { const now = document.getElementById("wgrid"); if (now === grid) return; if (grid) width.unobserve(grid); grid = now; if (now) width.observe(now); }, { flush: "post", immediate: true });
onBeforeUnmount(() => width.disconnect());
// Un message d'information s'efface tout seul : il ne doit rien cacher.
let hide: ReturnType<typeof setTimeout>;
watch(() => logic.state.toast, (t) => { clearTimeout(hide); if (t) hide = setTimeout(() => logic.setState({ toast: "" }), 2500); });
onMounted(() => {
  logic.componentDidMount?.();
  speak();
});
function added(message: string) { live.url = ""; logic.setState({ toast: message }); loadStore(); loadModels(); }
function connected(message: string) { live.tool = ""; logic.setState({ toast: message }); loadStore(); loadVault(); }
</script>
<template>
  <View />
  <ModelDialog v-if="live.selected" :key="live.selected.key" :family="live.selected" @close="live.selected = null" @changed="loadModels(); loadVault()" />
  <UrlDialog v-if="live.url" :kind="live.url" @close="live.url = ''" @done="added" />
  <Sheet v-if="live.sheet" :sheet="live.sheet" @close="live.sheet = null" />
  <SetupBanner />
  <Tour :logic="logic" :ws="ws" :ready="importer.state.loaded" />
  <Pilot v-if="pilot.on" :logic="logic" :ws="ws" :space="pilot.space" @close="pilot.on = false" />
  <Dictee v-else />
  <DevicesDialog v-if="live.devices" @close="live.devices = false" />
  <PasswordsDialog v-if="live.passwords" @close="live.passwords = false" @done="loadVault()" @logins="(l) => { live.passwords = false; importLogins(l, true); }" />
  <ConnectDialog v-if="live.tool" :tool="live.tool" :kind="live.toolKind" @close="live.tool = ''" @done="connected" />
</template>
