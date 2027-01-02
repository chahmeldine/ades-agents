<script setup lang="ts">
// Le mode pilote : tu parles à l'agent, il pilote l'écran avec son pointeur. Une brume violette dit qu'il a la main.
// Un clic de ta part ou Échap l'arrête tout de suite ; ce qui part ou s'efface attend ton oui.
import { named } from "~/proto/lang";
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from "vue";
import { canHear, hear, hush, say, voiceNews, type Hearing } from "~/proto/mic";
import { currentModel } from "~/proto/models";
import { act, look, needsYes, siteNeedsYes, siteText, withSite, type Act, type Site, type Spot } from "~/proto/pilot";
import Ondes from "./Ondes.vue";

const props = defineProps<{ logic: any; ws: any; space: string }>();
const emit = defineEmits<{ close: [] }>();
const { logic, ws } = props;
// L'agent dont on a touché la tête garde la main, même si l'écran change.
const level = ws.chatSpace ? "three" : "two", home = { project: ws.project as string, space: ws.chatSpace as string };
const agent = level === "two" ? `TWO-${ws.names.project || ws.project}` : `THREE-${props.space || home.space}`;
const model = currentModel();

type Mode = "repos" | "ecoute" | "pense" | "agit" | "parle" | "accord";
const mode = ref<Mode>("repos"), heard = ref(""), told = ref(""), typed = ref(""), asking = ref(""), field = ref<HTMLInputElement>();
const cursor = ref({ x: innerWidth / 2, y: innerHeight / 2, press: false });
const said: { me: boolean; text: string }[] = [];
const line = computed(() => ({ repos: told.value || "Je suis Orphée. Écris ta demande, ou touche ma tête pour me parler.", ecoute: heard.value || "Je t'écoute…", pense: "Je regarde l'écran…", agit: told.value || "Je m'en occupe…", parle: told.value, accord: `Je peux ${asking.value} ?` })[mode.value]);

// La barre laisse voir ce que l'agent touche : elle passe en haut quand il travaille en bas.
const haut = computed(() => cursor.value.y > innerHeight - 260 && Math.abs(cursor.value.x - innerWidth / 2) < 340);

let run = 0, ear: Hearing | null = null, mission = "", done: string[] = [], alive = true, yes: ((ok: boolean) => void) | null = null, mic = false;
const level01 = ref(0);
const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));
const post = (url: string, body: object, keepalive = false) => $fetch<any>(url, { method: "POST", body, keepalive });

/** Écoute, puis agit, puis écoute encore. Après deux silences, l'agent se repose. */
async function listen() {
  const mine = ++run;
  for (let silent = 0; alive && mine === run && silent < 2;) {
    mode.value = "ecoute"; heard.value = "";
    let words = "";
    try { ear = await hear({ partial: (t) => (heard.value = t), level: (v) => (level01.value = v) }); if (mine !== run) { ear.stop(); return; } words = (await ear.text).trim(); }
    catch (e: any) { if (mine === run) { mic = false; told.value = e.message; mode.value = "repos"; } return; }
    finally { if (mine === run) ear = null; }
    if (mine !== run) return;
    if (!words) { silent++; continue; }
    silent = 0;
    if (/^(stop|arrête|arrête-toi|quitte|c'est bon|merci,? c'est tout)[.! ]*$/i.test(words)) return leave();
    await serve(words, mine);
  }
  if (alive && mine === run) { mode.value = "repos"; told.value = "Touche ma tête quand tu veux me parler."; }
}

/** Le dernier élément de site touché : une touche du clavier y va. */
let onSite: Spot | null = null;
const visible = (e?: HTMLElement) => { const b = e?.getBoundingClientRect(); if (!b || b.width < 20) return false; const top = document.elementFromPoint(b.left + b.width / 2, b.top + b.height / 2); return !!top && (e!.parentElement!.contains(top) || !!top.closest(".pilote")); };

