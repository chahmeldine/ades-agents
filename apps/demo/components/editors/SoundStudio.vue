<script setup lang="ts">
// Le studio son : plusieurs pistes, une sélection à la souris, couper, coller, fondus, mélange, micro.
// Les fichiers d'origine ne sont jamais réécrits : on n'enregistre que la façon de les assembler (« .montage.json »).
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowReactive, watch } from "vue";
import Ico from "./Ico.vue";
import Slide from "./Slide.vue";
import { drag, useProject } from "./project";
import { french } from "../../proto/lang";
import { level, loudest, Mixer, reach, record, type Heard } from "./sound";
import { changeRange, clamp, clock, copyRange, end, insert, keepRange, lasting, open, removeRange, reverseRange, SOUND, span, split, step, uid, VIDEO, type Sound, type SoundTrack } from "./timeline";

const props = defineProps<{ text: string; path: string; ws: any; flush: () => Promise<void> }>();
const emit = defineEmits<{ change: [content: string] }>();
const ws = props.ws, HEAD = 168, TALL = 132;
const { spec, set, commit, undo, redo, canUndo, canRedo } = useProject((t) => emit("change", t));
const mixer = new Mixer(), sounds = shallowReactive(new Map<string, Heard>());
const note = ref("Ouverture…"), broken = ref(false), busy = ref(false);

const files = computed(() => ws.entries.filter((e: any) => !e.folder && (SOUND.test(e.path) || VIDEO.test(e.path))).map((e: any) => e.path));
const address = (file: string) => `${ws.raw(file)}&v=${ws.entries.find((e: any) => e.path === file)?.at ?? 0}`;
async function hear(file: string) {
  if (sounds.has(file)) return sounds.get(file)!;
  const h = await mixer.load(address(file));
  if (h) sounds.set(file, h);
  return h;
}

// ——— Le temps, le zoom et la sélection.
const box = ref<HTMLElement | null>(null), width = ref(600), left = ref(0), px = ref(40), at = ref(0);
const a = ref(0), b = ref(0), first = ref(0), last = ref(0), snap = ref(false), playing = ref(false), level2 = ref([0, 0]);
const tracks = computed(() => spec.value.tracks), total = computed(() => lasting(tracks.value));
const picked = computed(() => b.value - a.value > 0.005);
const view = computed(() => Math.max(100, width.value - HEAD)), long = computed(() => Math.max(view.value, (total.value + 5) * px.value));
const gap = computed(() => step(px.value));
const ticks = computed(() => { const out: number[] = []; for (let t = Math.floor(left.value / px.value / gap.value) * gap.value; t <= (left.value + view.value) / px.value; t += gap.value) out.push(t); return out; });
const grid = (t: number) => Math.max(0, snap.value ? Math.round(t / (gap.value / 5)) * (gap.value / 5) : t);
const chosen = (i: number) => i >= first.value && i <= last.value;
function zoom(k: number, around = at.value) {
  const shown = around * px.value - left.value;
  px.value = clamp(px.value * k, 1, 4000);
  nextTick(() => box.value?.scrollTo({ left: around * px.value - (shown > 0 && shown < view.value ? shown : view.value / 2) }));
}
function frame(from: number, to: number) { px.value = clamp((view.value - 20) / Math.max(0.05, to - from), 1, 4000); nextTick(() => box.value?.scrollTo({ left: from * px.value - 10 })); }
const wheel = (e: WheelEvent) => { if (!e.ctrlKey && !e.altKey) return; e.preventDefault(); const r = box.value!.getBoundingClientRect(); zoom(e.deltaY < 0 ? 1.25 : 0.8, (e.clientX - r.left - HEAD + left.value) / px.value); };

