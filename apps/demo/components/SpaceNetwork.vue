<script setup lang="ts">
// La vue d'ensemble d'un projet : ses Spaces en cubes reliés, Knowledge au centre, et ses missions qui circulent.
import { computed, onBeforeUnmount, onMounted, ref, shallowRef, watch } from "vue";
import { height, layout, letters, moves, place, routes, shown, straight, wires as mesh, type Mission, type Spot } from "~/proto/network";
interface Node { k: string; title: string; type: string; ticon: string; open: () => void }
const props = defineProps<{ project: string; spaces: Node[]; missions: Mission[] }>();
// Un Space que personne n'a renommé porte simplement le nom de son type.
const named = computed(() => props.spaces.map((n) => (n.title === `Nouveau ${n.type}` ? { ...n, title: n.type } : n)));
const box = ref<HTMLElement>(), W = ref(0), links = shallowRef<{ from: string; to: string }[]>([]), over = ref(""), on = ref<number | null>(null), tip = ref({ x: 0, y: 0 });
const H = computed(() => height(W.value, named.value.length));
const middle = computed(() => (named.value.find((n) => n.type === "Knowledge") ?? named.value[0])?.k ?? "");
const shape = computed(() => JSON.stringify([named.value.map((n) => [n.k, n.title, n.type]), W.value]));
const spots = shallowRef<Spot[]>([]);
watch(shape, () => { spots.value = W.value ? layout(named.value, middle.value, W.value, H.value) : []; }, { immediate: true });
const spot = computed(() => new Map(spots.value.map((p) => [p.k, p])));
const heart = computed(() => spot.value.get(middle.value));
const cubes = computed(() => named.value.filter((n) => spot.value.has(n.k)).map((n) => ({ ...n, p: spot.value.get(n.k)! })).sort((a, b) => a.p.y - b.p.y));
const dots = computed(() => shown(props.missions, named.value.map((n) => n.k)));
// Une mission qui a lu dans un autre Space est aussi un échange : elle a son lien.
const wires = computed(() => routes(mesh(named.value.map((n) => n.k), middle.value, [...links.value, ...dots.value.filter((m) => m.other).map((m) => ({ from: m.other, to: m.space }))]), spots.value, W.value)
  .map((w) => ({ ...w, d: `M${w.path.map((p) => `${p.x.toFixed(1)} ${p.y.toFixed(1)}`).join("L")}`, mid: straight(w.path), end: w.path[w.path.length - 1]! })));
const roads = computed(() => new Map(wires.value.flatMap((w) => [[`${w.a}|${w.b}`, w.path] as const, [`${w.b}|${w.a}`, [...w.path].reverse()] as const])));
const most = computed(() => letters(W.value, named.value.length));
const held = computed(() => dots.value.find((m) => m.id === on.value));
const lit = (k: string) => (held.value ? k === held.value.space || k === held.value.other : !over.value || k === over.value || wires.value.some((w) => w.real && ((w.a === k && w.b === over.value) || (w.b === k && w.a === over.value))));
const wireLit = (w: { a: string; b: string }) => (held.value ? !!held.value.other && [held.value.space, held.value.other].sort().join() === [w.a, w.b].sort().join() : !!over.value && (w.a === over.value || w.b === over.value));

