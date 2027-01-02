<script setup lang="ts">
// La visite guidée : le curseur de ONE, dessiné par l'application, à côté de ta souris. Tu cliques : il se met en pause.
import { named, say } from "~/proto/lang";
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { appTour, projectTour, spaceTour, type Step, type Tour } from "~/proto/tour";

const props = defineProps<{ logic: any; ws: any; ready: boolean }>();
const tour = ref<Tour | null>(null), at = ref(0), paused = ref(false);
const cursor = ref({ x: window.innerWidth / 2, y: window.innerHeight / 2, shown: false, press: false });
const ring = ref<null | { x: number; y: number; w: number; h: number }>(null);
const step = computed<Step | null>(() => tour.value?.steps[at.value] ?? null);
const bubble = ref<HTMLElement>();
let turn = 0;

const seen = (id: string) => !!props.logic.state.tour?.[id];
const done = (id: string) => props.logic.setState({ tour: { ...props.logic.state.tour, [id]: true } });

// La visite qui correspond à l'endroit où tu es, si tu ne l'as pas encore vue.
const wanted = computed<Tour | null>(() => {
  const s = props.logic.state;
  if (!props.ready) return null;
  if (!seen("app")) return appTour();
  const made = (s.pNew || []).find((p: any) => p.id === s.project);
  if (!made) return null;
  if (s.page === "project" && !seen(`projet:${made.id}`)) return projectTour(made.id, made.name);
  const key = `${s.project}|${s.space}`;
  if (s.page === "space" && props.ws.type && !seen(`space:${key}`)) return spaceTour(key, s.spNames?.[key] || props.ws.type, props.ws.type);
  return null;
});
watch(() => wanted.value?.id, () => { if (!tour.value && wanted.value) start(wanted.value); }, { immediate: true });

function start(next: Tour) { tour.value = next; at.value = 0; paused.value = false; play(); }

const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));
function find(s: Step): HTMLElement | null {
  if (!s.sel) return null;
  const all = [...document.querySelectorAll<HTMLElement>(named(s.sel))];
  return (s.label ? all.find((e) => [s.label, say(s.label!)].includes(e.textContent?.trim())) : all[0]) ?? null;
}
/** Le curseur va jusqu'à la cible, l'entoure et, s'il le faut, clique. */
async function play() {
  const mine = ++turn, s = step.value;
  ring.value = null;
  if (!s) return;
  await nextTick();
  await pause(120);
  const el = find(s);
  if (mine !== turn || !el) { cursor.value.shown = false; return; }
  el.scrollIntoView({ block: "nearest" });
  const r = el.getBoundingClientRect();
  cursor.value = { x: r.left + r.width / 2, y: r.top + r.height / 2, shown: true, press: false };
  await pause(650);
  if (mine !== turn) return;
  if (s.click) {
    cursor.value.press = true;
    el.click();
    await pause(180);
    cursor.value.press = false;
  }
  await nextTick();
  const now = (find(s) ?? el).getBoundingClientRect();
  if (mine === turn) ring.value = { x: now.left - 4, y: now.top - 4, w: now.width + 8, h: now.height + 8 };
}

function go(delta: number) {
  const n = at.value + delta;
  if (!tour.value) return;
  if (n >= tour.value.steps.length) return stop();
  at.value = Math.max(0, n);
  paused.value = false;
  play();
}
function stop() {
  turn++;
  if (tour.value) done(tour.value.id);
  tour.value = null;
  ring.value = null;
  cursor.value.shown = false;
  nextTick(() => { if (wanted.value) start(wanted.value); });
}
function resume() { paused.value = false; play(); }