/** Glisser sur une piste sélectionne ; glisser la barre d'un morceau le déplace. */
function press(e: PointerEvent, i: number) {
  if (e.button) return;
  const r = box.value!.getBoundingClientRect(), t = clamp((e.clientX - r.left - HEAD + left.value) / px.value, 0, 1e6), y = (e.target as HTMLElement).closest("canvas") ? e.offsetY : 99;
  if (e.shiftKey) { a.value = grid(Math.min(a.value, t)); b.value = grid(Math.max(at.value, t)); return; }
  const clip = y < 18 ? tracks.value[i]!.clips.find((c) => t >= c.at && t <= end(c)) : undefined;
  first.value = last.value = i;
  if (clip) {
    const from = clip.at;
    a.value = clip.at; b.value = end(clip);
    drag(e, (dx, _, m) => {
      const row = clamp(Math.floor((m.clientY - r.top + box.value!.scrollTop - 26) / TALL), 0, tracks.value.length - 1), now = tracks.value.findIndex((k) => k.clips.includes(clip));
      clip.at = near(grid(from + dx / px.value), clip);
      if (row !== now && now >= 0) { tracks.value[now]!.clips = tracks.value[now]!.clips.filter((c) => c !== clip); tracks.value[row]!.clips.push(clip); first.value = last.value = row; }
      a.value = clip.at; b.value = end(clip);
    }, () => changed());
    return;
  }
  const start = grid(t);
  a.value = b.value = start;
  seek(start);
  drag(e, (dx, _, m) => {
    const t2 = grid(start + dx / px.value), row = clamp(Math.floor((m.clientY - r.top + box.value!.scrollTop - 26) / TALL), 0, tracks.value.length - 1);
    a.value = Math.max(0, Math.min(start, t2)); b.value = Math.max(start, t2);
    first.value = Math.min(i, row); last.value = Math.max(i, row);
  }, () => seek(a.value));
}
/** Double-clic : tout le morceau est sélectionné. */
function whole(i: number) { const c = tracks.value[i]!.clips.find((k) => at.value >= k.at && at.value <= end(k)); if (c) { a.value = c.at; b.value = end(c); } }
/** Un morceau déplacé se colle au bord de son voisin. */
function near(t: number, clip: Sound) {
  const near = [0, ...tracks.value.flatMap((k) => k.clips.filter((c) => c !== clip).flatMap((c) => [c.at, end(c)]))];
  const n = span(clip), hit = near.flatMap((x) => [x, x - n]).find((x) => x >= 0 && Math.abs(x - t) * px.value < 7);
  return hit ?? t;
}

// ——— Lecture.
let raf = 0;
async function play() {
  if (playing.value) return pause();
  const from = picked.value ? a.value : at.value >= total.value - 0.01 ? 0 : at.value;
  playing.value = true;
  await mixer.play(tracks.value, sounds, from);
  tick();
}
function tick() {
  cancelAnimationFrame(raf);
  if (!playing.value) return;
  at.value = Math.max(0, mixer.time);
  level2.value = mixer.levels();
  const stop = picked.value && at.value < b.value + 0.1 ? b.value : total.value, x = at.value * px.value;
  if (!stopper && at.value >= stop) return halt(picked.value ? a.value : 0);
  if (x < left.value || x > left.value + view.value - 20) box.value?.scrollTo({ left: x - 20 });
  raf = requestAnimationFrame(tick);
}
function pause() { playing.value = false; mixer.stop(); level2.value = [0, 0]; }
function halt(to = 0) { pause(); at.value = to; }
function seek(t: number) { const on = playing.value; if (on) pause(); at.value = t; if (on) void play(); }
/** Après une modification : on l'enregistre, et la lecture en cours la prend en compte. */
function changed() { if (commit() && playing.value) void mixer.play(tracks.value, sounds, at.value); }

