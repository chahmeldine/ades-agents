<script setup lang="ts">
// Le studio vidéo, disposé comme CapCut : barre et médias à gauche, lecteur et timeline à droite, réglages sur le bord du lecteur.
// Le fichier « .montage.json » est le même que celui des agents ; l'export est fait par le moteur, avec les mêmes réglages.
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, shallowReactive, watch } from "vue";
import Ico from "./Ico.vue";
import Slide from "./Slide.vue";
import { drag, useProject } from "./project";
import { Mixer, reach, record, type Heard } from "./sound";
import { clamp, clock, colours, end, film, follow, length, LOOKS, MOVES, open, overlap, PICTURE, SOUND, span, split, splitShot, starts, step, uid, VIDEO, type Layer, type Shot, type Sound, place } from "./timeline";

const props = defineProps<{ text: string; path: string; ws: any; flush: () => Promise<void> }>();
const emit = defineEmits<{ change: [content: string] }>();
const ws = props.ws, HEAD = 52;
const { spec, set, commit, undo, redo, canUndo, canRedo } = useProject((t) => emit("change", t));
const mixer = new Mixer(), sounds = shallowReactive(new Map<string, Heard>());
const note = ref("Ouverture…"), broken = ref(false), busy = ref(false), ready = ref(false);
const name = (f = "") => f.split("/").pop()!;
const address = (file: string) => `${ws.raw(file)}&v=${ws.entries.find((e: any) => e.path === file)?.at ?? 0}`;

// ——— Médias : durée, taille et vignettes de chaque fichier.
type Media = { seconds: number; w: number; h: number; thumbs: string[] };
const media = reactive<Record<string, Media>>({}), asked = new Map<string, Promise<Media>>();
const files = computed<string[]>(() => ws.entries.filter((e: any) => !e.folder && (PICTURE.test(e.path) || VIDEO.test(e.path) || SOUND.test(e.path))).map((e: any) => e.path));
const visual = (f: string) => PICTURE.test(f) || VIDEO.test(f);
function know(file: string): Promise<Media> {
  let p = asked.get(file);
  if (!p) asked.set(file, (p = look(file).then((m) => (media[file] = m))));
  return p;
}
async function look(file: string): Promise<Media> {
  if (SOUND.test(file)) { const h = await hear(file); return { seconds: h?.buffer.duration ?? 0, w: 0, h: 0, thumbs: [] }; }
  if (PICTURE.test(file)) return new Promise((done) => { const i = new Image(); i.onload = () => done({ seconds: 3, w: i.naturalWidth, h: i.naturalHeight, thumbs: [address(file)] }); i.onerror = () => done({ seconds: 3, w: 16, h: 9, thumbs: [] }); i.src = address(file); });
  const v = document.createElement("video");
  v.muted = true; v.preload = "auto"; v.src = address(file);
  const wait = (event: string) => new Promise<boolean>((done) => { const t = setTimeout(() => done(false), 8000); v.addEventListener(event, () => { clearTimeout(t); done(true); }, { once: true }); v.addEventListener("error", () => { clearTimeout(t); done(false); }, { once: true }); });
  if (!(await wait("loadedmetadata"))) return { seconds: 0, w: 16, h: 9, thumbs: [] };
  const m: Media = { seconds: Number.isFinite(v.duration) ? v.duration : 0, w: v.videoWidth || 16, h: v.videoHeight || 9, thumbs: [] };
  // Les vignettes arrivent ensuite, une à une.
  void (async () => {
    const c = document.createElement("canvas"), n = clamp(Math.round(m.seconds), 1, 16);
    c.height = 68; c.width = Math.round((68 * m.w) / m.h);
    for (let i = 0; i < n; i++) { v.currentTime = ((i + 0.5) / n) * m.seconds; if (!(await wait("seeked"))) break; c.getContext("2d")!.drawImage(v, 0, 0, c.width, c.height); media[file]?.thumbs.push(c.toDataURL("image/jpeg", 0.6)); }
    v.removeAttribute("src"); v.load();
  })();
  return m;
}
async function hear(file: string) { const h = await mixer.load(address(file)); if (h) sounds.set(file, h); return h; }

// ——— La timeline.
const clips = computed(() => spec.value.clips), begin = computed(() => starts(clips.value)), total = computed(() => Math.max(film(clips.value), 0));
const t = ref(0), playing = ref(false), px = ref(60), snap = ref(true), lane = ref<HTMLElement | null>(null), left = ref(0), width = ref(700);
const pick = ref<{ kind: "clip" | "layer" | "sound"; id: number } | null>(null);
const clip = computed(() => (pick.value?.kind === "clip" ? clips.value.find((c) => c.id === pick.value!.id) : undefined));
const title = computed(() => (pick.value?.kind === "layer" ? spec.value.layers.find((c) => c.id === pick.value!.id) : undefined));
const sound = computed(() => (pick.value?.kind === "sound" ? spec.value.tracks.flatMap((k) => k.clips).find((c) => c.id === pick.value!.id) : undefined));
const row = computed(() => spec.value.tracks.find((k) => k.clips.includes(sound.value!)));
const select = (kind: "clip" | "layer" | "sound", id: number) => { pick.value = { kind, id }; };
const index = computed(() => clips.value.indexOf(clip.value!));
const here = computed(() => { const i = begin.value.findLastIndex((s) => t.value >= s - 0.0005); return Math.max(0, i); });
const gap = computed(() => step(px.value)), long = computed(() => Math.max(width.value - HEAD, (Math.max(total.value, ...spec.value.layers.map((l) => l.at + l.seconds), ...spec.value.tracks.flatMap((k) => k.clips.map(end))) + 4) * px.value));
const ticks = computed(() => { const out: number[] = []; for (let s = Math.floor(left.value / px.value / gap.value) * gap.value; s <= (left.value + width.value) / px.value; s += gap.value) out.push(s); return out; });
/** Les titres qui se chevauchent vont sur des lignes différentes. */
const rows = computed(() => { const out: Layer[][] = []; for (const l of [...spec.value.layers].sort((a, b) => a.at - b.at)) { const r = out.find((x) => x.at(-1)!.at + x.at(-1)!.seconds <= l.at + 0.001); if (r) r.push(l); else out.push([l]); } return out; });

/** Change les plans ; les titres posés dessus les suivent. */
function plans(next: Shot[]) { spec.value.layers = follow(spec.value.layers, clips.value, next); spec.value.clips = next; changed(); }
function changed() { commit(); if (t.value > total.value) t.value = total.value; if (playing.value) void go(t.value); }
function magnet(v: number, not?: number, size = 0) {
  if (!snap.value) return Math.max(0, v);
  const marks = [0, t.value, total.value, ...begin.value, ...spec.value.layers.filter((l) => l.id !== not).flatMap((l) => [l.at, l.at + l.seconds]), ...spec.value.tracks.flatMap((k) => k.clips.filter((c) => c.id !== not).flatMap((c) => [c.at, end(c)]))];
  return Math.max(0, marks.flatMap((m) => (size ? [m, m - size] : [m])).find((m) => Math.abs(m - v) * px.value < 7) ?? v);
}
const moving = ref<{ id: number; at: number } | null>(null);
/** Glisser un plan le pose où l'on veut : dans un vide, ou avant et après un autre plan. */
function dragClip(e: PointerEvent, c: Shot) {
  select("clip", c.id!);
  const before = clips.value.map((x) => ({ ...x })), titles = spec.value.layers.map((l) => ({ ...l })), i = clips.value.indexOf(c), from = begin.value[i]!;
  const grab = (e.clientX - lane.value!.getBoundingClientRect().left - HEAD + left.value) / px.value, marks = snap.value ? [0, t.value, ...spec.value.tracks.flatMap((k) => k.clips.flatMap((x) => [x.at, end(x)]))] : [];
  drag(e, (dx) => {
    const d = dx / px.value, at = Math.max(0, from + d);
    moving.value = { id: c.id!, at };
    spec.value.clips = place(before, i, at, grab + d, 40 / px.value, snap.value ? 8 / px.value : 0, marks);
    spec.value.layers = follow(titles, before, spec.value.clips);
  }, (moved) => { moving.value = null; if (moved) changed(); });
}
/** Tirer le bord d'un plan le raccourcit ou le rallonge. */
function trimClip(e: PointerEvent, c: Shot, side: "a" | "b") {
  select("clip", c.id!);
  const was = { ...c }, before = clips.value.map((x) => ({ ...x })), titles = spec.value.layers.map((l) => ({ ...l })), speed = c.speed || 1, max = media[c.file]?.seconds ?? 1e6;
  drag(e, (dx) => {
    const d = (dx / px.value) * speed;
    if (PICTURE.test(c.file)) c.seconds = clamp(was.seconds! + (side === "a" ? -d : d), 0.2, 600);
    else if (side === "a") c.from = clamp(was.from! + d, 0, was.to! - 0.1);
    else c.to = clamp(was.to! + d, was.from! + 0.1, max);
    spec.value.layers = follow(titles, before, clips.value);
  }, () => changed());
}
function dragLayer(e: PointerEvent, l: Layer, side: "" | "a" | "b") {
  select("layer", l.id!);
  const was = { ...l };
  drag(e, (dx) => {
    const d = dx / px.value;
    if (!side) l.at = magnet(was.at + d, l.id, l.seconds);
    else if (side === "b") l.seconds = Math.max(0.2, magnet(was.at + was.seconds + d, l.id) - l.at);
    else { l.at = clamp(magnet(was.at + d, l.id), 0, was.at + was.seconds - 0.2); l.seconds = was.at + was.seconds - l.at; }
  }, () => changed());
}
function dragSound(e: PointerEvent, c: Sound, side: "" | "a" | "b") {
  select("sound", c.id!);
  const was = { ...c }, max = media[c.file]?.seconds ?? c.to, rects = [...lane.value!.querySelectorAll<HTMLElement>("[data-track]")].map((x) => x.getBoundingClientRect());
  drag(e, (dx, _, m) => {
    const d = dx / px.value;
    if (side === "b") c.to = clamp(magnet(was.at + span(was) + d, c.id) - was.at + was.from, was.from + 0.1, max);
    else if (side === "a") { const k = clamp(magnet(was.at + d, c.id) - was.at, -Math.min(was.from, was.at), span(was) - 0.1); c.at = was.at + k; c.from = was.from + k; }
    else {
      c.at = magnet(was.at + d, c.id, span(c));
      const to = rects.findIndex((r) => m.clientY >= r.top && m.clientY < r.bottom), now = spec.value.tracks.findIndex((k) => k.clips.includes(c));
      if (to >= 0 && now >= 0 && to !== now) { spec.value.tracks[now]!.clips = spec.value.tracks[now]!.clips.filter((x) => x !== c); spec.value.tracks[to]!.clips.push(c); }
    }
  }, () => changed());
}

