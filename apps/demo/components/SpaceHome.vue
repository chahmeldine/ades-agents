<script setup lang="ts">
// L'accueil d'un Space : une synthèse de ce qu'il contient, puis ses fichiers à ouvrir.
import { LOCALE } from "~/proto/lang";
import { computed, ref, watch } from "vue";
import { ICONS, ago, apps, folders, label, piles, visible, within, type Entry } from "~/proto/home";
import { NAMES, loadRepo, repo } from "~/proto/repo";
const props = defineProps<{ ws: any; make: readonly (readonly [string, () => unknown])[] }>();
const ws = props.ws;
const coding = computed(() => ws.type === "Coding");
const here = computed(() => ws.names.spaces.find((s: any) => s.key === ws.space));
const name = computed(() => (here.value?.name === `Nouveau ${ws.type}` ? `Space ${ws.type}` : here.value?.name ?? `Space ${ws.type}`));
const goal = computed(() => String(here.value?.specs ?? "").match(/Objectif : ([^\n]+)/)?.[1] ?? "");
// Un Space Office se parcourt par dossiers, comme sur un ordinateur ; les autres, par sorte de contenu.
const office = computed(() => ws.type === "Office"), dir = ref("");
const dirs = computed(() => (office.value ? folders(ws.entries, dir.value) : []));
const path = computed(() => dir.value.split("/").filter(Boolean).map((text, i, all) => ({ text, to: all.slice(0, i + 1).join("/") })));
const scope = computed(() => (dir.value ? ws.entries.filter((e: Entry) => e.path.startsWith(`${dir.value}/`)) : ws.entries));
watch(() => [ws.spaceKey, scope.value.length], ([key], [old]) => { if (key !== old || (dir.value && !scope.value.length)) dir.value = ""; });
const last = computed(() => (office.value && !dir.value && dirs.value.length ? visible(ws.entries).sort((a, b) => b.at - a.at).slice(0, 4) : []));
const list = computed(() => (coding.value ? [] : piles(ws.type, scope.value)));
const iconOf = (e: Entry) => piles(ws.type, [e])[0]!.icon;
const code = computed(() => (coding.value ? apps(ws.entries, here.value?.name ?? "Application") : []));
const total = computed(() => visible(ws.entries).length);
const mine = computed(() => repo.key === ws.spaceKey && repo.ready);
watch(() => [ws.spaceKey, ws.entries, coding.value], () => { if (coding.value && ws.spaceKey) loadRepo(ws); }, { immediate: true });

const only = ref("");
watch(list, (l) => { if (!l.some((p) => p.id === only.value)) only.value = ""; });
// Une sorte choisie en haut montre tous ses fichiers, où qu'ils soient ; sinon, seulement ceux du dossier ouvert.
const groups = computed(() => (only.value || !office.value ? list.value : piles(ws.type, within(ws.entries, dir.value))).filter((p) => !only.value || p.id === only.value));
const most = (p: { id: string }) => (only.value === p.id ? 400 : 8);
const figures = computed(() => (coding.value
  ? [{ id: "app", n: code.value.length, text: code.value.length > 1 ? "applications" : "application", icon: ICONS.app },
    ...(mine.value && repo.linked ? [{ id: "depot", n: 1, text: "dépôt relié", icon: ICONS.code }, { id: "commit", n: repo.commits, text: repo.commits > 1 ? "commits" : "commit", icon: ICONS.commit }, { id: "branche", n: repo.branches.length || 1, text: repo.branches.length > 1 ? "branches" : "branche", icon: ICONS.branch }] : []),
    { id: "fichier", n: total.value, text: total.value > 1 ? "fichiers" : "fichier", icon: ICONS.file }]
  : list.value.map((p) => ({ id: p.id, n: p.files.length, text: p.files.length > 1 ? p.many : p.one, icon: p.icon }))));