// ——— Retouches. Sans sélection, elles portent sur les pistes choisies en entier.
let held: { rows: Sound[][]; length: number } | null = null;
const holding = ref(false);
function edit(f: (c: Sound[], from: number, to: number) => Sound[]) {
  const [from, to] = picked.value ? [a.value, b.value] : [0, total.value];
  if (to > from) tracks.value.forEach((t, i) => { if (chosen(i)) t.clips = f(t.clips, from, to); });
  changed();
}
function copy() { held = { rows: tracks.value.filter((_, i) => chosen(i)).map((t) => copyRange(t.clips, a.value, b.value)), length: b.value - a.value }; holding.value = true; }
function remove() { edit((c, x, y) => removeRange(c, x, y, true)); at.value = b.value = a.value; }
function cut() { copy(); remove(); }
function paste() {
  if (!held) return;
  const t = picked.value ? a.value : at.value;
  held.rows.forEach((r, k) => { const i = first.value + k; if (!tracks.value[i]) addTrack(false); tracks.value[i]!.clips = insert(tracks.value[i]!.clips, t, r, held!.length); });
  a.value = t; b.value = t + held.length;
  changed();
}
const splitHere = () => { tracks.value.forEach((t, i) => { if (chosen(i)) t.clips = split(t.clips, at.value); }); changed(); };
/** Un fondu sur la sélection ; sans sélection, une seconde au début ou à la fin. */
const fade = (side: "fadeIn" | "fadeOut") => edit((c, x, y) => {
  const all = changeRange(c, x, y, (k) => ({ ...k })), inside = all.filter((k) => k.at >= x - 0.001 && end(k) <= y + 0.001).sort((m, n) => m.at - n.at), k = side === "fadeIn" ? inside[0] : inside.at(-1);
  if (k) k[side] = picked.value ? span(k) : Math.min(1, span(k));
  return all;
});
const normal = () => edit((c, x, y) => changeRange(c, x, y, (k) => { const h = sounds.get(k.file), top = h ? loudest(k, h) : 0; return top > 0.0001 ? { ...k, volume: Math.min(8, 0.98 / top) } : k; }));
const gain = ref(3);
const amplify = (db: number) => edit((c, x, y) => changeRange(c, x, y, (k) => ({ ...k, volume: clamp((k.volume ?? 1) * 10 ** (db / 20), 0.001, 8) })));
const EFFECTS: [string, () => void][] = [["Fondu d'entrée", () => fade("fadeIn")], ["Fondu de sortie", () => fade("fadeOut")], ["Normaliser", normal], ["Inverser", () => edit(reverseRange)], ["Silence", () => edit((c, x, y) => removeRange(c, x, y, false))], ["Retirer les fondus", () => edit((c, x, y) => changeRange(c, x, y, (k) => ({ ...k, fadeIn: 0, fadeOut: 0 })))]];
const menu = ref("");

// ——— Pistes, repères, micro.
function addTrack(save = true) { spec.value.tracks.push({ id: uid(), name: `Piste ${tracks.value.length + 1}`, clips: [] }); first.value = last.value = tracks.value.length - 1; if (save) changed(); }
function dropTrack(i: number) { spec.value.tracks.splice(i, 1); first.value = last.value = clamp(i, 0, Math.max(0, tracks.value.length - 1)); changed(); }
async function place(file: string, when?: number) {
  const h = await hear(file);
  if (!h) { note.value = `« ${file} » n'a pas de son lisible ici.`; return; }
  let t: SoundTrack | undefined = tracks.value[first.value];
  if (!t || t.clips.length) { addTrack(false); t = tracks.value.at(-1)!; }
  t.clips.push({ id: uid(), file, at: when ?? (picked.value ? a.value : at.value), from: 0, to: h.buffer.duration });
  note.value = "";
  changed();
}
const importSounds = () => ws.pickFiles(async (list: File[]) => { for (const f of await ws.upload(list)) await place(f, 0); });
function mark() { (spec.value.labels ??= []).push({ id: uid(), at: picked.value ? a.value : at.value, text: `Repère ${(spec.value.labels?.length ?? 0) + 1}` }); changed(); }
let stopper: null | (() => Promise<File>) = null;
const taping = ref(false);
async function tape() {
  if (stopper) {
    const stop = stopper, from = tapeAt;
    stopper = null; taping.value = false;
    pause();
    try { const added = await ws.upload([await stop()]); if (added[0]) await place(added[0], from); } catch { note.value = "L'enregistrement n'a pas pu être lu."; }
    return;
  }
  try { stopper = await record(mixer.ctx); } catch { note.value = "Autorise le micro pour enregistrer."; return; }
  taping.value = true;
  tapeAt = at.value;
  a.value = b.value = at.value;
  if (!playing.value) { playing.value = true; await mixer.play(tracks.value, sounds, at.value); tick(); }
}
let tapeAt = 0;