// ——— Ajouter.
async function add(file: string, when?: number) {
  const m = await know(file);
  if (!m.seconds) { note.value = `« ${name(file)} » ne se lit pas ici.`; return; }
  if (SOUND.test(file)) {
    const at = when ?? t.value, n = m.seconds;
    let k = spec.value.tracks.find((x) => x.clips.every((c) => end(c) <= at || c.at >= at + n));
    if (!k) { spec.value.tracks.push({ id: uid(), name: `Piste ${spec.value.tracks.length + 1}`, clips: [] }); k = spec.value.tracks.at(-1)!; }
    const c: Sound = { id: uid(), file, at, from: 0, to: n };
    k.clips.push(c);
    select("sound", c.id!);
    return changed();
  }
  if (!clips.value.length && m.h > m.w) spec.value.size = "1080x1920";
  const c: Shot = { id: uid(), file, ...(PICTURE.test(file) ? { seconds: 3 } : { from: 0, to: m.seconds }) };
  const all = [...clips.value, c];
  plans(when === undefined ? all : place(all, all.length - 1, when));
  select("clip", c.id!);
}
const bring = () => ws.pickFiles(async (list: File[]) => { for (const f of await ws.upload(list)) await add(f); });
function drop(e: DragEvent) { const f = e.dataTransfer?.getData("text/ades"); if (f) void add(f, Math.max(0, (e.clientX - lane.value!.getBoundingClientRect().left - HEAD + left.value) / px.value)); }
const TITLES: [string, Partial<Layer>][] = [["Titre", { size: 0.13, y: 0.5 }], ["Sous-titre", { size: 0.056, y: 0.87, box: true }], ["Citation", { size: 0.08, y: 0.5, font: "serif" }], ["Légende", { size: 0.04, x: 0.2, y: 0.92 }], ["Machine", { size: 0.06, y: 0.5, font: "monospace", box: true }], ["Violet", { size: 0.1, y: 0.5, color: "#A79EFA" }]];
function addLayer(l: Partial<Layer>) { const n: Layer = { id: uid(), at: t.value >= total.value ? 0 : t.value, seconds: 3, x: 0.5, y: 0.5, size: 0.1, ...(l.file ? {} : { color: "#ffffff" }), fade: 0.3, ...l }; spec.value.layers.push(n); select("layer", n.id!); changed(); }

// ——— Retoucher.
function cut() {
  if (sound.value && row.value) { row.value.clips = split(row.value.clips, t.value); return changed(); }
  if (title.value) { const l = title.value, x = t.value - l.at; if (x < 0.1 || x > l.seconds - 0.1) return; spec.value.layers.push({ ...l, id: uid(), at: t.value, seconds: l.seconds - x }); l.seconds = x; return changed(); }
  const i = here.value, before = clips.value, after = splitShot(before, i, t.value);
  if (after !== before) { spec.value.clips = after; changed(); }
}
/** Garde ce qui suit (ou ce qui précède) la tête de lecture dans le plan. */
function keep(side: "a" | "b") {
  const i = here.value, id = clips.value[i]?.id, after = splitShot(clips.value, i, t.value);
  if (after === clips.value) return;
  const next = after.filter((_, k) => k !== (side === "a" ? i : i + 1));
  if (side === "a") next[i] = { ...next[i]!, id };
  const at = begin.value[i]!;
  plans(next);
  if (side === "a") seek(at);
}
function erase() {
  if (clip.value) plans(clips.value.filter((c) => c !== clip.value));
  else if (title.value) { spec.value.layers = spec.value.layers.filter((l) => l !== title.value); changed(); }
  else if (sound.value && row.value) { const k = row.value; k.clips = k.clips.filter((c) => c !== sound.value); spec.value.tracks = spec.value.tracks.filter((x) => x.clips.length); changed(); }
  pick.value = null;
}
function twin() {
  if (clip.value) { const i = index.value, c = { ...clip.value, id: uid(), gap: undefined, transition: undefined }; plans([...clips.value.slice(0, i + 1), c, ...clips.value.slice(i + 1)]); select("clip", c.id); }
  else if (title.value) addLayer({ ...title.value, id: uid(), at: title.value.at + title.value.seconds });
  else if (sound.value && row.value) { const c = { ...sound.value, id: uid(), at: end(sound.value) }; row.value.clips.push(c); select("sound", c.id); changed(); }
}
const cover = (c: Shot) => { const m = media[c.file], [w, h] = size.value; if (m) { const k = (m.w / m.h) / (w / h); c.zoom = Math.max(k, 1 / k); c.x = c.y = 0; changed(); } };
const plain = (c: Shot) => { for (const k of ["zoom", "x", "y", "rotate", "flip"] as const) delete c[k]; changed(); };
const applyLook = (l: object) => { const c = clip.value ?? clips.value[here.value]; if (!c) return; for (const k of ["brightness", "contrast", "saturation", "warmth"] as const) delete c[k]; Object.assign(c, l); select("clip", c.id!); changed(); };
function applyMove(kind: string) {
  const c = clip.value && index.value > 0 ? clip.value : clips.value[Math.max(1, here.value)];
  if (!c) { note.value = "Une transition se place entre deux plans."; return; }
  const next = clips.value.map((x) => (x.id === c.id ? { ...x, gap: kind ? undefined : x.gap, transition: kind ? { type: kind, seconds: x.transition?.seconds ?? 0.6 } : undefined } : x));
  plans(next);
  select("clip", c.id!);
}
/** Le volume de ce qui est choisi, depuis la barre du lecteur. */
const loud = computed(() => sound.value ?? (clip.value && !PICTURE.test(clip.value.file) ? clip.value : undefined));
const level = computed(() => (clip.value?.mute ? 0 : loud.value?.volume ?? 1));
function setLevel(v: number) { if (clip.value) clip.value.mute = false; loud.value!.volume = v; }
function hush() { if (clip.value) clip.value.mute = level.value > 0; if (level.value > 0 && sound.value) sound.value.volume = 0; else if (!level.value) setLevel(loud.value!.volume || 1); changed(); }
/** La place de l'image dans le cadre, avant zoom : le reste est noir. */
const frame = (c: Shot) => { const m = media[c.file], k = m ? m.w / m.h / (size.value[0] / size.value[1]) : 1, w = Math.min(1, k) * 100, h = Math.min(1, 1 / k) * 100; return { width: `${w}%`, height: `${h}%`, left: `${(100 - w) / 2}%`, top: `${(100 - h) / 2}%` }; };
const isLook = (l: any) => { const c: any = clip.value ?? clips.value[here.value] ?? {}; return ["brightness", "contrast", "saturation"].every((k) => (c[k] ?? 1) === (l[k] ?? 1)) && (c.warmth ?? 0) === (l.warmth ?? 0); };

