<script setup lang="ts">
// Un modèle 3D (.obj, .stl, .glb, .gltf) : on le regarde, on le tourne, on change sa taille et on enregistre une copie.
import { onBeforeUnmount, onMounted, ref } from "vue";
import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { GLTFExporter } from "three/examples/jsm/exporters/GLTFExporter.js";
import { OBJExporter } from "three/examples/jsm/exporters/OBJExporter.js";
import { STLExporter } from "three/examples/jsm/exporters/STLExporter.js";
const props = defineProps<{ ws: any; path: string }>();
const box = ref<HTMLElement | null>(null), note = ref("Ouverture…"), wire = ref(false), count = ref("");

const material = new THREE.MeshStandardMaterial({ color: 0xa79efa, roughness: 0.6, side: THREE.DoubleSide });
let renderer: THREE.WebGLRenderer | null = null, controls: OrbitControls | null = null, frame = 0, observer: ResizeObserver | null = null, model: THREE.Object3D | null = null;

async function read(): Promise<THREE.Object3D> {
  const bytes = await (await fetch(props.ws.raw(props.path))).arrayBuffer(), ext = props.path.split(".").pop()!.toLowerCase();
  if (ext === "stl") return new THREE.Mesh(new STLLoader().parse(bytes), material);
  if (ext === "obj") {
    const o = new OBJLoader().parse(new TextDecoder().decode(bytes));
    o.traverse((c) => { if ((c as THREE.Mesh).isMesh) (c as THREE.Mesh).material = material; });
    return o;
  }
  return (await new GLTFLoader().parseAsync(bytes, "")).scene;
}
const meshes = () => { const list: THREE.Mesh[] = []; model?.traverse((c) => { if ((c as THREE.Mesh).isMesh) list.push(c as THREE.Mesh); }); return list; };
const turnX = ref(0), turnY = ref(0), factor = ref(1);
let holder: THREE.Group | null = null;
function turn(axis: "x" | "y") {
  const angle = axis === "x" ? turnX : turnY;
  angle.value = (angle.value + 90) % 360;
  holder!.rotation.set(THREE.MathUtils.degToRad(turnX.value), THREE.MathUtils.degToRad(turnY.value), 0);
}
// La copie repart du fichier d'origine : l'affichage, ramené à la taille de la vue, n'est pas exporté.
async function save() {
  const original = await read(), whole = new THREE.Group();
  whole.add(original);
  whole.rotation.set(THREE.MathUtils.degToRad(turnX.value), THREE.MathUtils.degToRad(turnY.value), 0);
  whole.scale.setScalar(factor.value > 0 ? factor.value : 1);
  whole.updateMatrixWorld(true);
  const source = props.path.split(".").pop()!.toLowerCase(), ext = source === "stl" || source === "obj" ? source : "glb";
  const data: any = ext === "stl" ? new STLExporter().parse(whole, { binary: true })
    : ext === "obj" ? new OBJExporter().parse(whole)
    : await new GLTFExporter().parseAsync(whole, { binary: true });
  const name = props.path.split("/").pop()!.replace(/\.[^.]+$/, "") + "-modifie." + ext;
  const added = await props.ws.upload([new File([data], name)]);
  if (added[0]) props.ws.openFile(added[0]);
}
function wireframe() {
  wire.value = !wire.value;
  for (const m of meshes()) for (const x of [m.material].flat()) (x as THREE.MeshStandardMaterial).wireframe = wire.value;
}
onMounted(async () => {
  try {
    model = await read();
    const el = box.value!;
    renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    renderer.setPixelRatio(devicePixelRatio);
    el.appendChild(renderer.domElement);
    const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(45, 1, 0.01, 1000);
    const light = new THREE.DirectionalLight(0xffffff, 2);
    light.position.set(3, 5, 4);
    camera.add(light);
    scene.add(camera, new THREE.AmbientLight(0xffffff, 0.8), new THREE.GridHelper(4, 16, 0x252238, 0x1c1a2e));
    // Le modèle est ramené au centre, à une taille qui remplit la vue.
    const bounds = new THREE.Box3().setFromObject(model), size = bounds.getSize(new THREE.Vector3()), k = 2 / (Math.max(size.x, size.y, size.z) || 1);
    model.scale.setScalar(k);
    model.position.copy(bounds.getCenter(new THREE.Vector3()).multiplyScalar(-k));
    model.position.y += (size.y * k) / 2;
    // Le modèle tourne autour de son centre.
    holder = new THREE.Group();
    holder.position.y = (size.y * k) / 2;
    model.position.y -= holder.position.y;
    holder.add(model);
    scene.add(holder);
    camera.position.set(2.6, 2.2, 3.2);
    controls = new OrbitControls(camera, renderer.domElement);
    controls.target.set(0, (size.y * k) / 2, 0);
    const resize = () => { const w = el.clientWidth || 1, h = el.clientHeight || 1; renderer!.setSize(w, h); camera.aspect = w / h; camera.updateProjectionMatrix(); };
    observer = new ResizeObserver(resize);
    observer.observe(el);
    resize();
    const loop = () => { frame = requestAnimationFrame(loop); controls!.update(); renderer!.render(scene, camera); };
    loop();
    const faces = meshes().reduce((n, m) => n + (m.geometry.index?.count ?? m.geometry.attributes.position?.count ?? 0) / 3, 0);
    count.value = `${Math.round(faces)} face${faces > 1 ? "s" : ""}`;
    note.value = "";
  } catch (e: any) { note.value = `Ce modèle 3D ne s'ouvre pas : ${e.message}`; }
});
onBeforeUnmount(() => { cancelAnimationFrame(frame); observer?.disconnect(); controls?.dispose(); meshes().forEach((m) => m.geometry.dispose()); renderer?.dispose(); });
</script>
<template>
  <div class="model">
    <div ref="box" class="stage"></div>
    <p v-if="note" role="status">{{ note }}</p>
    <div v-else class="row"><span>{{ count }}</span><button type="button" :aria-pressed="wire" @click="wireframe">Maillage</button>
      <button type="button" @click="turn('y')">Pivoter</button><button type="button" @click="turn('x')">Basculer</button>
      <label>Taille × <input v-model.number="factor" type="number" min="0.01" step="0.1" /></label>
      <button type="button" :disabled="!turnX && !turnY && factor === 1" @click="save">Enregistrer une copie</button></div>
  </div>
</template>
<style scoped>
.model { flex: 1; min-height: 0; display: flex; flex-direction: column; color: #A9A6C6; }
.stage { flex: 1; min-height: 0; overflow: hidden; }
p { text-align: center; } input { width: 70px; border: 0; border-radius: 7px; background: #1C1A2E; color: #E8E6F5; padding: 5px 8px; font: inherit; } button:disabled { opacity: .4; }
.row { flex-wrap: wrap; display: flex; justify-content: center; gap: 12px; align-items: center; padding: 6px; font-size: 12px; }
button { border: 0; border-radius: 9px; background: #1C1A2E; color: #E8E6F5; padding: 6px 12px; cursor: pointer; font: inherit; } button[aria-pressed="true"] { background: #7B6EF6; color: #0B0A12; }
</style>