async function render() {
  busy.value = true;
  note.value = "Fabrication du son…";
  try {
    await props.flush();
    const r = await $fetch<any>("/api/ui/media/montage", { method: "POST", body: { project: ws.project, space: ws.space, path: props.path } });
    await ws.refresh();
    note.value = `« ${r.path} » est prêt.`;
  } catch (e: any) { note.value = e?.data?.message || "Le son n'a pas pu être fabriqué."; } finally { busy.value = false; }
}

// ——— Dessin : seul ce qui est visible est dessiné.
const sheets = new Map<number, HTMLCanvasElement>();
const hold = (i: number) => (el: any) => { if (el) sheets.set(i, el); else sheets.delete(i); };
function draw() {
  const dpr = devicePixelRatio || 1, w = view.value, h = TALL - 2;
  tracks.value.forEach((t, i) => {
    const el = sheets.get(i), g = el?.getContext("2d");
    if (!el || !g) return;
    if (el.width !== Math.round(w * dpr)) { el.width = Math.round(w * dpr); el.height = Math.round(h * dpr); }
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    g.fillStyle = "#0E0D17"; g.fillRect(0, 0, w, h);
    if (chosen(i) && picked.value) { g.fillStyle = "rgba(123,110,246,.18)"; g.fillRect(a.value * px.value - left.value, 0, (b.value - a.value) * px.value, h); }
    for (const c of t.clips) {
      const x0 = c.at * px.value - left.value, x1 = x0 + span(c) * px.value;
      if (x1 < 0 || x0 > w) continue;
      g.fillStyle = "#1A1830"; g.fillRect(x0, 0, x1 - x0, h);
      g.fillStyle = chosen(i) ? "#3A3468" : "#2A2646"; g.fillRect(x0, 0, x1 - x0, 18);
      g.save(); g.beginPath(); g.rect(x0, 0, x1 - x0 - 4, 18); g.clip();
      g.fillStyle = "#E8E6F5"; g.font = "11px DM Sans, sans-serif"; g.fillText(c.file.split("/").pop()! + (c.reverse ? " (inversé)" : ""), Math.max(x0, 0) + 6, 13);
      g.restore();
      const s = sounds.get(c.file);
      if (!s) continue;
      const n = Math.min(2, s.packs.length), rate = s.buffer.sampleRate, room = (h - 18) / n;
      for (let k = 0; k < n; k++) {
        const data = s.buffer.getChannelData(k), mid = 18 + room * (k + 0.5), half = room / 2 - 3;
        g.fillStyle = "#2A2740"; g.fillRect(Math.max(0, x0), mid, Math.min(w, x1) - Math.max(0, x0), 1);
        for (let x = Math.max(0, Math.floor(x0)); x < Math.min(w, x1); x++) {
          const t0 = (x - x0) / px.value, sec = c.reverse ? c.to - t0 - 1 / px.value : c.from + t0, loud = level(c, t0) * (t.volume ?? 1);
          const [lo, hi] = reach(data, s.packs[k]!, sec * rate, (sec + 1 / px.value) * rate + 1), T = t0 + c.at;
          g.fillStyle = t.mute ? "#4B4766" : picked.value && chosen(i) && T >= a.value && T <= b.value ? "#D9D5FF" : "#8F84F8";
          const up = Math.min(1, hi * loud) * half, down = Math.min(1, -lo * loud) * half;
          g.fillRect(x, mid - up, 1, Math.max(1, up + down));
        }
      }
      g.strokeStyle = "#4D4589"; g.strokeRect(x0 + 0.5, 0.5, x1 - x0 - 1, h - 1);
    }
  });
}
let asked = 0;
watch([spec, px, left, width, a, b, first, last, () => sounds.size], () => { cancelAnimationFrame(asked); asked = requestAnimationFrame(draw); }, { deep: true, flush: "post" });