/** Une demande : l'agent regarde, agit, regarde encore, jusqu'à ce que ce soit fait. */
async function serve(wish: string, mine: number) {
  said.push({ me: true, text: wish });
  mission = ""; done = []; onSite = null;
  for (let round = 0; round < 15 && mine === run; round++) {
    mode.value = "pense";
    const s = logic.state, strict = level === "three" ? ", nav" : "";
    if (level === "three" && (ws.project !== home.project || s.space !== home.space || s.page !== "space")) return finish("Je reste dans mon Space : pour le reste, demande à TWO.", mine);
    const mute = s.page === "vault" || (s.page === "project" && s.sub === "vault") || !!s.vm || !!document.querySelector("input[type=password]") || /(^|\/)\.env|\.(key|pem|p12|pfx)$/i.test(ws.open ?? "");
    const { targets, screen, page } = look(`${named(`aside[aria-label='Chat avec ${level === "two" ? "TWO" : "THREE"}']`)}${strict}`, mute);
    // Le widget Navigateur : ce que le vrai navigateur affiche se pilote comme le reste.
    await ws.drive?.(true);
    const site: Site | null = ws.site ?? null, seen = site && !mute && visible(site.box()) ? await site.look() : null;
    if (mine !== run) return;
    const spots = seen ? withSite(screen, seen.items) : new Map<number, Spot>();
    let r: any;
    try {
      r = await post("/api/ui/pilot", { ...model, project: home.project, space: level === "three" ? home.space : "", level, agent, mission: mission || undefined, said: said.slice(-12).map((m) => ({ ...m, text: m.text.slice(0, 4000) })), place: [s.page, ws.names.project, s.page === "space" ? ws.type : "", ws.open].filter(Boolean).join(" · ").slice(0, 290), page: page + (seen ? siteText(seen) : ""), screen, done: done.slice(-100) });
    } catch (e: any) { mission = ""; return finish(e?.data?.message ?? "Je n'arrive pas à réfléchir : le modèle ne répond pas.", mine); }
    if (mine !== run) { void end(r.mission, true); return; }
    mission = r.end ? "" : r.mission;
    told.value = r.say;
    if (r.end) return finish(r.say || "C'est fait.", mine);
    const voice = mic && r.say ? say(r.say) : Promise.resolve();
    for (const a of r.act as Act[]) {
      const spot = a.n ? spots.get(a.n) : undefined, e = a.n ? targets.get(a.n) : undefined;
      if (a.n) onSite = spot ?? null;
      if (a.n && !spot && !e?.isConnected) { done.push("l'écran a changé avant la fin des gestes"); break; }
      mode.value = "agit";
      if (e) {
        e.scrollIntoView({ block: "nearest" });
        const b = e.getBoundingClientRect();
        cursor.value = { x: b.left + b.width / 2, y: b.top + b.height / 2, press: false };
      } else if (spot) { const at = await site!.show(spot); if (mine !== run) return; if (at) cursor.value = { ...at, press: false }; }
      if (a.n) {
        await pause(520);
        if (mine !== run) return;
      }
      const there = spot ?? (a.do === "key" ? onSite : null), why = there ? siteNeedsYes(a, there) : needsYes(a, e);
      if (why) {
        await voice;
        if (mine !== run) return;
        const ok = await agree(why, mine);
        if (mine !== run) return;
        if (!ok) { done.push(`la personne a refusé : ${why}`); break; }
        done.push(`la personne a accepté : ${why}`);
      }
      mode.value = "agit"; cursor.value.press = true;
      let did: string;
      try { did = there ? (a.do === "key" ? await site!.key(a.key ?? "") : `${there.kind} « ${there.label.slice(0, 60)} » : ${await site!.act(there.id, a)}`) : await act(a, e); }
      catch (err: any) { did = `le site n'a pas répondu : ${err?.data?.message ?? "erreur"}`; }
      done.push(did.slice(0, 300));
      await pause(160); cursor.value.press = false;
      await pause(260);
      if (mine !== run) return;
    }
    await nextTick(); await pause(450);
    await voice;
    if (mine !== run) return;
    if (r.last) { const id = mission; mission = ""; void end(id, false); said.push({ me: false, text: r.say }); return; }
  }
  if (mine === run) { void end(mission, false); mission = ""; await finish("Je m'arrête là : c'est trop long pour une seule demande. Dis-moi la suite.", mine); }
}
async function finish(text: string, mine: number) {
  said.push({ me: false, text });
  told.value = text; mode.value = "parle";
  if (mic) await say(text);
  if (mine === run && !mic) mode.value = "repos";
}
const end = (id: string, stopped: boolean) => id ? post("/api/ui/pilot/end", { project: home.project, mission: id, stopped, done: done.slice(-5) }, true).catch(() => null) : null;