// ——— Le lecteur : chaque plan visible a son élément, calé sur l'horloge du son.
const size = computed(() => { const [w, h] = (spec.value.size ?? "1280x720").split("x").map(Number); return [w || 1280, h || 720] as const; });
const SIZES = [["1280x720", "16:9"], ["1920x1080", "16:9 HD"], ["1080x1920", "9:16"], ["1080x1080", "1:1"], ["1080x1350", "4:5"]];
const room = ref<HTMLElement | null>(null), space = reactive({ w: 400, h: 240 }), player = ref<HTMLElement | null>(null);
const stage = computed(() => { const [w, h] = size.value, k = Math.min(space.w / w, space.h / h); return { w: w * k, h: h * k }; });
const near = computed(() => clips.value.map((c, i) => ({ c, i, from: begin.value[i]!, to: begin.value[i]! + length(c) })).filter((x) => t.value >= x.from - 1.5 && t.value < x.to + 0.1));
const isOn = (x: { from: number; to: number }) => t.value >= x.from - 0.0005 && (t.value < x.to - 0.0005 || (t.value >= total.value - 0.001 && x.to >= total.value - 0.001));
function dress(x: { c: Shot; i: number; from: number; to: number }) {
  const on = isOn(x), s = t.value - x.from, over = overlap(clips.value, x.i), n = x.to - x.from, c = x.c, next = clips.value[x.i + 1], out = next ? overlap(clips.value, x.i + 1) : 0;
  const style: Record<string, any> = { visibility: on ? "visible" : "hidden", zIndex: x.i + 1, opacity: 1, background: "#000" };
  const a = c.fadeIn ?? c.fade ?? 0, b = c.fadeOut ?? c.fade ?? 0;
  const dark = Math.min(a ? clamp(s / a, 0, 1) : 1, b ? clamp((n - s) / b, 0, 1) : 1);
  if (over && s < over) { const p = clamp(s / over, 0, 1); ({ fade: () => (style.opacity = p), wipeleft: () => (style.clipPath = `inset(0 0 0 ${(1 - p) * 100}%)`), slideleft: () => (style.transform = `translateX(${(1 - p) * 100}%)`), circleopen: () => (style.clipPath = `circle(${p * 71}% at 50% 50%)`) } as Record<string, () => void>)[c.transition!.type]?.(); }
  if (out && next!.transition!.type === "slideleft" && n - s < out) style.transform = `translateX(${-(1 - (n - s) / out) * 100}%)`;
  return { style, dark };
}
const frameOf = (c: Shot) => ({ transform: `translate(${(c.x ?? 0) * 100}%, ${(c.y ?? 0) * 100}%) rotate(${c.rotate ?? 0}deg) scale(${c.zoom ?? 1})` });
const inner = (c: Shot) => ({ transform: c.flip ? "scaleX(-1)" : undefined, filter: `url(#look-${c.id})${c.blur ? ` blur(${(c.blur * stage.value.h) / 100}px)` : ""}` });
const shown = computed(() => spec.value.layers.filter((l) => t.value >= l.at - 0.0005 && t.value < l.at + l.seconds));
const veil = (l: Layer) => (l.fade ? clamp(Math.min((t.value - l.at) / l.fade, (l.at + l.seconds - t.value) / l.fade), playing.value ? 0 : 0.35, 1) : 1);
const write = (l: Layer) => ({ left: `${l.x * 100}%`, top: `${l.y * 100}%`, opacity: veil(l), ...(l.file ? { width: `${l.size * stage.value.w}px` } : { font: `700 ${l.size * stage.value.h}px/1.2 ${l.font || "sans-serif"}`, color: l.color || "#fff", background: l.box ? "rgba(0,0,0,.55)" : "none" }) });

const screens = new Map<number, HTMLVideoElement>(), plugs = new WeakMap<HTMLVideoElement, GainNode>();
const plug = (id: number) => (el: any) => {
  const old = screens.get(id);
  if (!el) { old?.pause(); if (old) plugs.get(old)?.disconnect(); screens.delete(id); return; }
  if (old === el) return;
  screens.set(id, el);
  const g = mixer.ctx.createGain();
  mixer.ctx.createMediaElementSource(el).connect(g).connect(mixer.master);
  plugs.set(el, g);
};
function sync() {
  for (const x of near.value) {
    const v = screens.get(x.c.id!);
    if (!v || !v.readyState) continue;
    const c = x.c, speed = c.speed || 1, on = isOn(x), s = clamp(t.value - x.from, 0, x.to - x.from), want = (c.from ?? 0) + s * speed, { dark } = dress(x), over = overlap(clips.value, x.i), out = overlap(clips.value, x.i + 1);
    v.playbackRate = speed;
    const g = plugs.get(v)!;
    g.gain.value = c.mute ? 0 : (c.volume ?? 1) * dark * (over && s < over ? s / over : 1) * (out && x.to - x.from - s < out ? (x.to - x.from - s) / out : 1);
    if (playing.value && on) { if (Math.abs(v.currentTime - want) > 0.25) v.currentTime = want; if (v.paused) void v.play().catch(() => {}); }
    else { if (!v.paused) v.pause(); if (Math.abs(v.currentTime - want) > 0.02 && !v.seeking) v.currentTime = want; }
  }
}
let raf = 0, stopper: null | (() => Promise<File>) = null, tapeAt = 0;
const taping = ref(false);
async function go(from: number) { playing.value = true; await mixer.play(spec.value.tracks, sounds, from); tick(); }
function tick() {
  cancelAnimationFrame(raf);
  if (!playing.value) return;
  t.value = clamp(mixer.time, 0, total.value);
  if (t.value >= total.value - 0.001) { if (stopper) void tape(); else pause(); return; }
  const x = t.value * px.value;
  if (lane.value && (x < left.value || x > left.value + width.value - HEAD - 30)) lane.value.scrollTo({ left: x - 20 });
  raf = requestAnimationFrame(tick);
}
function pause() { playing.value = false; mixer.stop(); void nextTick(sync); }
function play() { if (!total.value) return; if (playing.value) pause(); else void go(t.value >= total.value - 0.02 ? 0 : t.value); }
function seek(v: number) { t.value = clamp(v, 0, total.value); if (playing.value) void go(t.value); }
watch([t, playing, near, spec], sync, { flush: "post", deep: true });
const scrub = (e: PointerEvent) => { const at = (x: number) => seek((x - lane.value!.getBoundingClientRect().left - HEAD + left.value) / px.value); at(e.clientX); drag(e, (_x, _y, m) => at(m.clientX)); };
function zoom(v: number) { const shownAt = t.value * px.value - left.value; px.value = clamp(v, 2, 600); void nextTick(() => lane.value?.scrollTo({ left: t.value * px.value - clamp(shownAt, 0, width.value - HEAD) })); }
const fit = () => { px.value = clamp((width.value - HEAD - 30) / Math.max(1, total.value), 2, 600); lane.value?.scrollTo({ left: 0 }); };
const wheel = (e: WheelEvent) => { if (!e.ctrlKey && !e.altKey) return; e.preventDefault(); zoom(px.value * (e.deltaY < 0 ? 1.2 : 1 / 1.2)); };

/** Dans le lecteur, glisser déplace ; la poignée change la taille. */
function dragOnStage(e: PointerEvent, what: Shot | Layer) {
  const x = what.x ?? 0, y = what.y ?? 0;
  drag(e, (dx, dy) => { what.x = Math.round((x + dx / stage.value.w) * 1000) / 1000; what.y = Math.round((y + dy / stage.value.h) * 1000) / 1000; const o = "at" in what ? 0.5 : 0; if (Math.abs(what.x - o) < 0.012) what.x = o; if (Math.abs(what.y - o) < 0.012) what.y = o; }, () => changed());
}
function resize(e: PointerEvent, what: any, key: "zoom" | "size") {
  const r = player.value!.querySelector(".stage")!.getBoundingClientRect(), cx = r.left + (key === "size" ? what.x : 0.5 + (what.x ?? 0)) * r.width, cy = r.top + (key === "size" ? what.y : 0.5 + (what.y ?? 0)) * r.height;
  const was = what[key] ?? 1, d0 = Math.hypot(e.clientX - cx, e.clientY - cy) || 1;
  drag(e, (_x, _y, m) => (what[key] = clamp((was * Math.hypot(m.clientX - cx, m.clientY - cy)) / d0, key === "size" ? 0.01 : 0.05, key === "size" ? 2 : 4)), () => changed());
}
const wide = () => (document.fullscreenElement ? document.exitFullscreen() : player.value?.requestFullscreen());