function keys(e: KeyboardEvent) {
  if ((e.target as HTMLElement).closest("input, select, textarea")) return;
  const k = e.key.toLowerCase(), c = e.ctrlKey || e.metaKey;
  const act: Record<string, () => void> = c ? { c: copy, x: cut, v: paste, z: e.shiftKey ? redo : undo, y: redo, a: () => { a.value = 0; b.value = total.value; first.value = 0; last.value = tracks.value.length - 1; } } : { " ": play, delete: remove, backspace: remove, s: splitHere, m: mark, home: () => seek(0), end: () => seek(total.value) };
  if (!act[k] || (["c", "x", "delete", "backspace"].includes(k) && !picked.value && (c || k.length > 1))) return;
  e.preventDefault();
  act[k]!();
}
let eye: ResizeObserver | null = null;
onMounted(async () => {
  let raw: any;
  try { raw = JSON.parse(props.text); } catch { broken.value = true; note.value = ""; return; }
  const used: string[] = [...new Set<string>([...(raw.clips ?? []).map((c: any) => c.file), ...(raw.tracks ?? []).flatMap((t: any) => (t.clips ?? []).map((c: any) => c.file)), ...(raw.music?.file ? [raw.music.file] : [])])];
  const heard = await Promise.all(used.map(async (f) => [f, await hear(f)] as const));
  set(open(raw, (f) => sounds.get(f)?.buffer.duration ?? 0, true));
  const lost = heard.filter(([, h]) => !h).map(([f]) => f);
  note.value = lost.length ? `Introuvable ou illisible : ${lost.join(", ")}` : "";
  await nextTick();
  eye = new ResizeObserver(() => { width.value = box.value?.clientWidth ?? 600; });
  if (box.value) { eye.observe(box.value); width.value = box.value.clientWidth; }
  if (total.value) frame(0, total.value);
});
onBeforeUnmount(() => { eye?.disconnect(); cancelAnimationFrame(raf); playing.value = false; void stopper?.().catch(() => {}); mixer.close(); });
const percent = (v: number) => `${Math.round(v * 100)} %`;
</script>

