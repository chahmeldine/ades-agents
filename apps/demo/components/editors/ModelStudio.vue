<script setup lang="ts">
// L'atelier 3D : à gauche les dimensions, les matières et le code ; à droite le modèle, ses vues et ses exports.
// Un modèle « .sculta » se règle dans son script ; un .glb, .stl ou .obj se règle ici et s'enregistre en copie.
import { LOCALE } from "~/proto/lang";
import { computed, defineAsyncComponent, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from "vue";
import * as THREE from "three";
import { RoomEnvironment } from "three/examples/jsm/environments/RoomEnvironment.js";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { GLTFExporter } from "three/examples/jsm/exporters/GLTFExporter.js";
import { OBJExporter } from "three/examples/jsm/exporters/OBJExporter.js";
import { STLExporter } from "three/examples/jsm/exporters/STLExporter.js";
import { ViewHelper } from "three/examples/jsm/helpers/ViewHelper.js";
import Ico from "./Ico.vue";
import Slide from "./Slide.vue";
import { matters, painted, resized, sizes, STARTERS, watertight, type Matter, type Size } from "./sculta";
const CodeEditor = defineAsyncComponent(() => import("./CodeEditor.vue"));

const props = defineProps<{ ws: any; path: string; at?: number; script?: string; flaw?: string }>();
const emit = defineEmits<{ change: [script: string] }>();
const ws = props.ws, scripted = props.script !== undefined;
const ext = computed(() => props.path.split(".").pop()!.toLowerCase());
const box = ref<HTMLElement | null>(null), frame = ref<HTMLElement | null>(null), note = ref("Ouverture…"), tab = ref("tune"), busy = ref(false), menu = ref(false);

// ——— Le script et ses curseurs.
const code = ref(props.script ?? ""), past = ref<string[]>([]), future = ref<string[]>([]);
let kept = code.value;
const rules = computed(() => sizes(code.value)), groups = computed(() => [...new Set(rules.value.map((s) => s.part))].map((p) => ({ part: p, list: rules.value.filter((s) => s.part === p) })));
const write = (s: string) => { code.value = s; emit("change", s); };
function keep() { if (code.value === kept) return; past.value = [...past.value, kept].slice(-100); future.value = []; kept = code.value; }
function jump(a: typeof past, b: typeof past) { const s = a.value.at(-1); if (s === undefined) return; a.value = a.value.slice(0, -1); b.value = [...b.value, kept]; kept = s; write(s); }
const undo = () => jump(past, future), redo = () => jump(future, past);
/** Ctrl+Z et Ctrl+Y annulent et rétablissent ; l'onglet Code garde les siens. */
function keys(e: KeyboardEvent) {
  if (!(e.ctrlKey || e.metaKey) || (e.target as HTMLElement).closest("textarea, [contenteditable], input:not([type=range])")) return;
  const k = e.key.toLowerCase();
  if (k === "z" || k === "y") { e.preventDefault(); (k === "y" || e.shiftKey ? redo : undo)(); }
}
onMounted(() => window.addEventListener("keydown", keys));
onBeforeUnmount(() => window.removeEventListener("keydown", keys));
// L'étendue d'un curseur reste celle du départ : elle ne bouge pas sous la main.
const spans = new Map<string, [number, number, number]>();
function reach(s: Size) { let r = spans.get(s.key); if (!r) { const top = s.value ? s.value * 2.5 : 10; spans.set(s.key, (r = s.whole ? [1, Math.max(12, Math.round(top)), 1] : [0, Math.ceil(top * 10) / 10, top > 20 ? 0.5 : top > 4 ? 0.1 : 0.01])); } return r; }
const unit = computed(() => (scripted ? /units\(\s*["'](\w+)/.exec(code.value)?.[1] ?? "m" : "mm"));
async function begin(event: Event) {
  const el = event.target as HTMLSelectElement, s = STARTERS[+el.value];
  el.value = "";
  if (!s) return;
  const r = await ws.post("write", { path: ws.dir ? `${ws.dir}/${s[0]}.sculta` : `${s[0]}.sculta`, content: s[1], fresh: true });
  if (r) ws.openFile(r.path);
}

// ——— La scène.
let renderer: THREE.WebGLRenderer | null = null, controls: OrbitControls, helper: ViewHelper, scene: THREE.Scene, camera: THREE.PerspectiveCamera, grid: THREE.GridHelper, outline: THREE.BoxHelper | null = null, eye: ResizeObserver | null = null, raf = 0, k = 0, tall = 1, wideK = 2;
const holder = new THREE.Group(), sized = new THREE.Group(), turned = new THREE.Group(), clockwork = new THREE.Clock(), real = new Map<THREE.Mesh, THREE.Material | THREE.Material[]>();
holder.add(sized.add(turned));
const MODES = [["shaded", "Ombré"], ["clay", "Argile"], ["wire", "Fil de fer"], ["four", "4 vues"], ["plan", "Plan"]], mode = ref("shaded"), light = ref(false), spin = ref(false);
const names = ref<string[]>([]), part = ref(""), hidden = reactive(new Set<string>()), faces = ref(0), closed = ref(false), dims = reactive({ x: 0, y: 0, z: 0 }), factor = reactive({ x: 1, y: 1, z: 1 }), tied = ref(true), touched = ref(false);
const clay = new THREE.MeshStandardMaterial({ color: 0xb9b6cc, roughness: 0.95, side: THREE.DoubleSide }), wire = new THREE.MeshBasicMaterial({ color: 0xa79efa, wireframe: true }), flat = new THREE.MeshBasicMaterial({ color: 0x100f1a, polygonOffset: true, polygonOffsetFactor: 1, polygonOffsetUnits: 1 }), ink = new THREE.LineBasicMaterial({ color: 0xa79efa });
const meshes = () => [...real.keys()], nameOf = (m: THREE.Object3D): string => m.name || (m.parent && m.parent !== turned ? nameOf(m.parent) : "");

async function load(): Promise<THREE.Object3D> {
  const bytes = await (await fetch(`${ws.raw(props.path)}&t=${Date.now()}`)).arrayBuffer(), basic = () => new THREE.MeshStandardMaterial({ color: 0xa79efa, roughness: 0.55, side: THREE.DoubleSide });
  if (ext.value === "stl") return new THREE.Mesh(new STLLoader().parse(bytes), basic());
  if (ext.value === "obj") { const o = new OBJLoader().parse(new TextDecoder().decode(bytes)); o.traverse((c) => { if ((c as THREE.Mesh).isMesh) (c as THREE.Mesh).material = basic(); }); return o; }
  return (await new GLTFLoader().parseAsync(bytes, "")).scene;
}
let turnNo = 0;
async function show() {
  if (!props.path) { note.value = props.flaw ? "" : "Fabrication du modèle…"; return; }
  const mine = ++turnNo;
  try {
    const model = await load();
    if (mine !== turnNo || !renderer) return;
    meshes().forEach((m) => m.geometry.dispose());
    turned.clear(); real.clear();
    turned.add(model);
    // Un .stl est posé sur Z, comme dans un logiciel d'impression.
    if (ext.value === "stl") model.rotation.x = -Math.PI / 2;
    let n = 0;
    model.traverse((c) => { const m = c as THREE.Mesh; if (!m.isMesh) return; n++; real.set(m, m.material); if (!nameOf(m)) m.name = `Partie ${n}`; });
    names.value = [...new Set(meshes().map(nameOf))];
    if (!names.value.includes(part.value)) part.value = "";
    paint();
    place();
    note.value = "";
  } catch (e: any) { if (mine === turnNo) note.value = `Ce modèle 3D ne s'ouvre pas : ${e.message}`; }
}
/** Pose le modèle sur la grille, au centre, et le mesure. */
function place(fit = !k) {
  sized.scale.set(factor.x, factor.y, factor.z);
  holder.scale.setScalar(1); holder.position.set(0, 0, 0);
  holder.updateMatrixWorld(true);
  const b = new THREE.Box3().setFromObject(holder), s = b.getSize(new THREE.Vector3()), c = b.getCenter(new THREE.Vector3());
  Object.assign(dims, { x: s.x, y: s.y, z: s.z });
  if (fit) k = 2 / (Math.max(s.x, s.y, s.z) || 1);
  holder.scale.setScalar(k);
  holder.position.set(-c.x * k, -b.min.y * k, -c.z * k);
  holder.updateMatrixWorld(true);
  tall = s.y * k; wideK = Math.max(s.x, s.y, s.z) * k;
  const v = new THREE.Vector3();
  let good = true, sum = 0;
  for (const m of meshes()) {
    const g = m.geometry, pos = g.attributes.position!, idx = g.index, count = idx?.count ?? pos.count, flatList = new Float32Array(count * 3);
    for (let i = 0; i < count; i++) { v.fromBufferAttribute(pos, idx ? idx.getX(i) : i); flatList.set([v.x, v.y, v.z], i * 3); }
    // La maille est comparée à une taille de 1, quelle que soit l'unité du fichier.
    g.computeBoundingSphere();
    const r = g.boundingSphere?.radius || 1;
    if (count / 3 < 400_000) good &&= watertight(flatList.map((x) => x / r)); else good = false;
    sum += count / 3;
  }
  faces.value = Math.round(sum); closed.value = good && sum > 0;
  if (fit && controls) view("iso");
  mark();
}
function paint() {
  for (const [m, was] of real) {
    m.visible = !hidden.has(nameOf(m));
    m.children.filter((c) => c.userData.ink).forEach((c) => { m.remove(c); (c as THREE.LineSegments).geometry.dispose(); });
    m.material = mode.value === "clay" ? clay : mode.value === "wire" ? wire : mode.value === "plan" ? flat : was;
    if (mode.value === "plan") { const l = new THREE.LineSegments(new THREE.EdgesGeometry(m.geometry, 20), ink); l.userData.ink = true; m.add(l); }
  }
  flat.color.set(light.value ? 0xf3f2fa : 0x100f1a); ink.color.set(light.value ? 0x4d4589 : 0xa79efa);
  const back = new THREE.Color(light.value ? 0xe4e2f0 : mode.value === "plan" ? 0x100f1a : 0x0b0a12);
  if (scene) { scene.background = back; scene.fog = new THREE.Fog(back, 9, 26); const g = grid.material as THREE.LineBasicMaterial; g.color.set(light.value ? 0xb5b0d8 : 0x3a3468); }
  mark();
}
/** Un cadre autour de la pièce choisie. */
function mark() {
  if (!scene) return;
  if (outline) { scene.remove(outline); outline.dispose(); outline = null; }
  const m = part.value && meshes().find((x) => nameOf(x) === part.value && x.visible);
  if (m) scene.add((outline = new THREE.BoxHelper(m, 0xd9d5ff)));
}
watch([mode, light, hidden], () => paint(), { deep: true });
watch(part, mark);
watch(() => [props.path, props.at], () => show());
watch(() => props.flaw, (f) => { if (f && !props.path) note.value = ""; });
const VIEWS: Record<string, [number, number, number]> = { iso: [1.1, 0.85, 1.35], front: [0, 0, 1], side: [1, 0, 0], top: [0, 1, 0.0001] };
function view(which: string) {
  const d = new THREE.Vector3(...VIEWS[which]!).normalize().multiplyScalar((wideK * 1.25 + 1.3) * Math.max(1, 1.15 / (box.value!.clientWidth / (box.value!.clientHeight || 1))));
  controls.target.set(0, tall / 2, 0);
  camera.position.copy(d.add(controls.target));
  controls.update();
}
function zoom(f: number) { camera.position.sub(controls.target).multiplyScalar(f).add(controls.target); }
function render() {
  const el = box.value!, w = el.clientWidth, h = el.clientHeight;
  renderer!.setScissorTest(false);
  renderer!.setViewport(0, 0, w, h);
  if (mode.value !== "four") { camera.aspect = w / h; camera.updateProjectionMatrix(); renderer!.autoClear = true; renderer!.render(scene, camera); renderer!.autoClear = false; helper.render(renderer!); return; }
  renderer!.autoClear = true;
  renderer!.setScissorTest(true);
  const half = [w / 2, h / 2] as const, reachK = wideK * 0.75, a = half[0] / half[1];
  ([["top", 0, 1], ["iso", 1, 1], ["front", 0, 0], ["side", 1, 0]] as const).forEach(([name, x, y]) => {
    renderer!.setViewport(x * half[0], y * half[1], half[0] - 1, half[1] - 1);
    renderer!.setScissor(x * half[0], y * half[1], half[0] - 1, half[1] - 1);
    if (name === "iso") { camera.aspect = a; camera.updateProjectionMatrix(); renderer!.render(scene, camera); return; }
    const o = new THREE.OrthographicCamera(-reachK * Math.max(1, a), reachK * Math.max(1, a), reachK * Math.max(1, 1 / a), -reachK * Math.max(1, 1 / a), 0.01, 50);
    o.position.set(...VIEWS[name]!).multiplyScalar(6).add(controls.target);
    o.lookAt(controls.target);
    renderer!.render(scene, o);
  });
}
let down = [0, 0];
function click(e: PointerEvent) {
  if (Math.hypot(e.clientX - down[0]!, e.clientY - down[1]!) > 4 || mode.value === "four") return;
  if (helper.handleClick(e)) return;
  const r = box.value!.getBoundingClientRect(), ray = new THREE.Raycaster();
  ray.setFromCamera(new THREE.Vector2(((e.clientX - r.left) / r.width) * 2 - 1, 1 - ((e.clientY - r.top) / r.height) * 2), camera);
  const hit = ray.intersectObjects(meshes().filter((m) => m.visible), false)[0];
  part.value = hit ? nameOf(hit.object) : "";
}

// ——— Matières.
const finishes: [string, Partial<Matter>][] = [["Mat", { metallic: 0, roughness: 0.9, alpha: 1 }], ["Satiné", { metallic: 0, roughness: 0.4, alpha: 1 }], ["Métal", { metallic: 1, roughness: 0.3, alpha: 1 }], ["Verre", { metallic: 0, roughness: 0.08, alpha: 0.35 }]];
const SWATCH = ["#7B6EF6", "#F3EFE6", "#C8362E", "#D9A441", "#2B2B33", "#3E8E6E", "#8A5A35"];
const standard = (m?: THREE.Mesh) => [real.get(m!)].flat()[0] as THREE.MeshStandardMaterial | undefined;
const revision = ref(0);
const matter = computed<Matter>(() => {
  void revision.value;
  const first = scripted ? matters(code.value).find((m) => !part.value || m.part === part.value) : undefined;
  if (first) return first;
  void names.value;
  const m = standard(meshes().find((x) => !part.value || nameOf(x) === part.value)), c = new THREE.Color();
  if (m?.color) c.copy(m.color).convertLinearToSRGB();
  return { part: part.value, color: [c.r, c.g, c.b], metallic: m?.metalness ?? 0, roughness: m?.roughness ?? 0.5, alpha: m?.opacity ?? 1 };
});
const hex = computed(() => `#${matter.value.color.map((c) => Math.round(Math.min(1, Math.max(0, c)) * 255).toString(16).padStart(2, "0")).join("")}`);
const rgb = (h: string) => [1, 3, 5].map((i) => Math.round((parseInt(h.slice(i, i + 2), 16) / 255) * 1000) / 1000) as [number, number, number];
function dye(change: Partial<Matter>, done = true) {
  if (scripted) { write(painted(code.value, part.value, change)); if (done) keep(); return; }
  for (const m of meshes()) if (!part.value || nameOf(m) === part.value) for (const x of [real.get(m)!].flat() as THREE.MeshStandardMaterial[]) {
    if (change.color && x.color) x.color.setRGB(...change.color, THREE.SRGBColorSpace);
    if (change.metallic !== undefined) x.metalness = change.metallic;
    if (change.roughness !== undefined) x.roughness = change.roughness;
    if (change.alpha !== undefined) { x.opacity = change.alpha; x.transparent = change.alpha < 1; }
    x.needsUpdate = true;
  }
  touched.value = true; revision.value++;
}
const hide = () => { if (!part.value) hidden.clear(); else if (!hidden.delete(part.value)) hidden.add(part.value); };

// ——— Dimensions d'un modèle sans script.
const AXES = [["x", "Largeur"], ["z", "Profondeur"], ["y", "Hauteur"]] as const;
const inMm = computed(() => (["stl", "obj"].includes(ext.value) ? 1 : 1000)), scaleUnit = computed(() => ({ m: 1, cm: 100, mm: 1000, um: 1e6, in: 39.3701, ft: 3.28084 } as Record<string, number>)[unit.value] ?? 1000);
const measure = (v: number) => (v * (scripted ? scaleUnit.value : inMm.value)).toLocaleString(LOCALE, { maximumFractionDigits: 1 });
function stretch(axis: "x" | "y" | "z", f: number) { const r = f / factor[axis]; if (tied.value) for (const a of ["x", "y", "z"] as const) factor[a] *= r; else factor[axis] = f; touched.value = true; place(false); }
function turn(axis: "x" | "y") { turned.rotateOnWorldAxis(new THREE.Vector3(axis === "x" ? 1 : 0, axis === "y" ? 1 : 0, 0), Math.PI / 2); touched.value = true; place(true); }

// ——— Enregistrer et exporter.
const stem = computed(() => props.path.split("/").pop()!.replace(/\.[^.]+$/, ""));
async function build(format: string) {
  const whole = new THREE.Group(), copy = sized.clone(true);
  // Les traits du mode « Plan » et les matières d'affichage ne partent pas dans le fichier.
  const source: THREE.Mesh[] = [], twin: THREE.Mesh[] = [];
  sized.traverse((c) => { if ((c as THREE.Mesh).isMesh) source.push(c as THREE.Mesh); });
  copy.traverse((c) => { if ((c as THREE.Mesh).isMesh) twin.push(c as THREE.Mesh); });
  twin.forEach((m, i) => { m.material = real.get(source[i]!)!; m.visible = true; m.children.filter((c) => c.userData.ink).forEach((c) => m.remove(c)); });
  whole.add(copy);
  if (format === "stl") whole.rotation.x = Math.PI / 2;
  whole.updateMatrixWorld(true);
  return format === "stl" ? new STLExporter().parse(whole, { binary: true }) : format === "obj" ? new OBJExporter().parse(whole) : ((await new GLTFExporter().parseAsync(whole, { binary: true })) as ArrayBuffer);
}
const FORMATS = scripted ? ["stl", "3mf", "step", "obj", "usdz"] : ["stl", "obj", "glb"];
async function send(format: string) {
  menu.value = false; busy.value = true; note.value = "";
  try {
    if (scripted) {
      const r = await $fetch<any>("/api/ui/media/sculta", { method: "POST", body: { project: ws.project, space: ws.space, path: props.path.replace(/\.glb$/, ".sculta"), format } });
      await ws.refresh();
      ws.toast(`« ${r.path.split("/").pop()} » est dans le Space`);
    } else { const added = await ws.upload([new File([(await build(format)) as BlobPart], `${stem.value}-modifie.${format}`)]); if (added[0]) { touched.value = false; ws.openFile(added[0]); } }
  } catch (e: any) { ws.toast(e?.data?.message || "L'export a échoué."); } finally { busy.value = false; }
}
function photo() { render(); renderer!.domElement.toBlob(async (b) => { if (b && (await ws.upload([new File([b], `${stem.value || "modele"}-vue.png`, { type: "image/png" })]))[0]) ws.toast("L'image est dans le Space"); }); }
const wide = () => (document.fullscreenElement ? document.exitFullscreen() : frame.value?.requestFullscreen());

onMounted(async () => {
  const el = box.value!;
  renderer = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true });
  renderer.setPixelRatio(Math.min(2, devicePixelRatio));
  el.appendChild(renderer.domElement);
  scene = new THREE.Scene();
  camera = new THREE.PerspectiveCamera(40, 1, 0.01, 100);
  const sun = new THREE.DirectionalLight(0xffffff, 1.8);
  sun.position.set(3, 5, 4);
  camera.add(sun);
  grid = new THREE.GridHelper(40, 160, 0xffffff, 0xffffff);
  grid.position.y = -0.002;
  (grid.material as THREE.LineBasicMaterial).vertexColors = false;
  scene.add(camera, new THREE.AmbientLight(0xffffff, 0.7), grid, holder);
  // Une pièce claire autour du modèle : sans rien à refléter, un métal serait noir.
  const pmrem = new THREE.PMREMGenerator(renderer);
  scene.environment = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
  scene.environmentIntensity = 0.55;
  pmrem.dispose();
  controls = new OrbitControls(camera, renderer.domElement);
  controls.enableDamping = true;
  controls.maxDistance = 25;
  helper = new ViewHelper(camera, renderer.domElement);
  helper.center = controls.target;
  view("iso"); paint();
  eye = new ResizeObserver(() => { renderer?.setSize(el.clientWidth || 1, el.clientHeight || 1); });
  eye.observe(el);
  renderer.domElement.addEventListener("pointerdown", (e) => (down = [e.clientX, e.clientY]));
  renderer.domElement.addEventListener("pointerup", click);
  const loop = () => { raf = requestAnimationFrame(loop); const d = clockwork.getDelta(); if (helper.animating) helper.update(d); else { controls.autoRotate = spin.value; controls.update(); } render(); };
  loop();
  await nextTick();
  await show();
});
onBeforeUnmount(() => { cancelAnimationFrame(raf); turnNo++; eye?.disconnect(); controls?.dispose(); helper?.dispose(); meshes().forEach((m) => m.geometry.dispose()); renderer?.dispose(); renderer = null; });
</script>

<template>
  <div class="atelier" @click="menu = false">
    <aside aria-label="Réglages du modèle">
      <nav><button type="button" :aria-pressed="tab === 'tune'" @click="tab = 'tune'">Personnaliser</button><button v-if="scripted" type="button" :aria-pressed="tab === 'code'" @click="tab = 'code'">Code</button></nav>
      <CodeEditor v-if="tab === 'code'" :text="code" ext="py" @change="(c: string) => { write(c); keep(); }" />
      <div v-else class="in">
        <section v-if="scripted"><h3>Modèle de départ</h3><select aria-label="Commencer un nouveau modèle" @change="begin"><option value="">Commencer un nouveau modèle…</option><option v-for="(s, i) in STARTERS" :key="s[0]" :value="i">{{ s[0] }}</option></select></section>

        <section v-if="scripted"><h3>Dimensions<span><button type="button" title="Annuler" :disabled="!past.length" @click="undo"><Ico name="undo" /></button><button type="button" title="Rétablir" :disabled="!future.length" @click="redo"><Ico name="redo" /></button></span></h3>
          <component :is="g.part ? 'details' : 'div'" v-for="(g, i) in groups" :key="g.part" :open="g.part && i < 2 ? true : undefined"><summary v-if="g.part">{{ g.part }}</summary>
            <label v-for="s in g.list" :key="s.key" class="knob"><span>{{ s.label }}</span><b>{{ s.value.toLocaleString(LOCALE) }}{{ s.whole ? "" : ` ${unit}` }}</b><Slide :min="reach(s)[0]" :max="Math.max(reach(s)[1], s.value)" :step="reach(s)[2]" :value="s.value" @input="write(resized(code, s, +($event.target as HTMLInputElement).value))" @change="keep" /></label>
          </component>
          <p v-if="!rules.length" class="dim">Ce script n'a pas de nombre à régler ici : ouvre l'onglet Code.</p>
        </section>
        <section v-else><h3>Dimensions</h3>
          <label v-for="[a, label] in AXES" :key="a" class="knob"><span>{{ label }}</span><b>{{ measure(dims[a]) }} mm</b><Slide min="0.1" max="3" step="0.01" :value="factor[a]" :origin="1" @input="stretch(a, +($event.target as HTMLInputElement).value)" /></label>
          <label class="tie"><input v-model="tied" type="checkbox" />Garder les proportions</label>
          <div class="line"><button type="button" @click="turn('y')">Pivoter</button><button type="button" @click="turn('x')">Basculer</button></div>
        </section>

        <section><h3>Matière et couleur</h3>
          <select v-model="part" aria-label="Pièce"><option value="">Toutes les pièces</option><option v-for="n in names" :key="n" :value="n">{{ n.replace(/_/g, " ") }}</option></select>
          <div class="colours"><input type="color" :value="hex" aria-label="Couleur" @input="dye({ color: rgb(($event.target as HTMLInputElement).value) }, false)" @change="keep" /><button v-for="c in SWATCH" :key="c" type="button" :style="{ background: c }" :aria-label="`Couleur ${c}`" :aria-pressed="hex.toLowerCase() === c.toLowerCase()" @click="dye({ color: rgb(c) })"></button></div>
          <div class="line four"><button v-for="[label, f] in finishes" :key="label" type="button" :aria-pressed="matter.metallic === f.metallic && matter.alpha === f.alpha && Math.abs(matter.roughness - f.roughness!) < 0.02" @click="dye(f)">{{ label }}</button></div>
          <label class="knob"><span>Rugosité</span><b>{{ Math.round(matter.roughness * 100) }} %</b><Slide min="0" max="1" step="0.01" :value="matter.roughness" @input="dye({ roughness: +($event.target as HTMLInputElement).value }, false)" @change="keep" /></label>
          <label class="knob"><span>Métal</span><b>{{ Math.round(matter.metallic * 100) }} %</b><Slide min="0" max="1" step="0.01" :value="matter.metallic" @input="dye({ metallic: +($event.target as HTMLInputElement).value }, false)" @change="keep" /></label>
          <label class="knob"><span>Opacité</span><b>{{ Math.round(matter.alpha * 100) }} %</b><Slide min="0.05" max="1" step="0.01" :value="matter.alpha" @input="dye({ alpha: +($event.target as HTMLInputElement).value }, false)" @change="keep" /></label>
          <div class="line"><button type="button" :disabled="!part && !hidden.size" @click="hide"><Ico name="eye" />{{ !part ? "Tout afficher" : hidden.has(part) ? "Afficher la pièce" : "Masquer la pièce" }}</button></div>
        </section>
        <button v-if="!scripted" type="button" class="main" :disabled="!touched || busy" @click="send(['stl', 'obj'].includes(ext) ? ext : 'glb')">Enregistrer une copie</button>
      </div>
    </aside>

    <div ref="frame" class="view">
      <div ref="box" class="stage"></div>
      <div class="over top"><div class="seg"><button v-for="[m, label] in MODES" :key="m" type="button" :aria-pressed="mode === m" @click="mode = m!">{{ label }}</button></div>
        <div class="seg"><button v-for="[v, label] in [['iso', 'Iso'], ['front', 'Face'], ['side', 'Côté'], ['top', 'Dessus']]" :key="v" type="button" @click="view(v!)">{{ label }}</button><button type="button" :title="light ? 'Fond sombre' : 'Fond clair'" :aria-pressed="light" @click="light = !light"><Ico name="light" /></button></div></div>
      <p v-if="note" class="note" role="status">{{ note }}</p>
      <p v-if="flaw" class="flaw" role="alert">{{ flaw }}</p>
      <div v-if="mode === 'four'" class="names" aria-hidden="true"><span>Dessus</span><span>Iso</span><span>Face</span><span>Côté</span></div>
      <div class="seg side"><button type="button" title="Tourner tout seul" :aria-pressed="spin" @click="spin = !spin"><Ico name="turn" /></button><button type="button" title="Recentrer" @click="place(true)"><Ico name="home" /></button><button type="button" title="Enregistrer une image de la vue" @click="photo"><Ico name="camera" /></button><button type="button" title="Plein écran" @click="wide"><Ico name="full" /></button><button type="button" title="Zoomer" @click="zoom(0.8)"><Ico name="plus" /></button><button type="button" title="Dézoomer" @click="zoom(1.25)"><Ico name="minus" /></button></div>
      <footer><span v-if="faces" :class="['ok', { no: !closed }]">{{ closed ? "Fermé, prêt à imprimer" : "Maillage ouvert" }}</span><code v-if="faces">{{ measure(dims.x) }} × {{ measure(dims.z) }} × {{ measure(dims.y) }} {{ unit }}</code><span v-if="faces">{{ names.length }} pièce{{ names.length > 1 ? "s" : "" }}</span><span v-if="faces">{{ faces.toLocaleString(LOCALE) }} faces</span>
        <div class="out"><button type="button" :disabled="busy || !faces" @click="send('stl')">.STL</button><button type="button" :disabled="busy || !faces" :aria-expanded="menu" @click.stop="menu = !menu">Exporter</button><div v-if="menu" class="menu"><button v-for="f in FORMATS" :key="f" type="button" @click="send(f)">.{{ f.toUpperCase() }}</button></div></div></footer>
    </div>
  </div>
</template>

<style scoped>
.atelier { position: relative; flex: 1; min-height: 0; display: flex; color: #E8E6F5; font-size: 12.5px; container-type: inline-size; } aside { width: 270px; flex: none; min-height: 0; display: flex; flex-direction: column; background: #151423; border-right: 1px solid #252238; }
button, select, input { font: inherit; color: inherit; } button { border: 0; border-radius: 7px; background: #252238; padding: 6px 10px; cursor: pointer; display: inline-flex; gap: 6px; align-items: center; justify-content: center; } button:hover:not(:disabled) { background: #2F2B4D; } button:disabled { opacity: .35; cursor: default; } button[aria-pressed="true"] { background: #7B6EF6; color: #0B0A12; } select { border: 0; border-radius: 8px; background: #252238; padding: 8px; width: 100%; } input[type="checkbox"] { accent-color: #7B6EF6; }
nav { display: flex; border-bottom: 1px solid #252238; flex: none; } nav button { flex: 1; border-radius: 0; background: none; padding: 11px; color: #8C89A8; } nav button[aria-pressed="true"] { background: none; color: #E8E6F5; font-weight: 600; box-shadow: inset 0 -2px #7B6EF6; }
.in { flex: 1; min-height: 0; overflow: auto; } section { display: flex; flex-direction: column; gap: 9px; padding: 13px 13px 15px; border-bottom: 1px solid #252238; } h3 { margin: 0; display: flex; align-items: center; justify-content: space-between; font: 700 11.5px "DM Sans", sans-serif; letter-spacing: .03em; } h3 button { padding: 3px 5px; background: none; }
details, section > div:not(.line):not(.colours) { display: flex; flex-direction: column; gap: 9px; } summary { cursor: pointer; color: #A9A6C6; margin-bottom: 7px; } .knob { display: grid; grid-template-columns: 1fr auto; gap: 3px 8px; margin-bottom: 4px; } .knob b { font: 12px "DM Mono", monospace; } .knob input { grid-column: 1 / -1; width: 100%; margin: 0; }
.line { display: flex; flex-wrap: wrap; gap: 6px; } .line button { flex: 1; } .four button { flex: 1 1 40%; } .tie { display: flex; gap: 6px; align-items: center; color: #A9A6C6; } .colours { display: flex; flex-wrap: wrap; gap: 7px; align-items: center; } .colours button { flex: none; width: 22px; height: 22px; padding: 0; border-radius: 50%; } .colours button[aria-pressed="true"] { outline: 2px solid #fff; outline-offset: 2px; } .colours input { width: 32px; height: 24px; padding: 0; border: 0; background: none; }
.main { margin: 13px; width: calc(100% - 26px); background: #7B6EF6; color: #0B0A12; font-weight: 700; padding: 9px; } .dim { margin: 0; color: #8C89A8; }
.view { flex: 1; min-width: 0; position: relative; display: flex; flex-direction: column; background: #0B0A12; } .stage { flex: 1; min-height: 0; overflow: hidden; } .stage :deep(canvas) { display: block; touch-action: none; }
.over.top { position: absolute; top: 9px; left: 9px; right: 9px; display: flex; flex-wrap: wrap; justify-content: space-between; gap: 6px; pointer-events: none; } .seg { display: flex; gap: 2px; padding: 3px; border-radius: 9px; background: rgba(21,20,35,.92); pointer-events: auto; } .seg button { background: none; padding: 5px 9px; } .seg button:hover { background: #2F2B4D; } .seg button[aria-pressed="true"] { background: #7B6EF6; }
.side { position: absolute; left: 9px; top: 50%; transform: translateY(-50%); flex-direction: column; } .note { position: absolute; inset: 45% 0 auto; margin: 0; text-align: center; color: #A9A6C6; } .flaw { position: absolute; left: 9px; right: 9px; bottom: 96px; margin: 0; max-height: 30%; overflow: auto; padding: 10px 12px; border-radius: 9px; white-space: pre-wrap; font: 12px "DM Mono", monospace; color: #D9D5FF; background: #2F2B4D; }
.names { position: absolute; inset: 52px 0 41px; display: grid; grid-template: 1fr 1fr / 1fr 1fr; pointer-events: none; color: #8C89A8; } .names span { padding: 6px 12px; border: 1px solid #252238; }
footer { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 14px; padding: 7px 10px; background: #151423; color: #A9A6C6; } footer code { padding: 4px 8px; border-radius: 6px; background: #252238; font: 12px "DM Mono", monospace; color: #E8E6F5; } .ok::before { content: "● "; color: #7B6EF6; } .no::before { content: "○ "; } .out { position: relative; margin-left: auto; display: flex; gap: 6px; } .menu { position: absolute; right: 0; bottom: calc(100% + 8px); display: flex; flex-direction: column; gap: 2px; padding: 5px; border-radius: 9px; background: #252238; box-shadow: 0 8px 24px rgba(0,0,0,.5); }
@container (max-width: 640px) { aside { width: 205px; } .seg button { padding: 5px 6px; } }
/* Très étroit : la vue passe au-dessus des réglages. */
@container (max-width: 440px) { aside { position: absolute; inset: 52% 0 0; width: auto; border-right: 0; } .view { height: 52%; align-self: flex-start; } .over.top .seg { flex-wrap: wrap; } .side { top: 84px; transform: none; flex-direction: row; } }
</style>