const IMAGE = /\.(png|jpe?g|webp|gif|svg)$/i, VIDEO = /\.(mp4|webm|mov|m4v)$/i;
const folder = (p: string) => p.slice(0, Math.max(0, p.lastIndexOf("/")));
// Les types d'applications, quand il y en a plusieurs : un clic n'en garde qu'un.
const kinds = computed(() => [...new Set(code.value.map((a) => a.kind))].map((k) => ({ k, n: code.value.filter((a) => a.kind === k).length })));
const kind = ref("");
const shownApps = computed(() => code.value.filter((a) => !kinds.value.some((x) => x.k === kind.value) || a.kind === kind.value));
// Un Space Design garde ses imports dans l'explorateur ; ailleurs, le premier fichier importé s'ouvre.
const bring = () => ws.pickFiles(async (files: File[]) => { const added = await ws.upload(files, dir.value || ws.dir, ws.space, false); if (added[0] && ws.type !== "Design") ws.openFile(added[0]); });
const open = (e: Entry) => ws.openFile(e.path, true);
const numeral = (n: number) => n.toLocaleString(LOCALE);
</script>
<template>
  <div class="accueil"><div class="page">
    <div class="tete"><div><h1>{{ name }}</h1><p v-if="goal">{{ goal }}</p></div>
      <div class="gestes"><button v-for="[text, run] in make" :key="text" type="button" @click="run">{{ text }}</button><button v-if="coding" type="button" @click="ws.pickFolder()">Importer un dossier</button><button type="button" class="fort" @click="bring">Importer des fichiers</button></div>
    </div>
    <ul v-if="total" class="chiffres" aria-label="Synthèse">
      <li v-for="f in figures" :key="f.id"><component :is="coding ? 'div' : 'button'" :type="coding ? undefined : 'button'" :aria-pressed="coding ? undefined : only === f.id" :class="['chiffre', { choisi: only === f.id }]" @click="coding || (only = only === f.id ? '' : f.id)">
        <svg viewBox="0 0 24 24" aria-hidden="true"><path :d="f.icon" /></svg><b>{{ numeral(f.n) }}</b><span>{{ f.text }}</span></component></li>
    </ul>
    <p v-else-if="ws.ready" class="vide">Ce Space est vide. {{ coding ? "Importe le dossier de ton projet, ou crée un fichier." : make.length ? "Importe un fichier, ou crée le premier ci-dessus." : "Importe un fichier pour commencer." }}</p>

    <template v-if="coding">
      <section v-if="code.length"><h2>Applications</h2><div v-if="kinds.length > 1" class="types"><button v-for="x in kinds" :key="x.k" type="button" :aria-pressed="kind === x.k" :class="{ choisi: kind === x.k }" @click="kind = kind === x.k ? '' : x.k">{{ x.k }} <small>{{ x.n }}</small></button></div><div class="cartes larges">
        <button v-for="a in shownApps" :key="a.dir" type="button" class="carte app" :title="a.dir || a.name" @click="ws.openApp(a)"><svg viewBox="0 0 24 24" aria-hidden="true"><path :d="ICONS.app" /></svg><span class="mots"><b>{{ a.name }}</b><small>{{ [a.dir, `${a.files} ${a.files > 1 ? "fichiers" : "fichier"}`].filter(Boolean).join(" · ") }}</small></span><span class="type">{{ a.kind }}</span></button>
      </div></section>
      <section v-if="mine && total"><h2>Dépôt</h2>
        <div v-if="repo.linked" class="depot"><p><b>{{ NAMES[repo.linked.provider] }} · {{ repo.linked.repo }}</b><small>Branche {{ repo.linked.branch }}{{ repo.pending ? ` · ${repo.pending} ${repo.pending > 1 ? "fichiers" : "fichier"} à envoyer` : " · tout est envoyé" }}</small></p>
          <ol v-if="repo.recent.length" aria-label="Derniers commits"><li v-for="c in repo.recent" :key="c.id"><span>{{ c.text }}</span><small>{{ c.by }} · {{ ago(c.at) }}</small></li></ol></div>
        <p v-else class="vide">Aucun dépôt relié. « Connecter GitHub ou GitLab » est en haut à gauche.</p>
      </section>
    </template>
    <template v-else>
    <nav v-if="office && dir" class="chemin" aria-label="Dossier ouvert"><button type="button" @click="dir = ''">{{ name }}</button><template v-for="(s, i) in path" :key="s.to"><i>/</i><button type="button" :aria-current="i === path.length - 1 ? 'page' : undefined" @click="dir = s.to">{{ s.text }}</button></template></nav>
    <section v-if="dirs.length && !only"><h2>Dossiers</h2><div class="cartes larges dossiers"><button v-for="d in dirs" :key="d.path" type="button" class="carte app" :title="d.path" @click="dir = d.path"><svg viewBox="0 0 24 24" aria-hidden="true"><path :d="ICONS.folder" /></svg><span class="mots"><b>{{ d.name }}</b><small>{{ d.files }} {{ d.files > 1 ? "fichiers" : "fichier" }} · {{ ago(d.at) }}</small></span></button></div></section>
    <section v-if="last.length && !only"><h2>Derniers fichiers modifiés</h2><div class="cartes"><button v-for="e in last" :key="e.path" type="button" class="carte" :title="e.path" @click="open(e)"><span class="vue"><img v-if="IMAGE.test(e.path)" :src="ws.raw(e.path)" alt="" loading="lazy" /><svg v-else viewBox="0 0 24 24" aria-hidden="true"><path :d="iconOf(e)" /></svg></span><span class="mots"><b>{{ label(e.path) }}</b><small>{{ [folder(e.path), ago(e.at)].filter(Boolean).join(" · ") }}</small></span></button></div></section>
    <section v-for="p in groups" :key="p.id"><h2>{{ p.files.length > 1 ? p.many : p.one }}</h2><div class="cartes">
      <button v-for="e in p.files.slice(0, most(p))" :key="e.path" type="button" class="carte" :title="e.path" @click="open(e)">
        <span class="vue"><img v-if="IMAGE.test(e.path)" :src="ws.raw(e.path)" alt="" loading="lazy" /><video v-else-if="VIDEO.test(e.path)" :src="ws.raw(e.path)" preload="metadata" muted /><svg v-else viewBox="0 0 24 24" aria-hidden="true"><path :d="p.icon" /></svg></span>
        <span class="mots"><b>{{ label(e.path) }}</b><small>{{ [folder(e.path), ago(e.at)].filter(Boolean).join(" · ") }}</small></span></button>
    </div><button v-if="p.files.length > most(p)" type="button" class="suite" @click="only = p.id">Voir les {{ p.files.length }}</button></section>
    </template>
  </div></div>