async function tape() {
  if (stopper) {
    const stop = stopper;
    stopper = null; taping.value = false;
    pause();
    try { const added = await ws.upload([await stop()]); if (added[0]) await add(added[0], tapeAt); } catch { note.value = "L'enregistrement n'a pas pu être lu."; }
    return;
  }
  try { stopper = await record(mixer.ctx); } catch { note.value = "Autorise le micro pour enregistrer ta voix."; return; }
  taping.value = true;
  tapeAt = t.value >= total.value - 0.02 ? 0 : t.value;
  await go(tapeAt);
}
async function render() {
  busy.value = true;
  note.value = "Export en cours…";
  try {
    await props.flush();
    const r = await $fetch<any>("/api/ui/media/montage", { method: "POST", body: { project: ws.project, space: ws.space, path: props.path } });
    await ws.refresh();
    note.value = `« ${r.path} » est prêt.`;
  } catch (e: any) { note.value = e?.data?.message || "L'export a échoué."; } finally { busy.value = false; }
}
// Copier, couper, coller : un plan, un titre ou un son, avec ses réglages.
let held: { kind: "clip" | "layer" | "sound"; item: any } | null = null;
const copy = () => { if (target.value) held = { kind: pick.value!.kind, item: JSON.parse(JSON.stringify(target.value)) }; };
function paste() {
  if (!held) return;
  const item = { ...JSON.parse(JSON.stringify(held.item)), id: uid() };
  if (held.kind === "layer") { spec.value.layers.push({ ...item, at: t.value }); changed(); }
  else if (held.kind === "clip") { const all = [...clips.value, { ...item, gap: undefined, transition: undefined }]; plans(place(all, all.length - 1, t.value)); }
  else {
    const c: Sound = { ...item, at: t.value };
    let k = spec.value.tracks.find((x) => x.clips.every((o) => end(o) <= c.at || o.at >= end(c)));
    if (!k) { spec.value.tracks.push({ id: uid(), name: `Piste ${spec.value.tracks.length + 1}`, clips: [] }); k = spec.value.tracks.at(-1)!; }
    k.clips.push(c); changed();
  }
  select(held.kind, item.id);
}
function keys(e: KeyboardEvent) {
  if ((e.target as HTMLElement).closest("input, select, textarea")) return;
  const k = e.key.toLowerCase(), c = e.ctrlKey || e.metaKey, f = 1 / 30;
  const act: Record<string, () => void> = c ? { z: e.shiftKey ? redo : undo, y: redo, b: cut, d: twin, c: copy, x: () => { copy(); erase(); }, v: paste } : { " ": play, delete: erase, backspace: erase, s: cut, q: () => keep("a"), w: () => keep("b"), arrowleft: () => seek(t.value - f), arrowright: () => seek(t.value + f), home: () => seek(0), end: () => seek(total.value) };
  if (act[k]) { e.preventDefault(); act[k]!(); }
}

// ——— L'onde d'un son dans la timeline.
function wave(el: any, c: Sound) {
  const s = sounds.get(c.file), g = el?.getContext?.("2d");
  if (!g || !s) return;
  const w = Math.round(clamp(span(c) * px.value, 1, 3000)), key = `${w}|${c.from}|${c.to}|${c.reverse}`;
  if (el.dataset.key === key) return;
  el.dataset.key = key; el.width = w; el.height = 30;
  g.fillStyle = "#A79EFA";
  const r = s.buffer.sampleRate, d = s.buffer.getChannelData(0), k = (span(c) * r) / w;
  for (let x = 0; x < w; x++) { const o = c.reverse ? c.to * r - (x + 1) * k : c.from * r + x * k, [lo, hi] = reach(d, s.packs[0]!, o, o + k); g.fillRect(x, 15 - hi * 14, 1, Math.max(1, (hi - lo) * 14)); }
}
const strip = (c: Shot) => {
  const m = media[c.file], w = length(c) * px.value;
  if (!m?.thumbs.length) return [];
  const each = (52 * m.w) / m.h, n = clamp(Math.ceil(w / each), 1, 60);
  return Array.from({ length: n }, (_, i) => { const s = PICTURE.test(c.file) ? 0 : (c.from ?? 0) + ((i + 0.5) / n) * ((c.to ?? 0) - (c.from ?? 0)); return m.thumbs[clamp(Math.floor((s / (m.seconds || 1)) * m.thumbs.length), 0, m.thumbs.length - 1)]; });
};

const TABS = [["media", "Médias"], ["music", "Audio"], ["text", "Texte"], ["sticker", "Images"], ["swap", "Transitions"], ["look", "Filtres"]] as const;
const tab = ref<string>("media"), side = ref("image");
const shelf = ref(true), tuning = ref(false), seekName = ref("");
const PANES: [string, string, string][] = [["image", "Cadrage", "crop"], ["couleur", "Couleur", "look"], ["son", "Son", "sound"], ["vitesse", "Vitesse", "speed"]];
const panes = computed(() => (clip.value ? PANES.filter(([k]) => !PICTURE.test(clip.value!.file) || k !== "son").map((p) => (PICTURE.test(clip.value!.file) && p[0] === "vitesse" ? ["vitesse", "Durée", "speed"] : p)) : title.value ? [["titre", title.value.file ? "Image" : "Texte", title.value.file ? "sticker" : "text"]] : sound.value ? [["piste", "Son", "sound"]] : []));
const shownPane = computed(() => (clip.value ? side.value : panes.value[0]?.[0]));
function pane(k: string) { if (tuning.value && shownPane.value === k) tuning.value = false; else { side.value = k; tuning.value = true; } }
function open_(k: string) { if (tab.value === k && shelf.value && !tuning.value) shelf.value = false; else { tab.value = k; shelf.value = true; if (narrow.value) tuning.value = false; } }
// Un titre ou un son s'ouvre sur ses réglages ; pour un plan, on choisit lesquels.
watch(pick, (p) => { if (p?.kind === "clip" && !panes.value.some(([k]) => k === side.value)) side.value = "image"; if (p && p.kind !== "clip") tuning.value = true; if (!p) tuning.value = false; });
const film_ = ref<HTMLElement | null>(null), narrow = ref(false), tiny = ref(false);
const quiet = computed(() => clips.value.length > 0 && clips.value.every((c) => c.mute));
const hushAll = () => { const v = !quiet.value; for (const c of clips.value) c.mute = v; changed(); };
const list = computed(() => files.value.filter(tab.value === "music" ? (f) => SOUND.test(f) : tab.value === "sticker" ? (f) => PICTURE.test(f) : visual));
const found = computed(() => list.value.filter((f) => f.toLowerCase().includes(seekName.value.trim().toLowerCase())));
watch([list], () => list.value.forEach((f) => void know(f)), { immediate: true });

let eye: ResizeObserver | null = null;
onMounted(async () => {
  narrow.value = (film_.value?.clientWidth ?? 1000) < 1080; tiny.value = (film_.value?.clientWidth ?? 1000) < 480;
  let raw: any;
  try { raw = JSON.parse(props.text); } catch { broken.value = true; return; }
  const used = [...new Set<string>([...(raw.clips ?? []), ...(raw.layers ?? []), ...(raw.tracks ?? []).flatMap((k: any) => k.clips ?? []), ...(raw.music ? [raw.music] : [])].map((c: any) => c.file).filter(Boolean))];
  await Promise.all(used.map(know));
  const s = open(raw, (f) => media[f]?.seconds ?? 0, false), first = media[s.clips[0]?.file ?? ""];
  if (!raw.size && first && first.h > first.w) s.size = "1080x1920";
  set(s);
  ready.value = true;
  const lost = used.filter((f) => !media[f]?.seconds);
  note.value = lost.length ? `Introuvable ou illisible : ${lost.map(name).join(", ")}` : "";
  await nextTick();
  eye = new ResizeObserver(() => { if (room.value) { space.w = room.value.clientWidth; space.h = room.value.clientHeight; } if (lane.value) width.value = lane.value.clientWidth; if (film_.value) { narrow.value = film_.value.clientWidth < 1080; tiny.value = film_.value.clientWidth < 480; } });
  for (const el of [room.value, lane.value, film_.value]) if (el) eye.observe(el);
  if (lane.value) width.value = lane.value.clientWidth;
  if (total.value) fit();
});
onBeforeUnmount(() => { eye?.disconnect(); cancelAnimationFrame(raf); playing.value = false; void stopper?.().catch(() => {}); mixer.close(); });
// Un curseur de réglage : libellé, champ, mini, maxi, pas, valeur neutre, affichage.
type Knob = [string, string, number, number, number, number, (v: number) => string];
const pc = (v: number) => `${Math.round(v * 100)} %`, deg = (v: number) => `${Math.round(v)}°`, sec = (v: number) => `${v.toFixed(1)} s`;
const KNOBS: Record<string, Knob[]> = {
  image: [["Zoom", "zoom", 0.1, 4, 0.01, 1, pc], ["Position X", "x", -1, 1, 0.01, 0, pc], ["Position Y", "y", -1, 1, 0.01, 0, pc], ["Rotation", "rotate", -180, 180, 1, 0, deg], ["Flou", "blur", 0, 10, 0.1, 0, (v) => v.toFixed(1)], ["Ouverture au noir", "fadeIn", 0, 5, 0.1, 0, sec], ["Fermeture au noir", "fadeOut", 0, 5, 0.1, 0, sec]],
  couleur: [["Lumière", "brightness", 0.2, 1.8, 0.01, 1, pc], ["Contraste", "contrast", 0.2, 1.8, 0.01, 1, pc], ["Saturation", "saturation", 0, 1.8, 0.01, 1, pc], ["Chaleur", "warmth", -1, 1, 0.01, 0, pc]],
  son: [["Volume", "volume", 0, 3, 0.01, 1, pc]],
  vitesse: [["Vitesse", "speed", 0.25, 4, 0.05, 1, (v) => `${v.toFixed(2)} ×`]],
  titre: [["Taille", "size", 0.02, 0.4, 0.002, 0.07, pc], ["Position X", "x", 0, 1, 0.005, 0.5, pc], ["Position Y", "y", 0, 1, 0.005, 0.5, pc], ["Durée", "seconds", 0.2, 30, 0.1, 3, sec], ["Apparition douce", "fade", 0, 2, 0.05, 0, sec]],
  piste: [["Volume", "volume", 0, 3, 0.01, 1, pc], ["Fondu d'entrée", "fadeIn", 0, 10, 0.1, 0, sec], ["Fondu de sortie", "fadeOut", 0, 10, 0.1, 0, sec]],
};
const target = computed<any>(() => clip.value ?? title.value ?? sound.value);
const knobs = computed<Knob[]>(() => (clip.value ? (PICTURE.test(clip.value.file) && side.value === "vitesse" ? [["Durée", "seconds", 0.2, 30, 0.1, 3, sec]] : KNOBS[side.value]!) : title.value ? KNOBS.titre! : sound.value ? KNOBS.piste! : []));
// « fade » vaut pour les deux bouts d'un plan, tant qu'on n'a pas réglé l'un ou l'autre.
const read = (k: Knob) => target.value?.[k[1]] ?? (k[1].startsWith("fade") && k[1] !== "fade" ? target.value?.fade : undefined) ?? k[5];
function turn(k: Knob, v: number) {
  const o = target.value;
  if (clip.value && k[1].startsWith("fade") && o.fade !== undefined) { o.fadeIn ??= o.fade; o.fadeOut ??= o.fade; delete o.fade; }
  if (clip.value && k[1] === "speed") { const b = clips.value.map((c) => ({ ...c })), l = spec.value.layers; o.speed = v; spec.value.layers = follow(l, b, clips.value); } else o[k[1]] = v;
}
</script>