/** Oui ou non : au bouton, ou à la voix. Sans réponse claire, c'est non. */
async function agree(what: string, mine: number) {
  asking.value = what; mode.value = "accord";
  const button = new Promise<boolean>((r) => (yes = r));
  const voice = async () => {
    if (!mic) return button;
    await say(`Je peux ${what} ?`);
    for (let i = 0; i < 2 && mine === run && yes; i++) {
      try {
        ear = await hear({ level: (v) => (level01.value = v) });
        const w = (await ear.text).trim();
        if (/^(oui|ok|d'accord|vas-y|je confirme)([ ,.!]|$)/i.test(w) && !/\b(pas|non|attends)\b/i.test(w)) return true;
        if (/^(non|stop|arrête|annule|attends)/i.test(w)) return false;
      } catch { return button; }
    }
    return button;
  };
  const ok = await Promise.race([button, voice()]);
  yes = null; asking.value = ""; ear?.stop(); ear = null; hush();
  return ok;
}

/** Tout s'arrête : la voix, l'écoute, le geste suivant. */
function halt() {
  run++; hush(); ear?.stop(); ear = null;
  yes?.(false); yes = null;
  if (mission) { void end(mission, true); mission = ""; }
}
function stop() { if (["pense", "agit", "accord", "parle"].includes(mode.value)) { halt(); mode.value = "repos"; told.value = "Je m'arrête. Dis-moi la suite quand tu veux."; } }
async function leave() { if (leaving) return; leaving = true; halt(); mode.value = "repos"; void ws.drive?.(false); await flyBack(); emit("close"); }

// La tête quitte la conversation, descend, et la pilule s'ouvre autour d'elle ; la croix la ramène à sa place.
const face = ref<HTMLElement>(), open = ref(false), calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
let leaving = false;
const seat = () => [...document.querySelectorAll<HTMLElement>(named(`button[aria-label^="Parler à ${level.toUpperCase()}"]`))].find((e) => e.getBoundingClientRect().width > 0);
/** Le trajet, en courbe, entre la place de la tête et le bas de l'écran. */
async function fly(back: boolean) {
  const e = face.value!, from = seat()?.getBoundingClientRect(), to = e.getBoundingClientRect();
  if (calm || document.hidden) return;
  if (!from || from.top > innerHeight || from.left > innerWidth) { await settled(e.animate([{ opacity: back ? 1 : 0 }, { opacity: back ? 0 : 1 }], { duration: 220, fill: back ? "forwards" : "none" })); return; }
  const x = from.left + from.width / 2 - to.left - to.width / 2, y = from.top + from.height / 2 - to.top - to.height / 2, size = from.width / to.width;
  // Le point de contrôle est sous la place de départ : elle tombe d'abord, puis glisse vers le centre.
  const steps = Array.from({ length: 25 }, (_, i) => { const t = i / 24, s = 1 - t, px = s * s * x + 2 * s * t * x * .92, py = s * s * y + 2 * s * t * y * .12; return { transform: `translate(${px}px, ${py}px) rotate(${Math.sin(t * Math.PI) * (x > 0 ? -16 : 16)}deg) scale(${size + (1 - size) * t + Math.sin(t * Math.PI) * .3})` }; });
  await settled(e.animate(back ? steps.reverse() : steps, { duration: back ? 560 : 720, easing: "cubic-bezier(.45, 0, .2, 1)", fill: back ? "forwards" : "none" }));
  if (!back) e.animate([{ transform: "none" }, { transform: "translateY(3px) scale(1.14, .84)" }, { transform: "translateY(-3px) scale(.95, 1.07)" }, { transform: "none" }], { duration: 320, easing: "ease-out" });
}
const settled = (a: Animation) => Promise.race([a.finished.catch(() => {}), pause(1200)]);
const empty = (on: boolean) => { if (on) document.documentElement.dataset.parti = level; else delete document.documentElement.dataset.parti; };
async function flyBack() { open.value = false; if (!calm) await pause(190); await fly(true); empty(false); }
function head() { if (mode.value === "ecoute") { ear?.stop(); return; } halt(); void listen(); }
async function send() {
  const w = typed.value.trim(); if (!w) return;
  typed.value = ""; halt();
  const mine = run;
  await serve(w, mine);
  if (mine === run && mic) void listen(); else if (mine === run) mode.value = "repos";
}
// Tes gestes passent avant les siens.
const yours = (e: Event) => { if (e.isTrusted && !(e.target as HTMLElement).closest?.(".pilote")) stop(); };
const escape = (e: KeyboardEvent) => { if (e.isTrusted && e.key === "Escape") { e.stopPropagation(); mode.value === "repos" || mode.value === "ecoute" ? leave() : stop(); } };
onMounted(async () => {
  document.addEventListener("pointerdown", yours, true); window.addEventListener("keydown", escape, true); window.addEventListener("pagehide", halt);
  const ready = canHear(), landing = fly(false);
  empty(true);
  await landing; open.value = true;
  mic = await ready;
  if (!alive || leaving) return;
  if (mic) void listen(); else { told.value = "Je n'ai pas de micro ici : écris-moi ce que tu veux."; field.value?.focus(); }
});
onBeforeUnmount(() => { alive = false; halt(); empty(false); void ws.drive?.(false); document.removeEventListener("pointerdown", yours, true); window.removeEventListener("keydown", escape, true); window.removeEventListener("pagehide", halt); });
</script>
<template>
  <div class="pilote" :class="mode" role="dialog" :aria-label="`${agent} pilote l'écran`">
    <div class="brume" aria-hidden="true"><i /><i /><i /><i /></div>
    <div class="pointeur" :class="{ press: cursor.press }" :style="{ left: cursor.x + 'px', top: cursor.y + 'px' }" aria-hidden="true">
      <svg width="26" height="26" viewBox="0 0 24 24"><path d="M4 2l16 9-7 2-3 7z" fill="#7B6EF6" stroke="#fff" stroke-width="1.4" stroke-linejoin="round" /></svg>
      <span>{{ agent }}</span>
    </div>
    <section class="pilule" :class="{ haut, open }">
      <button ref="face" type="button" class="tete" :aria-label="mode === 'ecoute' ? 'J\'ai fini de parler' : 'Parler'" :title="mode === 'ecoute' ? 'J\'ai fini de parler' : 'Parler'" @click="head">
        <svg width="40" height="40" viewBox="0 0 28 28" aria-hidden="true"><rect x="3" y="3" width="22" height="22" rx="7" fill="#fff" /><template v-if="level === 'two'"><circle cx="10" cy="13.5" r="2.6" /><circle cx="18" cy="13.5" r="2.6" /></template><template v-else><circle cx="8.5" cy="13.5" r="2" /><circle cx="14" cy="13.5" r="2" /><circle cx="19.5" cy="13.5" r="2" /></template></svg>
      </button>
      <Ondes class="suite" :mode="mode === 'ecoute' || mode === 'accord' ? 'voix' : mode === 'parle' ? 'parle' : mode === 'pense' ? 'pense' : 'repos'" :level="level01" />
      <div class="mots suite">
        <p role="status" aria-live="polite">{{ line }}</p>
        <div v-if="mode === 'accord'" class="choix"><button type="button" class="plein" @click="yes?.(true)">Oui</button><button type="button" @click="yes?.(false)">Non</button></div>
        <form v-else @submit.prevent="send"><input ref="field" v-model="typed" :aria-label="`Écrire à ${agent}`" placeholder="Ou écris ici" /></form>
        <small v-if="voiceNews" role="status">{{ voiceNews }}</small>
      </div>
      <button type="button" class="fin suite" aria-label="Reprendre la main" title="Reprendre la main (Échap)" @click="leave">×</button>
    </section>
  </div>
</template>
<style scoped>
.pilote { position: fixed; inset: 0; z-index: 950; pointer-events: none; font: 15px/1.45 "DM Sans", sans-serif; color: #e8e6f5; }
.brume { position: absolute; inset: 0; overflow: hidden; box-shadow: inset 0 0 90px 18px rgba(123, 110, 246, .42), inset 0 0 0 2px rgba(123, 110, 246, .55); transition: opacity .5s; }
.brume i { position: absolute; width: 62vmax; height: 30vmax; border-radius: 50%; filter: blur(60px); background: radial-gradient(closest-side, rgba(123, 110, 246, .5), rgba(123, 110, 246, 0)); animation: derive 13s ease-in-out infinite alternate; }
.brume i:nth-child(1) { left: -18vmax; top: -20vmax; } .brume i:nth-child(2) { right: -20vmax; top: -18vmax; animation-delay: -4s; }
.brume i:nth-child(3) { left: -16vmax; bottom: -20vmax; animation-delay: -8s; } .brume i:nth-child(4) { right: -16vmax; bottom: -19vmax; animation-delay: -11s; }
.repos .brume { opacity: .55; } .ecoute .brume { animation: souffle 2.4s ease-in-out infinite; }
@keyframes derive { to { transform: translate(7vmax, 4vmax) scale(1.18); } }
@keyframes souffle { 50% { opacity: .6; } }
.pointeur { position: absolute; transition: left .5s cubic-bezier(.4, 0, .2, 1), top .5s cubic-bezier(.4, 0, .2, 1); filter: drop-shadow(0 2px 8px rgba(0, 0, 0, .5)); }
.pointeur svg { display: block; transition: transform .12s; } .pointeur.press svg { transform: scale(.75); }
.pointeur span { position: absolute; left: 18px; top: 22px; padding: 2px 7px; border-radius: 7px; background: #7b6ef6; color: #0b0a12; font-weight: 700; font-size: 11px; white-space: nowrap; }
.repos .pointeur, .ecoute .pointeur { opacity: .75; }
.pilule { position: absolute; left: 50%; bottom: 26px; transform: translateX(-50%); pointer-events: auto; box-sizing: border-box; width: min(520px, calc(100vw - 32px)); display: flex; align-items: center; gap: 12px; padding: 12px 14px; border-radius: 22px; }
.pilule::before { content: ""; position: absolute; inset: 0; z-index: -1; border-radius: inherit; background: #1c1a2e; box-shadow: 0 18px 50px rgba(0, 0, 0, .55); clip-path: inset(0 100% 0 0 round 22px); opacity: 0; transition: clip-path .34s cubic-bezier(.2, .8, .2, 1), opacity .2s; }
.pilule.open::before { clip-path: inset(-60px); opacity: 1; }
.suite { opacity: 0; transform: translateX(-10px); transition: opacity .18s, transform .3s cubic-bezier(.2, .8, .2, 1); } .open .suite { opacity: 1; transform: none; transition-delay: .1s; }
.pilule:not(.open) .suite { pointer-events: none; }
.tete ellipse, .tete circle { transform-box: fill-box; transform-origin: center; animation: clin 4.6s infinite; } @keyframes clin { 0%, 94%, 100% { transform: none; } 97% { transform: scaleY(.1); } }
small { display: block; margin-top: 6px; color: #a9a6c6; font-size: 12.5px; }
.pilule.haut { bottom: auto; top: 66px; }
.mots { flex: 1; min-width: 0; } p { margin: 0 0 6px; max-height: 88px; overflow: auto; overflow-wrap: anywhere; }
button { font: inherit; border: 0; cursor: pointer; border-radius: 10px; background: #252238; color: #e8e6f5; padding: 7px 16px; } .plein { background: #7b6ef6; color: #0b0a12; font-weight: 700; } .choix { display: flex; gap: 8px; }
.tete { flex: none; padding: 0; border-radius: 14px; background: transparent; line-height: 0; } .ecoute .tete { animation: halo 1.5s ease-out infinite; }
@keyframes halo { from { box-shadow: 0 0 0 0 rgba(123, 110, 246, .7); } to { box-shadow: 0 0 0 16px rgba(123, 110, 246, 0); } }
.fin { flex: none; align-self: flex-start; width: 30px; height: 30px; padding: 0; background: transparent; color: #a9a6c6; font-size: 20px; }
input { box-sizing: border-box; width: 100%; border: 0; border-radius: 9px; padding: 7px 11px; background: #0b0a12; color: inherit; font: inherit; font-size: 14px; }
button:focus-visible, input:focus-visible { outline: 2px solid #a79efa; outline-offset: 1px; }
@media (prefers-reduced-motion: reduce) { .brume, .brume i, .ecoute .tete, .tete circle { animation: none; } .pointeur { transition: none; } }
</style>
<style>
/* La place de la tête reste vide tant qu'elle est en bas. */
html[data-parti="two"] button:is([aria-label^="Parler à TWO"], [data-fr^="Parler à TWO"]) svg, html[data-parti="three"] button:is([aria-label^="Parler à THREE"], [data-fr^="Parler à THREE"]) svg { visibility: hidden; }
html[data-parti="two"] button:is([aria-label^="Parler à TWO"], [data-fr^="Parler à TWO"]), html[data-parti="three"] button:is([aria-label^="Parler à THREE"], [data-fr^="Parler à THREE"]) { box-shadow: inset 0 0 0 1.5px #3a3560; }
</style>
