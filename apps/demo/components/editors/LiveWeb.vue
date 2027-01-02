<script setup lang="ts">
// Un vrai navigateur dans le widget : Chrome tourne à côté d'ADÈS, son image s'affiche ici, ta souris et ton clavier y vont.
// Le mode pilote s'en sert pour cliquer et remplir, comme toi.
import { computed, markRaw, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { PAGE, type Act, type Site, type Spot } from "~/proto/pilot";
import { combo, mods, stroke } from "~/proto/site";

const props = defineProps<{ ws: any; url: string; width: number; height: number; scale: number }>();
const emit = defineEmits<{ at: [page: { url: string; title: string; loading: boolean }]; fail: [why: string] }>();
const at = { project: props.ws.project, space: props.ws.space };
const canvas = ref<HTMLCanvasElement>(), keys = ref<HTMLTextAreaElement>(), note = ref(""), list = ref<{ x: number; y: number; w: number; on: number; options: string[] } | null>(null);
const ask = (body: object) => $fetch<any>("/api/ui/web", { method: "POST", body: { ...at, ...body } });
const size = () => ({ w: Math.round(props.width), h: Math.round(props.height), scale: Math.min(2, (window.devicePixelRatio || 1)) });
// Les gestes partent dans l'ordre : un clic n'arrive jamais avant le mouvement qui le précède.
let line: Promise<any> = Promise.resolve(), alive = true, opened = false;
const send = (body: object) => (line = line.then(() => ask(body)).catch((e) => { note.value = e?.data?.message ?? ""; }));

let n = 0, turn = 0;
async function watchPage() {
  const mine = ++turn;
  while (alive && mine === turn) {
    try {
      const r = await fetch(`/api/ui/web/frame?${new URLSearchParams({ ...at, after: String(n) })}`);
      if (!r.ok) throw new Error(String(r.status));
      const page = JSON.parse(new TextDecoder().decode(Uint8Array.from(atob(r.headers.get("x-page")!), (c) => c.charCodeAt(0))));
      if (mine !== turn) return;
      n = page.n;
      if (page.closed) { opened = false; n = 0; note.value = "Le navigateur s'est endormi. Clique pour le rouvrir."; return; }
      const blob = await r.blob();
      if (blob.size && canvas.value) {
        const image = await createImageBitmap(blob), c = canvas.value;
        if (c.width !== image.width || c.height !== image.height) { c.width = image.width; c.height = image.height; }
        c.getContext("2d")!.drawImage(image, 0, 0); image.close();
      }
      note.value = page.said;
      if (/^https?:/.test(page.url)) emit("at", page);
    } catch { if (mine !== turn) return; await new Promise((r) => setTimeout(r, 1000)); if (!opened) return; }
  }
}
async function open() {
  note.value = "";
  try { await ask({ op: "open", url: props.url, ...size() }); opened = true; void watchPage(); }
  catch (e: any) { note.value = e?.data?.message ?? "Le navigateur ne répond pas."; if (!opened) emit("fail", note.value); else void watchPage(); }
}
let first: Promise<void>;
watch(() => props.url, () => (first = open()));
let wait: ReturnType<typeof setTimeout>;
watch(() => [props.width, props.height], () => { clearTimeout(wait); wait = setTimeout(() => opened && send({ op: "size", ...size() }), 150); });

const spot = (e: MouseEvent) => { const r = canvas.value!.getBoundingClientRect(); return { x: ((e.clientX - r.left) / r.width) * props.width, y: ((e.clientY - r.top) / r.height) * props.height }; };
const BUTTONS = ["left", "middle", "right"];
let moved = 0;
function move(e: PointerEvent) { if (!opened || performance.now() - moved < 30) return; moved = performance.now(); void send({ op: "mouse", kind: "move", ...spot(e), button: e.buttons & 1 ? "left" : "", mods: mods(e) }); }
async function down(e: PointerEvent) {
  if (!opened) { first = open(); return; }
  list.value = null; canvas.value!.setPointerCapture(e.pointerId);
  void nextTick(() => keys.value?.focus({ preventScroll: true }));
  const r = await send({ op: "mouse", kind: "down", ...spot(e), button: BUTTONS[e.button] ?? "left", count: Math.min(3, e.detail || 1), mods: mods(e) });
  if (r?.list) list.value = r.list;
}
const up = (e: PointerEvent) => { if (opened && !list.value) void send({ op: "mouse", kind: "up", ...spot(e), button: BUTTONS[e.button] ?? "left", count: Math.min(3, e.detail || 1), mods: mods(e) }); };
const wheel = (e: WheelEvent) => { list.value = null; if (opened) void send({ op: "wheel", ...spot(e), dx: e.deltaX, dy: e.deltaMode ? e.deltaY * 40 : e.deltaY }); };
function pick(index: number) { list.value = null; void send({ op: "pick", index }); keys.value?.focus(); }

async function press(e: KeyboardEvent) {
  if (e.isComposing || e.key === "Dead" || e.key === "Process" || ["Shift", "Control", "Alt", "Meta", "AltGraph"].includes(e.key)) return;
  const c = (e.ctrlKey || e.metaKey) && !e.getModifierState("AltGraph"), k = e.key.toLowerCase();
  if (c && k === "v") return;   // le collage arrive par son propre événement
  e.preventDefault(); e.stopPropagation();
  if (c && (k === "c" || k === "x")) { const r = await ask({ op: "copy" }).catch(() => null); if (r?.text) await navigator.clipboard?.writeText(r.text).catch(() => {}); if (k === "c") return; }
  void send(stroke(e));
}
const paste = (e: ClipboardEvent) => { e.preventDefault(); const text = e.clipboardData?.getData("text/plain"); if (text) void send({ op: "text", text }); };
/** Accents composés et dictée : le texte arrive d'un bloc. */
const composed = () => { const t = keys.value!; if (t.value) void send({ op: "text", text: t.value }); t.value = ""; };
const input = (e: Event) => { if (!(e as InputEvent).isComposing) composed(); };

const site: Site = markRaw({
  box: () => canvas.value,
  async look() {
    await first; await line;
    if (!opened) return null;
    const r = await ask({ op: "look" }).catch(() => null);
    if (!r?.items) return null;
    return { ...r, items: [{ id: PAGE, kind: "page entière", label: r.title || "Page", value: r.more ? "la suite est plus bas" : "bas de la page", x: props.width / 2, y: props.height / 2, sends: false, free: true }, ...r.items] };
  },
  async show(s: Spot) {
    const at = s.id === PAGE ? s : await ask({ op: "show", id: s.id }).catch(() => null), r = canvas.value?.getBoundingClientRect();
    return at && r ? { x: r.left + (at.x / props.width) * r.width, y: r.top + (at.y / props.height) * r.height } : null;
  },
  async act(id: number, a: Act) {
    if (id !== PAGE) return (await ask({ op: "act", id, do: a.do, text: a.text ?? "", dx: a.dx ?? 0, dy: a.dy ?? 0 })).done;
    if (a.do !== "scroll") return "vise un élément de la page, pas la page entière";
    await ask({ op: "wheel", x: props.width / 2, y: props.height / 2, dx: a.dx ?? 0, dy: a.dy ?? 400 });
    return "défilement fait";
  },
  async key(text: string) { await ask(combo(text)); return `touche ${text}`; },
});
onMounted(() => { first = open(); props.ws.site = site; });
onBeforeUnmount(() => { alive = false; clearTimeout(wait); if (props.ws.site === site) props.ws.site = null; });
defineExpose({ visit: () => (first = open()), back: () => send({ op: "back" }), forward: () => send({ op: "forward" }), reload: () => (opened ? send({ op: "reload" }) : open()) });
const menu = computed(() => list.value && { left: `${(list.value.x / props.width) * 100}%`, top: `${Math.min(80, (list.value.y / props.height) * 100)}%`, minWidth: `${(list.value.w / props.width) * 100}%` });
</script>
<template>
  <div class="live">
    <canvas ref="canvas" role="img" aria-label="Page du site" @pointermove="move" @pointerdown.prevent="down" @pointerup="up" @wheel.prevent="wheel" @contextmenu.prevent></canvas>
    <textarea ref="keys" aria-label="Clavier de la page" autocomplete="off" autocapitalize="off" spellcheck="false" @keydown="press" @paste="paste" @compositionend="composed" @input="input"></textarea>
    <div v-if="list" class="list" :style="menu!" role="listbox"><button v-for="(o, i) in list.options" :key="i" type="button" role="option" :aria-selected="i === list.on" :class="{ on: i === list.on }" @click="pick(i)">{{ o || " " }}</button></div>
    <p v-if="note" role="status">{{ note }}</p>
  </div>
</template>
<style scoped>
.live { position: relative; width: 100%; height: 100%; background: #fff; }
canvas { display: block; width: 100%; height: 100%; outline: none; touch-action: none; }
textarea { position: absolute; left: 0; bottom: 0; width: 1px; height: 1px; opacity: 0; border: 0; padding: 0; resize: none; pointer-events: none; }
.list { position: absolute; max-height: 45%; overflow: auto; display: flex; flex-direction: column; padding: 4px; border-radius: 8px; background: #1C1A2E; box-shadow: 0 10px 30px rgba(0, 0, 0, .45); }
.list button { border: 0; border-radius: 6px; padding: 6px 10px; background: transparent; color: #E8E6F5; font: 13px "DM Sans", sans-serif; text-align: left; cursor: pointer; white-space: nowrap; } .list button:hover, .list .on { background: #7B6EF6; color: #0B0A12; }
p { position: absolute; left: 50%; bottom: 12px; transform: translateX(-50%); margin: 0; max-width: 90%; padding: 7px 12px; border-radius: 9px; background: #1C1A2E; color: #E8E6F5; font-size: 13px; pointer-events: none; }
</style>