<template>
  <div ref="film_" :class="['film', { narrow, tiny, shelf, tuning: tuning && target }]" tabindex="0" @keydown="keys">
    <p v-if="broken" class="dim">Ce montage est illisible : ouvre-le comme texte ou demande à un agent de le corriger.</p>
    <template v-else>
      <svg width="0" height="0" class="ghost" aria-hidden="true"><filter v-for="x in near" :id="`look-${x.c.id}`" :key="x.c.id" color-interpolation-filters="sRGB"><feColorMatrix type="matrix" :values="colours(x.c)" /></filter></svg>
      <nav class="rail" aria-label="Ajouter"><button v-for="[k, label] in TABS" :key="k" type="button" :aria-pressed="shelf && tab === k && !(narrow && tuning && target)" @click="open_(k)"><Ico :name="k" />{{ label }}</button></nav>

      <section v-if="shelf" class="lib" :aria-label="TABS.find((x) => x[0] === tab)![1]">
        <div v-if="['media', 'music', 'sticker'].includes(tab)" class="find"><label><Ico name="search" /><input v-model="seekName" type="search" placeholder="Rechercher" aria-label="Rechercher un fichier" /></label><button type="button" class="soft" title="Importer" aria-label="Importer" @click="bring"><Ico name="plus" /></button></div>
        <div class="in">
            <template v-if="['media', 'music', 'sticker'].includes(tab)">
              <div :class="['grid', { rows: tab === 'music' }]">
                <button v-for="f in found" :key="f" type="button" class="card" draggable="true" :title="`Ajouter « ${f} »`" @dragstart="$event.dataTransfer?.setData('text/ades', f)" @click="tab === 'sticker' ? addLayer({ file: f, size: 0.3 }) : add(f)">
                  <span v-if="tab !== 'music'" class="pic" :style="media[f]?.thumbs[0] ? { backgroundImage: `url('${media[f]!.thumbs[Math.floor(media[f]!.thumbs.length / 2)]}')` } : {}"><em v-if="VIDEO.test(f) && media[f]">{{ clock(media[f]!.seconds, 0) }}</em><u><Ico name="plus" /></u></span><span v-else class="cover"><Ico name="music" /><u><Ico name="plus" /></u></span>
                  <small>{{ name(f) }}<em v-if="tab === 'music' && media[f]">{{ clock(media[f]!.seconds, 0) }}</em></small>
                </button>
              </div>
              <p v-if="!found.length" class="dim">{{ seekName ? "Aucun fichier à ce nom." : tab === "music" ? "Aucun son dans ce Space." : tab === "sticker" ? "Aucune image dans ce Space." : "Importe des vidéos ou des images." }}</p>
            </template>
            <div v-else-if="tab === 'text'" class="grid"><button v-for="[label, l] in TITLES" :key="label" type="button" class="card" @click="addLayer({ text: label === 'Violet' ? 'Titre' : label, ...l })"><span class="pic word"><b :style="{ fontFamily: l.font || 'sans-serif', color: l.color || '#fff', background: l.box ? 'rgba(0,0,0,.55)' : 'none', fontSize: `${Math.max(11, (l.size ?? 0.1) * 170)}px` }">Abc</b></span><small>{{ label }}</small></button></div>
            <template v-else-if="tab === 'swap'"><div class="grid"><button v-for="[k, label] in MOVES" :key="k" type="button" class="card" :aria-pressed="(clip?.transition?.type ?? '') === k && index > 0" @click="applyMove(k)"><span :class="['pic', 'move', k || 'none']"><i></i></span><small>{{ label }}</small></button></div>
              <div v-if="clip?.transition && index > 0" class="knob"><span>Durée de la transition</span><b>{{ clip.transition.seconds.toFixed(1) }} s</b><i></i><Slide :value="clip.transition.seconds" @input="clip.transition.seconds = +($event.target as HTMLInputElement).value" min="0.1" max="3" step="0.1" aria-label="Durée de la transition" @change="changed" /></div>
            </template>
            <div v-else class="grid"><button v-for="[label, l] in LOOKS" :key="label" type="button" class="card" :aria-pressed="isLook(l)" @click="applyLook(l)"><svg width="0" height="0" class="ghost"><filter :id="`ex-${label.replace(/ /g, '')}`" color-interpolation-filters="sRGB"><feColorMatrix type="matrix" :values="colours(l)" /></filter></svg><span class="pic" :style="{ backgroundImage: `url('${media[(clip ?? clips[here])?.file ?? '']?.thumbs[0] ?? ''}')`, filter: `url(#ex-${label.replace(/ /g, '')})` }"></span><small>{{ label }}</small></button></div>
        </div>
        <button type="button" class="fold" title="Replier" aria-label="Replier" @click="shelf = false"><Ico name="fold" /></button>
      </section>

      <section ref="player" class="player" aria-label="Lecteur" @pointerdown.self="pick = null">
        <div class="above">
          <label class="ratio" title="Format de l'image"><i :style="{ aspectRatio: size.join('/') }"></i><select v-model="spec.size" aria-label="Format de l'image" @change="changed"><option v-for="[v, label] in SIZES" :key="v" :value="v">{{ label }}</option><option v-if="!SIZES.some((s) => s[0] === spec.size)" :value="spec.size">{{ spec.size }}</option></select></label>
          <div v-if="target" class="quick"><button v-if="clip" type="button" :aria-pressed="tuning && side === 'image'" @click="pane('image')"><Ico name="crop" />Cadrage</button><span v-if="loud" class="loud"><button type="button" :title="level ? 'Couper le son' : 'Remettre le son'" @click="hush"><Ico :name="level ? 'sound' : 'muted'" /></button><Slide :value="level" min="0" max="2" step="0.01" aria-label="Volume" @input="setLevel(+($event.target as HTMLInputElement).value)" @change="changed" /><b>{{ pc(level) }}</b></span><hr /><button type="button" title="Dupliquer (Ctrl+D)" aria-label="Dupliquer" @click="twin"><Ico name="copy" /></button><button type="button" title="Supprimer (Suppr)" aria-label="Supprimer" @click="erase"><Ico name="trash" /></button></div>
          <button type="button" class="main" :disabled="busy || !clips.length" @click="render">Exporter</button>
        </div>
        <div class="mid">
          <div ref="room" class="room" @pointerdown.self="pick = null">
            <div class="stage" :style="{ width: `${stage.w}px`, height: `${stage.h}px` }" @pointerdown.self="pick = null">
              <div v-for="x in near" :key="x.c.id" class="shot" :style="dress(x).style" @pointerdown="select('clip', x.c.id!); dragOnStage($event, x.c)">
                <div class="fill" :style="{ opacity: dress(x).dark }"><div class="fill" :style="frameOf(x.c)"><img v-if="PICTURE.test(x.c.file)" :src="address(x.c.file)" alt="" draggable="false" :style="inner(x.c)" /><video v-else :ref="plug(x.c.id!)" :src="address(x.c.file)" preload="auto" playsinline :style="inner(x.c)" @loadeddata="sync" @seeked="sync"></video></div></div>
              </div>
              <div v-if="clip && near.some((x) => x.c === clip && isOn(x))" class="hold" :style="frameOf(clip)"><div :style="{ ...frame(clip), borderWidth: `${2 / (clip.zoom ?? 1)}px` }"><i v-for="k in 4" :key="k" :class="`c${k}`" :style="{ transform: `scale(${1 / (clip.zoom ?? 1)})` }" @pointerdown.stop="resize($event, clip, 'zoom')"></i></div></div>
              <component :is="l.file ? 'img' : 'div'" v-for="l in shown" :key="l.id" :class="['layer', { on: title === l, words: !l.file }]" :style="write(l)" :src="l.file ? address(l.file) : undefined" alt="" draggable="false" @pointerdown.stop="select('layer', l.id!); dragOnStage($event, l)">{{ l.file ? undefined : l.text }}</component>
              <i v-if="title && shown.includes(title)" class="grip" :style="{ left: `${title.x * 100}%`, top: `calc(${title.y * 100}% + ${title.file ? title.size * stage.w * 0.3 : title.size * stage.h}px)` }" title="Changer la taille" @pointerdown.stop="resize($event, title, 'size')"></i>
            </div>
            <p v-if="ready && !clips.length" class="dim">Ajoute une vidéo ou une image depuis la liste.</p>
            <span role="status" class="say">{{ note }}</span>
          </div>
          <section v-if="target && tuning" class="tune" aria-label="Réglages">
            <header><b>{{ panes.find(([k]) => k === shownPane)?.[1] }}</b><button type="button" title="Fermer" aria-label="Fermer" @click="tuning = false"><Ico name="close" /></button></header>
            <div class="in">
              <template v-if="title && !title.file"><textarea v-model="title.text" rows="2" aria-label="Texte du titre" @change="changed"></textarea>
                <div class="line"><label>Couleur<input :value="title.color || '#ffffff'" type="color" @input="title.color = ($event.target as HTMLInputElement).value" @change="changed" /></label><select :value="title.font ?? ''" aria-label="Police" @change="title.font = ($event.target as HTMLSelectElement).value; changed()"><option value="">Sans</option><option value="serif">Serif</option><option value="monospace">Machine</option></select><label><input v-model="title.box" type="checkbox" @change="changed" />Fond</label></div></template>
              <div v-if="clip && side === 'image'" class="line"><button type="button" @click="cover(clip)">Remplir le cadre</button><button type="button" @click="plain(clip)">Image entière</button><button type="button" :aria-pressed="!!clip.flip" @click="clip.flip = !clip.flip; changed()"><Ico name="flip" />Miroir</button></div>
              <div v-for="k in knobs" :key="k[1]" class="knob"><span>{{ k[0] }}</span><b>{{ k[6](read(k)) }}</b><button type="button" :title="`Remettre ${k[0]} à zéro`" :style="{ visibility: read(k) === k[5] ? 'hidden' : 'visible' }" @click="turn(k, k[5]); changed()"><Ico name="turn" /></button><Slide :aria-label="k[0]" :min="k[2]" :max="k[3]" :step="k[4]" :value="read(k)" :origin="['volume', 'size', 'seconds'].includes(k[1]) ? undefined : k[5]" @input="turn(k, +($event.target as HTMLInputElement).value)" @change="changed" /></div>
              <template v-if="clip">
                <label v-if="side === 'son' && !PICTURE.test(clip.file)" class="line"><input v-model="clip.mute" type="checkbox" @change="changed" />Couper le son de ce plan</label>
                <div v-if="side === 'vitesse' && !PICTURE.test(clip.file)" class="line"><button v-for="v in [0.5, 1, 1.5, 2, 4]" :key="v" type="button" :aria-pressed="(clip.speed ?? 1) === v" @click="turn(KNOBS.vitesse![0]!, v); changed()">{{ v }} ×</button></div>
              </template>
              <label v-if="sound" class="line"><input v-model="sound.reverse" type="checkbox" @change="changed" />À l'envers</label>
            </div>
          </section>
          <nav v-if="target" class="edge" aria-label="Réglages de la sélection"><button v-for="[k, label, ico] in panes" :key="k" type="button" :title="label" :aria-pressed="tuning && shownPane === k" @click="pane(k!)"><Ico :name="ico!" /><span>{{ label }}</span></button></nav>
        </div>
      </section>

      <section class="time-line" aria-label="Timeline">
        <div class="tools">
          <div><button type="button" title="Annuler (Ctrl+Z)" :disabled="!canUndo" @click="undo"><Ico name="undo" /></button><button type="button" title="Rétablir (Ctrl+Y)" :disabled="!canRedo" @click="redo"><Ico name="redo" /></button><hr />
            <button type="button" title="Couper ici (S)" :disabled="!total" @click="cut"><Ico name="split" /></button><button type="button" title="Supprimer ce qui est avant dans ce plan (Q)" :disabled="!total" @click="keep('a')"><Ico name="left" /></button><button type="button" title="Supprimer ce qui est après dans ce plan (W)" :disabled="!total" @click="keep('b')"><Ico name="right" /></button><button type="button" title="Supprimer (Suppr)" :disabled="!target" @click="erase"><Ico name="trash" /></button></div>
          <div class="deck"><button type="button" class="go" title="Lire ou mettre en pause (espace)" @click="play"><Ico :name="playing ? 'pause' : 'play'" :fill="!playing" /></button><span class="time"><b>{{ clock(t) }}</b><i></i>{{ clock(total) }}</span></div>
          <div class="ends"><button type="button" :class="{ tape: taping }" :title="taping ? 'Terminer' : 'Enregistrer une voix'" :disabled="!total" @click="tape"><Ico name="mic" /></button><button type="button" title="Aimanter" :aria-pressed="snap" @click="snap = !snap"><Ico name="magnet" /></button><hr />
            <button type="button" title="Dézoomer" @click="zoom(px / 1.4)"><Ico name="minus" /></button><Slide :value="Math.log(px)" :min="Math.log(2)" :max="Math.log(600)" step="0.01" aria-label="Zoom de la timeline" @input="zoom(Math.exp(+($event.target as HTMLInputElement).value))" /><button type="button" title="Zoomer" @click="zoom(px * 1.4)"><Ico name="plus" /></button><hr /><button type="button" title="Tout voir" @click="fit"><Ico name="zoomsel" /></button><button type="button" title="Plein écran" @click="wide"><Ico name="full" /></button></div>
        </div>
        <div ref="lane" class="lanes" @scroll="left = lane!.scrollLeft" @wheel="wheel" @dragover.prevent @drop.prevent="drop">
          <div class="all" :style="{ width: `${long + HEAD}px` }">
            <div class="rule" @pointerdown="scrub"><span v-for="s in ticks" :key="s" :style="{ left: `${HEAD + s * px}px` }">{{ clock(s, gap < 1 ? 1 : 0) }}</span></div>
            <div v-for="(r, i) in rows" :key="`l${i}`" class="row thin"><div class="head"><Ico name="text" /></div>
              <div v-for="l in r" :key="l.id" :class="['bit', 'words', { on: title === l }]" :style="{ left: `${HEAD + l.at * px}px`, width: `${l.seconds * px}px` }" @pointerdown="dragLayer($event, l, '')"><Ico :name="l.file ? 'sticker' : 'text'" />{{ l.file ? name(l.file) : l.text }}<i class="a" @pointerdown.stop="dragLayer($event, l, 'a')"></i><i class="b" @pointerdown.stop="dragLayer($event, l, 'b')"></i></div>
            </div>
            <div class="row tall" @pointerdown.self="pick = null"><div class="head"><button type="button" :title="quiet ? 'Remettre le son des plans' : 'Couper le son des plans'" @click="hushAll"><Ico :name="quiet ? 'muted' : 'sound'" /></button></div>
              <template v-for="(c, i) in clips" :key="`s${c.id}`"><div v-if="moving?.id === c.id" class="slot" :style="{ left: `${HEAD + begin[i]! * px}px`, width: `${length(c) * px - 2}px` }"></div></template>
              <div v-for="(c, i) in clips" :key="c.id" :class="['bit', 'plan', { on: clip === c, lifted: moving?.id === c.id }]" :style="{ left: `${HEAD + (moving?.id === c.id ? moving!.at : begin[i]!) * px}px`, width: `${length(c) * px - 2}px` }" @pointerdown="dragClip($event, c)">
                <div class="strip"><span v-for="(u, k) in strip(c)" :key="k" :style="{ backgroundImage: `url('${u}')` }"></span></div>
                <b>{{ name(c.file) }}<template v-if="(c.speed ?? 1) !== 1"> · {{ c.speed }} ×</template><Ico v-if="c.mute" name="muted" /></b>
                <button v-if="i && c.transition && !c.gap" type="button" class="joint" title="Transition" @pointerdown.stop @click.stop="select('clip', c.id!); tab = 'swap'; shelf = true; tuning = false"><Ico name="swap" /></button>
                <i class="a" @pointerdown.stop="trimClip($event, c, 'a')"></i><i class="b" @pointerdown.stop="trimClip($event, c, 'b')"></i>
              </div>
            </div>
            <div v-for="k in spec.tracks" :key="k.id" class="row" data-track><div class="head"><button type="button" :title="k.mute ? 'Remettre le son' : 'Couper cette piste'" @click="k.mute = !k.mute; changed()"><Ico :name="k.mute ? 'muted' : 'sound'" /></button></div>
              <div v-for="c in k.clips" :key="c.id" :class="['bit', 'noise', { on: sound === c, off: k.mute }]" :style="{ left: `${HEAD + c.at * px}px`, width: `${span(c) * px - 1}px` }" @pointerdown="dragSound($event, c, '')"><canvas :ref="(el) => wave(el, c)"></canvas><small><Ico name="music" />{{ name(c.file) }}</small><i class="a" @pointerdown.stop="dragSound($event, c, 'a')"></i><i class="b" @pointerdown.stop="dragSound($event, c, 'b')"></i></div>
            </div>
            <div class="needle" :style="{ left: `${HEAD + t * px}px` }" @pointerdown="scrub"></div>
          </div>
        </div>
      </section>
    </template>
  </div>