// Les points bougent sans repasser par Vue : une image à la fois, sauf celui que la souris tient.
const marks = new Map<number, SVGGElement>(), ages = new Map<number, number>();
const calm = matchMedia("(prefers-reduced-motion: reduce)");
let frame = 0, last = 0;
function put(m: (typeof dots.value)[number]) {
  const home = spot.value.get(m.space);
  if (!home) return;
  const p = place(m, ages.get(m.id) ?? 0, home, roads.value.get(`${m.other}|${m.space}`));
  marks.get(m.id)?.setAttribute("transform", `translate(${p.x.toFixed(1)} ${p.y.toFixed(1)})`);
  if (on.value === m.id && (tip.value.x !== p.x || tip.value.y !== p.y)) tip.value = p;
}
function step(now: number) {
  const dt = Math.min(0.1, (now - last) / 1000), going = dots.value.filter(moves);
  last = now;
  for (const m of going) { if (on.value !== m.id) ages.set(m.id, (ages.get(m.id) ?? 0) + dt); put(m); }
  // Rien ne circule : on n'occupe pas la machine.
  frame = going.length && !calm.matches ? requestAnimationFrame(step) : 0;
}
watch([dots, roads, on], () => { dots.value.forEach(put); if (!frame) frame = requestAnimationFrame(step); }, { flush: "post" });
const keepMark = (id: number) => (el: any) => { if (el) marks.set(id, el); else marks.delete(id); };
const face = (s: number, side: string) => ({ top: `0,${-s} ${s},${-s / 2} 0,0 ${-s},${-s / 2}`, left: `${-s},${-s / 2} 0,0 0,${s} ${-s},${s / 2}`, right: `${s},${-s / 2} 0,0 0,${s} ${s},${s / 2}` })[side];
const short = (t: string, n: number) => (t.length > n ? `${t.slice(0, n - 1)}…` : t);
const load = async () => { const p = props.project, r = await $fetch<any[]>("/api/ui/graph", { query: { project: p } }).catch(() => []); if (p === props.project) links.value = r; };
watch(() => [props.project, props.missions.length], load);
let size: ResizeObserver;
onMounted(() => { load(); size = new ResizeObserver(([e]) => { W.value = Math.round(e!.contentRect.width); }); size.observe(box.value!); });
onBeforeUnmount(() => { size?.disconnect(); cancelAnimationFrame(frame); });
</script>
<template>
  <div ref="box" class="reseau" :style="{ height: H + 'px' }">
    <svg v-if="W" :width="W" :height="H" role="group" aria-label="Réseau des Spaces">
      <defs>
        <linearGradient id="rs-haut" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#C7C4DE" stop-opacity=".58" /><stop offset="1" stop-color="#A9A6C6" stop-opacity=".34" /></linearGradient>
        <linearGradient id="rs-gauche" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#A9A6C6" stop-opacity=".4" /><stop offset="1" stop-color="#8C89A8" stop-opacity=".18" /></linearGradient>
        <linearGradient id="rs-droite" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#6F6C8C" stop-opacity=".5" /><stop offset="1" stop-color="#6F6C8C" stop-opacity=".24" /></linearGradient>
        <linearGradient id="rs-haut-c" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#D9D5FF" stop-opacity=".62" /><stop offset="1" stop-color="#7B6EF6" stop-opacity=".4" /></linearGradient>
        <linearGradient id="rs-gauche-c" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#7B6EF6" stop-opacity=".5" /><stop offset="1" stop-color="#7B6EF6" stop-opacity=".16" /></linearGradient>
        <linearGradient id="rs-droite-c" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#7B6EF6" stop-opacity=".36" /><stop offset="1" stop-color="#7B6EF6" stop-opacity=".1" /></linearGradient>
        <radialGradient id="rs-lueur"><stop offset="0" stop-color="#7B6EF6" stop-opacity=".3" /><stop offset="1" stop-color="#7B6EF6" stop-opacity="0" /></radialGradient>
      </defs>
      <circle v-if="heart" :cx="heart.x" :cy="heart.y" :r="heart.s * 3.2" fill="url(#rs-lueur)" />
      <g v-for="c in cubes" :key="c.k" :class="['cube', { centre: c.k === middle, pale: !lit(c.k) }]" :transform="`translate(${c.p.x} ${c.p.y})`" role="button" tabindex="0" :aria-label="`Ouvrir ${c.title}, ${c.type}`"
        @mouseenter="over = c.k" @mouseleave="over = ''" @focus="over = c.k" @blur="over = ''" @click="c.open()" @keydown.enter="c.open()" @keydown.space.prevent="c.open()">
        <path class="dos" :d="`M0 0V${-c.p.s}M0 0L${c.p.s} ${c.p.s / 2}M0 0L${-c.p.s} ${c.p.s / 2}`" />
        <polygon v-for="(f, i) in ['left', 'right', 'top']" :key="f" :points="face(c.p.s, f)" :fill="`url(#rs-${['gauche', 'droite', 'haut'][i]}${c.k === middle ? '-c' : ''})`" />
        <svg :x="-c.p.s * 0.3" :y="-c.p.s * 0.8" :width="c.p.s * 0.6" :height="c.p.s * 0.6" viewBox="0 0 24 24" class="signe"><path :d="c.ticon" /></svg>
        <rect class="nom" :x="-c.p.w / 2" :y="-c.p.s - (c.title === c.type ? 27 : 38)" :width="c.p.w" :height="c.title === c.type ? 22 : 34" rx="7" />
        <text v-if="c.title !== c.type" :y="-c.p.s - 24">{{ short(c.title, most) }}</text><text :y="-c.p.s - (c.title === c.type ? 12 : 10)" :class="{ genre: c.title !== c.type }">Space {{ c.type }}</text>
      </g>
      <g v-for="w in wires" :key="`${w.a}|${w.b}`" :class="['fil', { vrai: w.real, vif: wireLit(w) }]">
        <path :d="w.d" /><circle :cx="w.path[0]!.x" :cy="w.path[0]!.y" r="2.6" /><circle :cx="w.end.x" :cy="w.end.y" r="2.6" />
        <path v-if="w.real" class="sens" :d="w.both ? 'M-1 -4L-7 0L-1 4zM1 -4L7 0L1 4z' : 'M-4 -4.5L4 0L-4 4.5z'" :transform="`translate(${w.mid.x} ${w.mid.y}) rotate(${w.mid.turn})`" />
      </g>
      <g v-for="m in dots" :key="m.id" :ref="keepMark(m.id)" :class="['point', m.key, { dedans: !m.other }]" role="button" tabindex="0" :aria-label="`${m.task}, ${m.state}`" @mouseenter="on = m.id" @mouseleave="on = null" @focus="on = m.id" @blur="on = null" @click="m.open()" @keydown.enter="m.open()" @keydown.space.prevent="m.open()">
        <circle :r="m.other ? 13 : 8" fill="transparent" /><circle class="halo" :r="m.other ? 9 : 6.5" /><circle class="grain" :r="(m.other ? 4.5 : 3.4) + (on === m.id ? 1.5 : 0)" />
      </g>
    </svg>
    <div v-if="held" class="bulle" role="status" :style="{ left: Math.min(W - 136, Math.max(136, tip.x)) + 'px', top: tip.y + (tip.y > 130 ? -16 : 16) + 'px', transform: `translate(-50%, ${tip.y > 130 ? '-100%' : '0'})` }">
      <b>{{ short(held.task, 130) }}</b><span>{{ held.state }} · {{ held.when }}</span><span>{{ held.who }}</span><span v-if="held.other">A lu dans {{ named.find((n) => n.k === held!.other)?.title }}</span>
    </div>
  </div>