<template>
  <div class="studio" tabindex="0" @keydown="keys" @click="menu = ''">
    <p v-if="broken" class="dim">Ce montage est illisible : ouvre-le comme texte ou demande à un agent de le corriger.</p>
    <template v-else>
      <div class="tools" role="toolbar" aria-label="Lecture et retouches">
        <div class="set big">
          <button type="button" title="Lire ou mettre en pause (espace)" :aria-pressed="playing" @click="play"><Ico :name="playing ? 'pause' : 'play'" /></button>
          <button type="button" title="Arrêter" @click="halt()"><Ico name="stop" fill /></button>
          <button type="button" title="Aller au début" @click="seek(0)"><Ico name="start" /></button>
          <button type="button" title="Aller à la fin" @click="seek(total)"><Ico name="end" /></button>
          <button type="button" :class="{ tape: taping }" :title="taping ? 'Terminer l\'enregistrement' : 'Enregistrer au micro'" :aria-pressed="taping" @click="tape"><Ico name="mic" /></button>
        </div>
        <div class="set">
          <button type="button" title="Annuler" :disabled="!canUndo" @click="undo"><Ico name="undo" /></button>
          <button type="button" title="Rétablir" :disabled="!canRedo" @click="redo"><Ico name="redo" /></button>
        </div>
        <div class="set">
          <button type="button" title="Couper" :disabled="!picked" @click="cut"><Ico name="cut" /></button>
          <button type="button" title="Copier" :disabled="!picked" @click="copy"><Ico name="copy" /></button>
          <button type="button" title="Coller" :disabled="!holding" @click="paste"><Ico name="paste" /></button>
          <button type="button" title="Supprimer" :disabled="!picked" @click="remove"><Ico name="trash" /></button>
          <button type="button" title="Garder seulement la sélection" :disabled="!picked" @click="edit(keepRange)"><Ico name="trim" /></button>
          <button type="button" title="Mettre en silence" :disabled="!picked" @click="edit((c, x, y) => removeRange(c, x, y, false))"><Ico name="hush" /></button>
          <button type="button" title="Séparer ici (S)" @click="splitHere"><Ico name="split" /></button>
        </div>
        <div class="set">
          <button type="button" title="Zoomer" @click="zoom(1.5)"><Ico name="plus" /></button>
          <button type="button" title="Dézoomer" @click="zoom(1 / 1.5)"><Ico name="minus" /></button>
          <button type="button" title="Zoomer sur la sélection" :disabled="!picked" @click="frame(a, b)"><Ico name="zoomsel" /></button>
          <button type="button" title="Tout voir" @click="frame(0, total || 10)"><Ico name="fit" /></button>
        </div>
        <div class="set pop"><button type="button" class="wordy" :aria-expanded="menu === 'fx'" @click.stop="menu = menu === 'fx' ? '' : 'fx'">Effets</button>
          <div v-if="menu === 'fx'" class="menu" @click.stop>
            <div class="amp"><span>Volume</span><Slide :value="gain" :origin="0" @input="gain = +($event.target as HTMLInputElement).value" min="-24" max="24" step="1" aria-label="Décibels" /><b>{{ gain > 0 ? "+" : "" }}{{ gain }} dB</b><button type="button" @click="amplify(gain); menu = ''">Appliquer</button></div>
            <button v-for="[name, run] in EFFECTS" :key="name" type="button" @click="run(); menu = ''">{{ name }}</button>
          </div>
        </div>
        <div class="set pop"><button type="button" class="wordy" :aria-expanded="menu === 'add'" @click.stop="menu = menu === 'add' ? '' : 'add'">Ajouter</button>
          <div v-if="menu === 'add'" class="menu"><button type="button" @click="importSounds">Un son de l'ordinateur</button><button type="button" @click="addTrack()">Une piste vide</button><button type="button" @click="mark">Un repère (M)</button><hr v-if="files.length" /><button v-for="f in files" :key="f" type="button" @click="place(f)">{{ f }}</button></div>
        </div>
        <div class="meter" role="img" aria-label="Niveau sonore"><i v-for="(v, k) in level2" :key="k"><em :style="{ width: `${v * 100}%` }"></em></i><span>-48</span><span>-24</span><span>-12</span><span>0</span></div>
        <button type="button" class="main" :disabled="busy || !total" @click="render">Exporter</button>
      </div>

      <div ref="box" class="box" @scroll="left = box!.scrollLeft" @wheel="wheel">
        <div class="all" :style="{ width: `${long + HEAD}px` }">
          <div class="ruler"><div class="corner"></div>
            <div class="rule" @pointerdown="(e) => { const go = (x: number) => seek(Math.max(0, (x - box!.getBoundingClientRect().left - HEAD + left) / px)); go(e.clientX); drag(e, (_x, _y, m) => go(m.clientX)); }">
              <span v-for="t in ticks" :key="t" :style="{ left: `${t * px}px` }">{{ clock(t, gap < 1 ? 2 : 0) }}</span><b v-if="picked" :style="{ left: `${a * px}px`, width: `${(b - a) * px}px` }"></b></div>
          </div>
          <div v-for="(t, i) in tracks" :key="t.id" :class="['track', { on: chosen(i) }]" :style="{ height: `${TALL}px` }">
            <div class="head" @click="first = last = i">
              <div class="name"><button type="button" title="Supprimer la piste" @click.stop="dropTrack(i)"><Ico name="close" /></button><input v-model="t.name" aria-label="Nom de la piste" @change="changed" /></div>
              <div class="duo"><button type="button" :aria-pressed="!!t.mute" @click="t.mute = !t.mute; changed()">Muet</button><button type="button" :aria-pressed="!!t.solo" @click="t.solo = !t.solo; changed()">Solo</button></div>
              <label>Volume<Slide :value="t.volume ?? 1" min="0" max="2" step="0.01" @input="t.volume = +($event.target as HTMLInputElement).value" @change="changed" @dblclick="t.volume = 1; changed()" /><b>{{ percent(t.volume ?? 1) }}</b></label>
              <label>G / D<Slide :value="t.pan ?? 0" :origin="0" min="-1" max="1" step="0.05" @input="t.pan = +($event.target as HTMLInputElement).value" @change="changed" @dblclick="t.pan = 0; changed()" /><b>{{ !t.pan ? "C" : t.pan < 0 ? `${french ? "G" : "L"} ${Math.round(-t.pan * 100)}` : `${french ? "D" : "R"} ${Math.round(t.pan * 100)}` }}</b></label>
            </div>
            <canvas :ref="hold(i)" :style="{ width: `${view}px`, height: `${TALL - 2}px`, left: `${HEAD}px` }" @pointerdown="press($event, i)" @dblclick="whole(i)"></canvas>
          </div>
          <div v-if="spec.labels?.length" class="marks"><div class="corner">Repères</div>
            <div v-for="(l, i) in spec.labels" :key="l.id" class="mark" :style="{ left: `${HEAD + l.at * px}px` }"><button type="button" title="Aller au repère" @click="seek(l.at)"><Ico name="label" /></button><input v-model="l.text" :size="Math.max(4, l.text.length)" aria-label="Nom du repère" @change="changed" /><button type="button" title="Supprimer le repère" @click="spec.labels!.splice(i, 1); changed()"><Ico name="close" /></button></div>
          </div>
          <div v-if="tracks.length || total" class="needle" :style="{ left: `${HEAD + at * px}px` }"></div>
        </div>
        <div v-if="!tracks.some((t) => t.clips.length) && !note" class="dim start"><p>Ajoute un son, ou enregistre ta voix.</p><button type="button" class="main" @click="importSounds">Importer un son</button><button type="button" @click="tape">{{ taping ? "Terminer" : "Enregistrer au micro" }}</button></div>
      </div>

      <div class="bottom">
        <label><input v-model="snap" type="checkbox" /> Aimanter à la règle</label>
        <span>Position <b>{{ clock(at, 3) }}</b></span>
        <span>Sélection <b>{{ clock(a, 3) }}</b> → <b>{{ clock(b, 3) }}</b></span>
        <span>Durée <b>{{ clock(total, 3) }}</b></span>
        <span role="status" class="say">{{ note }}</span>
      </div>
    </template>
  </div>