</template>

<style scoped>
button, input, select, textarea { font: inherit; color: inherit; } button { border: 0; border-radius: 7px; background: transparent; padding: 6px 7px; cursor: pointer; display: inline-flex; align-items: center; gap: 5px; } button:hover:not(:disabled) { background: #252238; } button:disabled { opacity: .35; cursor: default; } button[aria-pressed="true"] { color: #A79EFA; }
.move { background: linear-gradient(135deg, #2F2B4D, #1C1A2E); } .move i { position: absolute; inset: 0; background: linear-gradient(135deg, #7B6EF6, #A79EFA); } .move.none i { display: none; } .move.fade i { opacity: .5; } .move.wipeleft i { clip-path: inset(0 0 0 50%); } .move.slideleft i { left: 50%; border-left: 2px solid #D9D5FF; } .move.circleopen i { clip-path: circle(32%); }
.layer { position: absolute; z-index: 300; transform: translate(-50%, -50%); cursor: move; touch-action: none; user-select: none; } .words.layer { width: max-content; max-width: 90%; padding: .3em .7em; border-radius: .3em; text-align: center; white-space: pre-wrap; } .layer.on { outline: 1.5px solid #A79EFA; } .grip { position: absolute; z-index: 301; width: 12px; height: 12px; margin-left: -6px; border-radius: 50%; background: #fff; cursor: ns-resize; touch-action: none; }
.ghost { position: absolute; } .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(105px, 1fr)); gap: 12px 10px; } .grid.rows { grid-template-columns: 1fr; gap: 2px; margin: 0 -4px; }
.stage { position: relative; background: #000; overflow: hidden; flex: none; } .shot, .fill { position: absolute; inset: 0; } .shot { cursor: move; touch-action: none; } .fill img, .fill video { width: 100%; height: 100%; object-fit: contain; display: block; pointer-events: none; }
.dim { margin: auto; padding: 12px; color: #8C89A8; text-align: center; } .room .dim { position: absolute; }
.film { flex: 1; min-height: 0; position: relative; display: grid; grid-template: minmax(0, 1fr) minmax(200px, 38%) / 68px minmax(0, 1fr); grid-template-areas: "rail play" "rail time"; color: #E8E6F5; font-size: 12.5px; background: #0B0A12; outline: none; } .film.shelf { grid-template-columns: 68px 290px minmax(0, 1fr); grid-template-areas: "rail lib play" "rail lib time"; }
select, textarea { border: 0; border-radius: 8px; background: #252238; padding: 6px 8px; } textarea { width: 100%; box-sizing: border-box; resize: vertical; } input[type="checkbox"] { accent-color: #7B6EF6; } .main { justify-self: end; background: #7B6EF6 !important; color: #0B0A12; font-weight: 700; padding: 8px 16px; border-radius: 9px; } .soft { background: #252238; }
.rail { grid-area: rail; display: flex; flex-direction: column; gap: 4px; padding: 8px 5px; background: #100F1A; border-right: 1px solid #1C1A2E; overflow-y: auto; scrollbar-width: none; } .rail button { flex: none; flex-direction: column; gap: 5px; padding: 9px 0; border-radius: 10px; font-size: 10.5px; color: #A9A6C6; } .rail svg, .edge svg { width: 20px; height: 20px; } .rail button[aria-pressed="true"] { background: rgba(123,110,246,.2); color: #fff; }
.lib { grid-area: lib; position: relative; min-width: 0; min-height: 0; display: flex; flex-direction: column; background: #151423; border-right: 1px solid #1C1A2E; } .find { flex: none; display: flex; gap: 7px; padding: 12px 12px 4px; } .find label { flex: 1; min-width: 0; display: flex; align-items: center; gap: 7px; padding: 0 10px; border-radius: 9px; background: #1F1D33; color: #8C89A8; } .find input { flex: 1; min-width: 0; height: 34px; border: 0; background: none; color: #E8E6F5; outline: none; } .find label:focus-within { box-shadow: inset 0 0 0 1.5px #7B6EF6; } .find .soft { padding: 0 10px; border-radius: 9px; }
.fold { position: absolute; z-index: 12; right: -15px; top: 50%; width: 15px; height: 48px; margin-top: -24px; padding: 0; justify-content: center; border-radius: 0 9px 9px 0; background: #151423; color: #8C89A8; } .fold svg { width: 12px; }
.in { flex: 1; min-height: 0; overflow: auto; padding: 12px; display: flex; flex-direction: column; gap: 12px; }
.card { position: relative; flex-direction: column; align-items: stretch; padding: 0; gap: 6px; min-width: 0; text-align: left; } .card:hover:not(:disabled) { background: none; } .card small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: #C7C4DE; font-size: 11.5px; } .card em { font-style: normal; } .rows .card { flex-direction: row; align-items: center; gap: 11px; padding: 6px; border-radius: 10px; } .rows .card:hover { background: #1F1D33; } .rows small { flex: 1; font-size: 13px; color: #E8E6F5; } .rows small em { display: block; margin-top: 3px; font-size: 11.5px; color: #8C89A8; }
.pic { position: relative; aspect-ratio: 4 / 3; border-radius: 9px; background: #252238 center / cover; display: flex; align-items: center; justify-content: center; overflow: hidden; } .pic em { position: absolute; left: 6px; bottom: 6px; padding: 1px 5px; border-radius: 5px; background: rgba(0,0,0,.6); font-size: 10.5px; } .word b { padding: 2px 6px; border-radius: 4px; } .card[aria-pressed="true"] .pic { outline: 2px solid #7B6EF6; outline-offset: 2px; }
.cover { position: relative; flex: none; width: 52px; height: 52px; border-radius: 9px; display: flex; align-items: center; justify-content: center; background: linear-gradient(135deg, #7B6EF6, #2F2B4D); } .card u { position: absolute; right: 6px; bottom: 6px; display: none; padding: 4px; border-radius: 50%; background: #7B6EF6; color: #0B0A12; } .cover u { right: 12px; bottom: 12px; padding: 6px; } .card:hover u, .card:focus-visible u { display: block; }
.player { container-type: inline-size; grid-area: play; position: relative; min-width: 0; min-height: 0; display: flex; flex-direction: column; background: #1A1829; } .above { flex: none; display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; gap: 8px; padding: 9px 11px 0; min-height: 40px; } .above .main { grid-column: 3; }
.ratio { justify-self: start; display: flex; align-items: center; gap: 4px; padding: 0 4px 0 10px; border-radius: 9px; background: #252238; } .ratio i { height: 13px; max-width: 20px; border: 1.5px solid #A9A6C6; border-radius: 3px; box-sizing: border-box; } .ratio select { background: none; padding: 9px 3px; } .ratio option { background: #252238; }
.quick { grid-column: 2; display: flex; align-items: center; gap: 2px; padding: 3px; border-radius: 11px; background: #252238; box-shadow: 0 6px 18px rgba(0,0,0,.35); } .quick button { padding: 8px 10px; } .quick button:hover { background: #2F2B4D !important; } hr { flex: none; height: 18px; border: 0; border-left: 1px solid #3A3560; margin: 0 5px; }
.mid { flex: 1; min-height: 0; display: flex; } .room { flex: 1; min-width: 0; min-height: 0; margin: 10px 12px 12px; position: relative; display: flex; align-items: center; justify-content: center; } .say { position: absolute; z-index: 400; bottom: 4px; max-width: 90%; padding: 7px 13px; border-radius: 9px; background: #252238; box-shadow: 0 6px 18px rgba(0,0,0,.45); } .say:empty { display: none; }
.edge { flex: none; align-self: flex-start; display: flex; flex-direction: column; gap: 3px; width: 64px; margin: 10px 11px 10px 0; padding: 4px; box-sizing: border-box; border-radius: 12px; background: #252238; box-shadow: 0 6px 18px rgba(0,0,0,.35); } .edge button { flex-direction: column; gap: 4px; padding: 9px 0; font-size: 10.5px; color: #C7C4DE; } .edge button:hover { background: #2F2B4D !important; } .edge button[aria-pressed="true"] { background: rgba(123,110,246,.28); color: #fff; }
.tune { flex: none; width: 262px; margin: 10px 8px 10px 0; display: flex; flex-direction: column; min-height: 0; border-radius: 12px; background: #252238; overflow: hidden; } .tune header { display: flex; align-items: center; justify-content: space-between; padding: 9px 8px 0 14px; font-size: 13.5px; } .tune .in { gap: 13px; padding: 12px 14px; } .tune .in > * { flex: none; } .tune .slide { --rail: #3F3A66; }
.hold { position: absolute; inset: 0; z-index: 200; pointer-events: none; } .hold > div { position: absolute; border: 2px solid #7B6EF6; box-sizing: border-box; } .hold i { position: absolute; width: 13px; height: 13px; border-radius: 50%; background: #fff; box-shadow: 0 0 0 1.5px #7B6EF6; pointer-events: auto; touch-action: none; } .c1 { left: 2px; top: 2px; cursor: nwse-resize; transform-origin: 0 0; } .c2 { right: 2px; top: 2px; cursor: nesw-resize; transform-origin: 100% 0; } .c3 { left: 2px; bottom: 2px; cursor: nesw-resize; transform-origin: 0 100%; } .c4 { right: 2px; bottom: 2px; cursor: nwse-resize; transform-origin: 100% 100%; }
.line { display: flex; flex-wrap: wrap; gap: 7px; align-items: center; } .line button, .line select, .tune textarea { background: #343056; } .line label { display: flex; gap: 5px; align-items: center; } input[type="color"] { width: 32px; height: 24px; padding: 0; border: 0; background: none; }
.knob { display: grid; grid-template-columns: 1fr 24px auto; align-items: center; gap: 3px 6px; } .knob > b { grid-area: 1 / 3; min-width: 46px; padding: 4px 7px; box-sizing: border-box; border-radius: 6px; background: #343056; text-align: center; font: 11.5px "DM Mono", monospace; } .knob > button { grid-area: 1 / 2; padding: 4px; color: #A9A6C6; } .knob > .slide { grid-column: 1 / -1; width: 100%; } .lib .knob > b { background: #252238; }
.time-line { grid-area: time; min-width: 0; min-height: 0; display: flex; flex-direction: column; background: #100F1A; border-top: 1px solid #1C1A2E; } .tools { flex: none; display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; gap: 8px; padding: 6px 11px; border-bottom: 1px solid #1C1A2E; } .tools > div { display: flex; align-items: center; gap: 2px; } .tools button { padding: 8px; } .ends { justify-content: flex-end; } .ends .slide { width: 92px; } .ends button[aria-pressed="true"] { background: rgba(123,110,246,.22); }
.deck { gap: 11px !important; } .go { padding: 7px !important; border-radius: 50%; background: #fff !important; color: #0B0A12; } .time { display: flex; align-items: center; font: 12px "DM Mono", monospace; color: #8C89A8; white-space: nowrap; } .time b { color: #fff; font-weight: 500; } .time i { height: 11px; margin: 0 8px; border-left: 1px solid #4B4766; }
.tape { background: #D9D5FF !important; color: #0B0A12; } .lanes { flex: 1; min-height: 0; overflow: auto; position: relative; } .all { position: relative; min-height: 100%; padding-bottom: 12px; box-sizing: border-box; }
.rule { position: sticky; top: 0; z-index: 6; height: 28px; margin-bottom: 10px; background: #100F1A; cursor: pointer; touch-action: none; } .rule span { position: absolute; top: 5px; height: 14px; padding-left: 5px; border-left: 1px solid #4B4766; font: 10.5px/14px "DM Mono", monospace; color: #8C89A8; }
.row { position: relative; height: 32px; margin-top: 6px; } .row::before { content: ""; position: absolute; left: 52px; right: 0; top: 0; bottom: 0; border-radius: 8px 0 0 8px; background: #181628; } .row.thin { height: 26px; } .row.tall { height: 58px; } .head { position: sticky; left: 0; z-index: 5; width: 52px; height: 100%; display: flex; align-items: center; justify-content: center; background: #100F1A; color: #A9A6C6; }
.bit { position: absolute; top: 0; height: 100%; box-sizing: border-box; border-radius: 8px; overflow: hidden; cursor: grab; touch-action: none; user-select: none; } .bit::after { content: ""; position: absolute; inset: 0; border-radius: inherit; pointer-events: none; z-index: 3; } .bit:hover::after { box-shadow: inset 0 0 0 1.5px rgba(255,255,255,.35); } .bit.on::after { box-shadow: inset 0 0 0 2px #fff; } .slot { position: absolute; top: 0; height: 100%; box-sizing: border-box; border: 2px dashed #A79EFA; border-radius: 8px; background: rgba(123,110,246,.25); } .loud { display: flex; align-items: center; gap: 4px; } .loud .slide { width: 84px; --rail: #3F3A66; } .loud b { width: 44px; font: 11.5px "DM Mono", monospace; text-align: right; padding-right: 4px; } .bit > i { position: absolute; top: 0; bottom: 0; width: min(9px, 22%); z-index: 4; cursor: ew-resize; touch-action: none; } .bit > .a { left: 0; } .bit > .b { right: 0; } .bit.on > i { background: #fff; } .bit.on > i::after { content: ""; position: absolute; left: 4px; top: calc(50% - 6px); height: 12px; border-left: 1.5px solid #4D4589; }
.bit.words { display: flex; align-items: center; gap: 6px; padding: 0 12px; white-space: nowrap; background: #4D4589; font-size: 11.5px; } .plan { background: #2F2B4D; } .plan > b { position: absolute; z-index: 2; left: 0; right: 0; top: 0; display: flex; gap: 5px; align-items: center; padding: 2px 12px; background: rgba(11,10,18,.55); font-weight: 500; font-size: 10.5px; white-space: nowrap; overflow: hidden; } .plan > b svg { width: 12px; height: 12px; } .lifted { z-index: 4; opacity: .85; cursor: grabbing; }
.strip { position: absolute; inset: 0; display: flex; } .strip span { flex: 1; background: center / cover; } .joint { position: absolute; left: 12px; bottom: 5px; z-index: 5; padding: 3px; border-radius: 6px; background: #fff !important; color: #0B0A12; } .noise { background: #3A3370; } .noise canvas { position: absolute; left: 0; bottom: 0; width: 100%; height: 30px; opacity: .6; } .noise small { position: absolute; z-index: 2; left: 12px; top: 8px; display: flex; align-items: center; gap: 5px; font-size: 11.5px; line-height: 16px; white-space: nowrap; text-shadow: 0 1px 3px #000; } .noise small svg { width: 13px; height: 13px; } .off { opacity: .4; }
.needle { position: absolute; top: 0; bottom: 0; width: 2px; margin-left: -1px; background: #fff; z-index: 7; pointer-events: none; } .needle::before { content: ""; position: absolute; top: 3px; left: -5px; width: 12px; height: 17px; box-sizing: border-box; border: 2.5px solid #fff; border-radius: 4px 4px 6px 6px; background: #100F1A; }
.player:fullscreen .above, .player:fullscreen .edge, .player:fullscreen .tune { display: none; } .player:fullscreen { background: #000; } .player:fullscreen .room { margin: 0; }
/* Écran étroit : la timeline prend toute la largeur, et les réglages la place des médias. */
.narrow { grid-template-columns: 60px minmax(0, 1fr); grid-template-areas: "rail play" "time time"; } .narrow.shelf { grid-template-columns: 60px 200px minmax(0, 1fr); grid-template-areas: "rail lib play" "time time time"; } .narrow.tuning { grid-template-columns: 60px minmax(0, 1fr); grid-template-areas: "rail play" "time time"; } .narrow.tuning .lib { display: none; }
.narrow .grid:not(.rows) { grid-template-columns: 1fr 1fr; gap: 10px 8px; } .narrow .rail button { padding: 7px 0; font-size: 9.5px; } .narrow .edge { width: 38px; margin-right: 6px; } .narrow .edge span { display: none; } .narrow .tune { width: 218px; } .narrow .room { margin: 8px; } .narrow .above { grid-template-columns: auto 1fr; } .narrow .above .main { grid-column: 2; } .narrow .quick { grid-area: 2 / 1 / 3 / 3; justify-self: center; } .narrow .quick button { padding: 6px 8px; } .narrow .tools { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 2px; } .narrow .tools button { padding: 6px; } .narrow .ends { margin-left: auto; } .narrow .tools hr { margin: 0 2px; } .narrow .ends .slide { width: 70px; }
/* Très étroit : les médias passent au-dessus de l'image. */
.narrow.tiny.shelf:not(.tuning) { grid-template: minmax(0, .55fr) minmax(0, 1fr) minmax(190px, 34%) / 54px minmax(0, 1fr); grid-template-areas: "rail lib" "rail play" "time time"; } .tiny .fold { display: none; }
@container (max-width: 380px) { .quick .loud b { display: none; } .quick .loud .slide { width: 56px; } .quick button { padding: 6px !important; } .quick hr { margin: 0 2px; } }
.film > .dim { grid-column: 1 / -1; grid-row: 1 / -1; }
</style>