</template>
<style scoped>
.reseau { position: relative; width: 100%; user-select: none; } svg { display: block; overflow: visible; }
.fil { pointer-events: none; transition: opacity .2s; opacity: .5; } .fil path { fill: none; stroke: #6F6C8C; stroke-width: 1.3; stroke-linejoin: round; } .fil circle { fill: #8C89A8; }
.fil.vrai { opacity: 1; } .fil.vrai path { stroke: #7B6EF6; stroke-width: 1.7; } .fil.vrai circle { fill: #A79EFA; } .fil .sens { fill: #A79EFA; stroke: none; } .fil.vif { opacity: 1; } .fil.vif path { stroke: #A79EFA; } .fil.vif .sens { stroke: none; }
.nom { fill: #151423; stroke: #3A3658; stroke-width: 1; } .centre .nom { fill: #252238; stroke: #7B6EF6; stroke-opacity: .6; }
.cube { cursor: pointer; outline: none; transition: opacity .2s; } .cube.pale { opacity: .35; }
.cube polygon { stroke: #C7C4DE; stroke-opacity: .38; stroke-width: 1; stroke-linejoin: round; } .cube.centre polygon { stroke: #D9D5FF; stroke-opacity: .7; } .cube:hover polygon, .cube:focus-visible polygon { stroke: #FFFFFF; stroke-opacity: .9; }
.dos { stroke: #C7C4DE; stroke-opacity: .16; fill: none; } .signe { fill: none; stroke: #E8E6F5; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; opacity: .85; }
text { text-anchor: middle; font-size: 12.5px; font-weight: 600; fill: #E8E6F5; } .genre { font-size: 11px; font-weight: 400; fill: #A9A6C6; }
.point { cursor: pointer; outline: none; } .grain { fill: #A79EFA; } .halo { fill: #7B6EF6; opacity: .22; } .done .grain { fill: #8C89A8; } .done .halo { opacity: 0; } .wait .grain, .block .grain { fill: #FFFFFF; } .doing .halo { animation: bat 1.1s ease-in-out infinite; } .dedans.done .grain { fill: #C7C4DE; } .wait .halo, .block .halo { fill: #FFFFFF; animation: bat 1.8s ease-in-out infinite; }
.point:hover .grain, .point:focus .grain { fill: #D9D5FF; } .point:hover .halo, .point:focus .halo { opacity: .4; }
@keyframes bat { 50% { opacity: .05; } } @media (prefers-reduced-motion: reduce) { .halo { animation: none !important; } }
.bulle { position: absolute; z-index: 5; width: 250px; box-sizing: border-box; display: flex; flex-direction: column; gap: 4px; padding: 11px 13px; border-radius: 12px; background: #252238; box-shadow: 0 10px 30px rgba(0,0,0,.5); pointer-events: none; font-size: 12px; color: #A9A6C6; line-height: 1.4; } .bulle b { font-size: 13.5px; font-weight: 600; color: #E8E6F5; }
</style>