</template>
<style scoped>
.accueil { flex: 1; min-height: 0; overflow-y: auto; container-type: inline-size; background: #0B0A12; color: #E8E6F5; font-size: 14px; } .page { max-width: 1040px; margin: 0 auto; padding: 30px 32px 60px; box-sizing: border-box; }
.tete { display: flex; flex-wrap: wrap; align-items: flex-start; justify-content: space-between; gap: 14px 24px; } .tete > div:first-child { flex: 1 1 260px; min-width: 0; } h1 { margin: 0; font-size: 24px; font-weight: 700; line-height: 1.25; } .tete p { margin: 6px 0 0; color: #A9A6C6; line-height: 1.5; }
.gestes { display: flex; flex-wrap: wrap; gap: 8px; } button { font: inherit; color: inherit; border: 0; cursor: pointer; } button:focus-visible { outline: 2px solid #A79EFA; outline-offset: 2px; }
.gestes button { border-radius: 9px; background: #1C1A2E; padding: 8px 13px; font-size: 13px; white-space: nowrap; } .gestes button:hover { background: #252238; } .gestes .fort { background: #7B6EF6; color: #0B0A12; font-weight: 600; } .gestes .fort:hover { background: #A79EFA; }
.chiffres { display: grid; grid-template-columns: repeat(auto-fit, minmax(132px, 1fr)); gap: 10px; margin: 24px 0 0; padding: 0; list-style: none; }
.chiffre { box-sizing: border-box; width: 100%; height: 100%; display: grid; grid-template-columns: 1fr auto; align-items: center; gap: 2px 8px; padding: 14px 16px; border-radius: 14px; background: #151423; text-align: left; } button.chiffre:hover { background: #1C1A2E; } .chiffre.choisi { background: #252238; box-shadow: inset 0 0 0 1.5px #7B6EF6; }
.chiffre b { grid-row: 1; grid-column: 1; font-size: 26px; font-weight: 700; line-height: 1.15; font-variant-numeric: tabular-nums; } .chiffre svg { grid-row: 1; grid-column: 2; } .chiffre span { grid-column: 1 / -1; color: #A9A6C6; font-size: 13px; }
svg { width: 20px; height: 20px; fill: none; stroke: #A79EFA; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
section { margin-top: 30px; } h2 { margin: 0 0 12px; font-size: 15px; font-weight: 600; } h2::first-letter { text-transform: uppercase; }
.cartes { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 12px; } .carte { min-width: 0; display: flex; flex-direction: column; padding: 0; border-radius: 12px; background: #151423; text-align: left; overflow: hidden; } .carte:hover { background: #1C1A2E; }
.vue { height: 96px; display: grid; place-items: center; background: #1C1A2E; overflow: hidden; } .vue svg { width: 30px; height: 30px; } .vue img, .vue video { width: 100%; height: 96px; object-fit: contain; } .vue img { box-sizing: border-box; padding: 8px; background: repeating-conic-gradient(#6F6C8C 0 25%, #8C89A8 0 50%) 0 0 / 14px 14px; }
.mots { min-width: 0; display: flex; flex-direction: column; gap: 2px; padding: 9px 12px 11px; } .mots b { font-size: 13.5px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } small { color: #8C89A8; font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.cartes.larges { grid-template-columns: repeat(auto-fill, minmax(min(300px, 100%), 1fr)); } .type { flex: 0 0 auto; margin-left: auto; padding: 4px 10px; border-radius: 999px; background: #252238; color: #D9D5FF; font-size: 12px; font-weight: 600; }
.chemin { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; margin: 24px 0 -8px; color: #5E5B7A; } .chemin i { font-style: normal; } .chemin button { padding: 5px 8px; border-radius: 8px; background: transparent; color: #A9A6C6; } .chemin button:hover { background: #1C1A2E; } .chemin [aria-current] { color: #E8E6F5; font-weight: 600; } .cartes.dossiers { grid-template-columns: repeat(auto-fill, minmax(min(220px, 100%), 1fr)); }
.types { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 12px; } .types button { padding: 6px 12px; border-radius: 999px; background: #151423; font-size: 13px; } .types button:hover { background: #1C1A2E; } .types .choisi { background: #252238; box-shadow: inset 0 0 0 1.5px #7B6EF6; }
.carte.app { flex-direction: row; align-items: center; padding: 8px 14px 8px 16px; } .carte.app svg { flex: 0 0 auto; }
.suite { margin-top: 10px; padding: 6px 0; background: transparent; color: #A79EFA; font-size: 13px; } .vide { margin: 24px 0 0; color: #A9A6C6; line-height: 1.5; } section .vide { margin: 0; }
.depot { border-radius: 12px; background: #151423; padding: 14px 16px; } .depot p { margin: 0; display: flex; flex-direction: column; gap: 3px; } ol { margin: 12px 0 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 9px; } ol li { display: flex; gap: 12px; justify-content: space-between; } ol span { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } ol small { flex: 0 0 auto; }
@container (max-width: 560px) { .page { padding: 20px 16px 48px; } .cartes { grid-template-columns: repeat(auto-fill, minmax(128px, 1fr)); } }
</style>