// Un clic de ta part (pas celui du curseur de ONE) hors de la bulle : la visite s'arrête là et t'attend.
function yours(e: Event) {
  if (!tour.value || paused.value || !e.isTrusted || bubble.value?.contains(e.target as Node)) return;
  turn++;
  paused.value = true;
  ring.value = null;
  cursor.value.shown = false;
}
const replay = () => { props.logic.setState({ tour: {}, page: "newproject" }); tour.value = null; nextTick(() => start(appTour())); };
onMounted(() => { document.addEventListener("pointerdown", yours, true); window.addEventListener("ades:visite", replay); });
onBeforeUnmount(() => { document.removeEventListener("pointerdown", yours, true); window.removeEventListener("ades:visite", replay); });
</script>
<template>
  <div v-if="tour && step" class="visite">
    <div v-if="step.scene && !paused" class="voile" />
    <div v-if="ring" class="cadre" :style="{ left: ring.x + 'px', top: ring.y + 'px', width: ring.w + 'px', height: ring.h + 'px' }" />
    <div v-if="cursor.shown" class="curseur" :class="{ press: cursor.press }" :style="{ left: cursor.x + 'px', top: cursor.y + 'px' }" aria-hidden="true">
      <svg width="26" height="26" viewBox="0 0 24 24"><path d="M4 2l16 9-7 2-3 7z" fill="#7B6EF6" stroke="#fff" stroke-width="1.4" stroke-linejoin="round" /></svg>
      <span>{{ tour.who }}</span>
    </div>
    <section ref="bubble" class="bulle" :class="{ centre: step.scene && !paused }" role="dialog" aria-live="polite" :aria-label="`Visite guidée : ${step.title}`">
      <template v-if="paused">
        <p><b>{{ tour.who }}</b> : je t'attends. Regarde, clique, puis reprends quand tu veux.</p>
        <div class="actions"><button type="button" class="plein" @click="resume">Reprendre la visite</button><button type="button" @click="stop">Terminer</button></div>
      </template>
      <template v-else>
        <div v-if="step.scene" :key="step.scene" class="scene" :class="step.scene" aria-hidden="true">
          <template v-if="step.scene === 'bonjour'"><i class="one">ONE</i></template>
          <template v-else-if="step.scene === 'immeuble'">
            <div v-for="(f, i) in ['Projet 3', 'Projet 2', 'Projet 1']" :key="f" class="etage" :style="{ animationDelay: (2 - i) * 220 + 'ms' }"><small>{{ f }}</small><b /><b /><b /></div>
            <em>Ton compte</em>
          </template>
          <template v-else-if="step.scene === 'bureau'">
            <i class="chef">THREE</i>
            <div class="equipe"><i v-for="n in 3" :key="n" :style="{ animationDelay: 250 + n * 180 + 'ms' }">FOURTH</i></div>
          </template>
          <template v-else>
            <i class="chef">Toi</i><div class="equipe"><i style="animation-delay: 250ms">ONE</i><i style="animation-delay: 430ms">TWO</i><i style="animation-delay: 610ms">THREE</i><i style="animation-delay: 790ms">FOURTH</i></div>
          </template>
        </div>
        <small class="qui">{{ tour.who }} · {{ at + 1 }} sur {{ tour.steps.length }}</small>
        <h2>{{ step.title }}</h2>
        <p>{{ step.text }}</p>
        <div class="actions">
          <button type="button" class="plein" @click="go(1)">{{ at + 1 === tour.steps.length ? "Terminer" : "Suivant" }}</button>
          <button v-if="at" type="button" @click="go(-1)">Retour</button>
          <button v-if="at + 1 < tour.steps.length" type="button" class="passer" @click="stop">Passer la visite</button>
        </div>
      </template>
    </section>
  </div>
</template>
<style scoped>
.voile { position: fixed; inset: 0; background: rgba(11, 10, 18, .82); z-index: 900; }
.cadre { position: fixed; z-index: 901; border: 2px solid #7b6ef6; border-radius: 12px; pointer-events: none; box-shadow: 0 0 0 4px rgba(123, 110, 246, .25); }
.curseur { position: fixed; z-index: 903; pointer-events: none; transition: left .6s cubic-bezier(.4, 0, .2, 1), top .6s cubic-bezier(.4, 0, .2, 1); }
.curseur svg { display: block; transition: transform .12s; }
.curseur.press svg { transform: scale(.75); }
.curseur span { position: absolute; left: 18px; top: 22px; padding: 2px 7px; border-radius: 7px; background: #7b6ef6; color: #0b0a12; font: 700 11px "DM Sans", sans-serif; white-space: nowrap; }
.bulle { position: fixed; z-index: 902; right: 22px; bottom: 22px; width: min(360px, calc(100vw - 44px)); box-sizing: border-box; padding: 18px; border-radius: 18px; background: #1c1a2e; color: #e8e6f5; font: 15px/1.5 "DM Sans", sans-serif; box-shadow: 0 18px 50px rgba(0, 0, 0, .55); }
.bulle.centre { right: 50%; bottom: 50%; transform: translate(50%, 50%); width: min(480px, calc(100vw - 44px)); max-height: calc(100vh - 44px); overflow-y: auto; }
h2 { margin: 2px 0 6px; font: 700 20px Syne, sans-serif; }
p { margin: 0; }
.qui { color: #a79efa; font-size: 12.5px; }
.actions { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 14px; }
button { font: inherit; font-size: 14px; padding: 8px 14px; border: 0; border-radius: 10px; background: #252238; color: #e8e6f5; cursor: pointer; }
.plein { background: #7b6ef6; color: #0b0a12; font-weight: 700; }
.passer { margin-left: auto; background: transparent; color: #a9a6c6; }
.scene { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; min-height: 150px; margin-bottom: 14px; border-radius: 14px; background: #0b0a12; padding: 14px; }
.scene i { font-style: normal; display: grid; place-items: center; padding: 8px 12px; border-radius: 10px; background: #252238; font-size: 12.5px; font-weight: 700; animation: monte .45s both; }
.scene .one { width: 78px; height: 78px; border-radius: 22px; background: #7b6ef6; color: #0b0a12; font-size: 18px; }
.scene .chef { background: #7b6ef6; color: #0b0a12; }
.equipe { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; }
.etage { display: flex; align-items: center; gap: 8px; width: 230px; padding: 7px 10px; border-radius: 9px; background: #1c1a2e; animation: monte .45s both; }
.etage small { flex: 1; color: #a9a6c6; font-size: 12px; }
.etage b { width: 26px; height: 20px; border-radius: 5px; background: #7b6ef6; opacity: .85; }
.scene em { font-style: normal; color: #a79efa; font-size: 12.5px; }
@keyframes monte { from { opacity: 0; transform: translateY(12px); } }
@media (prefers-reduced-motion: reduce) { .curseur { transition: none; } .scene i, .etage { animation: none; } }
</style>