</template>

<style scoped>
.studio { flex: 1; min-height: 0; display: flex; flex-direction: column; color: #E8E6F5; font-size: 12.5px; outline: none; }
button, input { font: inherit; color: inherit; } button { border: 0; border-radius: 7px; background: #1C1A2E; padding: 7px 9px; cursor: pointer; display: inline-flex; align-items: center; justify-content: center; } button:hover:not(:disabled) { background: #2A2646; } button:disabled { opacity: .35; cursor: default; } button[aria-pressed="true"] { background: #7B6EF6; color: #0B0A12; }
button.main { background: #7B6EF6; color: #0B0A12; font-weight: 700; padding: 7px 14px; } input[type="checkbox"] { accent-color: #7B6EF6; }
.tools { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 8px 10px; background: #100F1A; border-bottom: 1px solid #1C1A2E; } .set { display: flex; gap: 3px; } .big button { padding: 10px 12px; } .wordy { padding: 7px 12px; }
.tape { background: #D9D5FF !important; color: #0B0A12; animation: beat 1s infinite alternate; } @keyframes beat { to { opacity: .55; } }
.pop { position: relative; } .menu { position: absolute; z-index: 20; top: calc(100% + 6px); left: 0; min-width: 240px; max-height: 300px; overflow: auto; display: flex; flex-direction: column; padding: 6px; border-radius: 10px; background: #1C1A2E; box-shadow: 0 10px 30px rgba(0,0,0,.5); } .menu button { justify-content: flex-start; text-align: left; background: transparent; } .menu hr { width: 100%; border: 0; border-top: 1px solid #2A2646; } .amp { display: flex; align-items: center; gap: 8px; padding: 4px 8px; } .amp b { width: 48px; } .amp button { background: #2F2B4D; } .amp input { width: 110px; }
.meter { flex: 1; min-width: 120px; max-width: 320px; display: flex; flex-wrap: wrap; justify-content: space-between; gap: 2px 0; font-size: 9px; color: #8C89A8; } .meter i { flex: 0 0 100%; height: 6px; border-radius: 3px; background: #1C1A2E; overflow: hidden; } .meter em { display: block; height: 100%; background: linear-gradient(90deg, #5A4FC4, #A79EFA 80%, #D9D5FF); } .tools > .main { margin-left: auto; }
.box { flex: 1; min-height: 0; overflow: auto; position: relative; background: #0B0A12; } .all { position: relative; min-height: 100%; }
.ruler, .marks { display: flex; height: 26px; position: sticky; top: 0; z-index: 6; background: #151423; } .marks { position: relative; z-index: 4; border-top: 1px solid #1C1A2E; } .corner { position: sticky; left: 0; z-index: 3; flex: none; width: 168px; box-sizing: border-box; background: #151423; display: flex; align-items: center; padding-left: 12px; color: #8C89A8; }
.rule { position: relative; flex: 1; cursor: pointer; } .rule span { position: absolute; bottom: 0; height: 12px; padding-left: 4px; border-left: 1px solid #4B4766; font: 10px/1 "DM Mono", monospace; color: #A9A6C6; white-space: nowrap; } .rule b { position: absolute; top: 0; height: 9px; background: rgba(123,110,246,.5); }
.track { display: flex; border-bottom: 2px solid #1C1A2E; } .head { position: sticky; left: 0; z-index: 3; flex: none; width: 168px; box-sizing: border-box; padding: 6px 8px; display: flex; flex-direction: column; gap: 5px; background: #151423; border-right: 1px solid #252238; } .on .head { background: #1F1C36; }
.track canvas { position: sticky; flex: none; touch-action: none; cursor: text; } .name { display: flex; gap: 4px; align-items: center; } .name input, .mark input { flex: 1; min-width: 0; border: 0; background: transparent; font-weight: 600; outline-offset: 2px; } .name button, .mark button { padding: 2px; background: transparent; }
.duo { display: flex; gap: 4px; } .duo button { flex: 1; padding: 3px; font-size: 11.5px; } .head label { display: grid; grid-template-columns: 42px 1fr 36px; align-items: center; gap: 4px; font-size: 10.5px; color: #A9A6C6; } .head label input { width: 100%; min-width: 0; } .head label b { text-align: right; font-weight: 500; }
.mark { position: absolute; top: 2px; display: flex; align-items: center; z-index: 2; background: #2F2B4D; border-radius: 6px; } .mark input { font-weight: 500; }
.needle { position: absolute; top: 0; bottom: 0; width: 1px; background: #fff; z-index: 2; pointer-events: none; }
.bottom { display: flex; flex-wrap: wrap; gap: 6px 18px; align-items: center; padding: 7px 12px; background: #100F1A; border-top: 1px solid #1C1A2E; color: #8C89A8; } .bottom b { font: 12.5px "DM Mono", monospace; color: #E8E6F5; } .bottom label { display: flex; gap: 6px; align-items: center; } .say { color: #D9D5FF; }
.dim { color: #A9A6C6; text-align: center; margin: auto; } .start { position: absolute; inset: 26px 0 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; pointer-events: none; } .start button { pointer-events: auto; } .start p { margin: 0; }
</style>
