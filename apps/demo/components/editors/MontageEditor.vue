<script setup lang="ts">
// Table de montage, pour la vidéo et le son : des séquences dans l'ordre, des titres, des fondus, une musique.
// Le fichier « .montage.json » est le même que celui des agents.
import { computed, ref } from "vue";
const props = defineProps<{ text: string; path: string; ws: any; flush: () => Promise<void> }>();
const emit = defineEmits<{ change: [content: string] }>();
const ws = props.ws;
type Clip = { file: string; from?: number; to?: number; seconds?: number; text?: string; fade?: number; volume?: number; mute?: boolean };

let parsed: any = null;
try { parsed = JSON.parse(props.text); } catch { /* illisible : on le dit sans l'écraser */ }
const broken = !Array.isArray(parsed?.clips);
const spec = ref<{ size?: string; clips: Clip[]; music?: { file: string; volume?: number }; out?: string }>(broken ? { clips: [] } : parsed);
const save = () => {
  const clean = { ...spec.value, clips: spec.value.clips.map((c) => Object.fromEntries(Object.entries(c).filter(([, v]) => v !== "" && v !== null))) };
  if (!clean.music?.file) delete clean.music;
  emit("change", JSON.stringify(clean, null, 2));
};

const PICTURE = /\.(png|jpe?g|webp|gif)$/i, VIDEO = /\.(mp4|webm|mov|m4v|mkv)$/i, SOUND = /\.(mp3|wav|ogg|m4a|flac|aac)$/i;
const files = computed(() => ws.entries.filter((e: any) => !e.folder && (PICTURE.test(e.path) || VIDEO.test(e.path) || SOUND.test(e.path))).map((e: any) => e.path));
const sounds = computed(() => files.value.filter((f: string) => SOUND.test(f)));
const soundOnly = computed(() => spec.value.clips.length > 0 && spec.value.clips.every((c) => SOUND.test(c.file)));
const out = computed(() => spec.value.out || props.path.replace(/\.montage\.json$/, soundOnly.value ? ".mp3" : ".mp4"));
const made = computed(() => ws.entries.find((e: any) => e.path === out.value));

function push(file: string) {
  if (!file) return;
  spec.value.clips.push({ file, fade: SOUND.test(file) ? 0 : 0.3, ...(PICTURE.test(file) ? { seconds: 3 } : {}) });
  save();
}
function add(event: Event) { const s = event.target as HTMLSelectElement; push(s.value); s.value = ""; }
const fromComputer = () => ws.pickFiles(async (list: File[]) => { for (const file of await ws.upload(list)) push(file); });
function shift(i: number, by: number) {
  const list = spec.value.clips, j = i + by;
  if (j < 0 || j >= list.length) return;
  [list[i], list[j]] = [list[j]!, list[i]!];
  save();
}
function drop(i: number) { spec.value.clips.splice(i, 1); save(); }
function music(event: Event) {
  const file = (event.target as HTMLSelectElement).value;
  spec.value.music = file ? { file, volume: spec.value.music?.volume ?? 0.3 } : undefined;
  save();
}

const busy = ref(false), note = ref("");
async function render() {
  busy.value = true;
  note.value = "Montage en cours…";
  try {
    save();
    await props.flush();
    await $fetch("/api/ui/media/montage", { method: "POST", body: { project: ws.project, space: ws.space, path: props.path } });
    await ws.refresh();
    note.value = "Montage prêt.";
  } catch (e: any) { note.value = e?.data?.message || "Le montage a échoué."; } finally { busy.value = false; }
}
</script>

<template>
  <div class="montage">
    <p v-if="broken" class="dim">Ce montage est illisible : ouvre-le comme texte ou demande à un agent de le corriger.</p>
    <template v-else>
      <div class="bar">
        <select aria-label="Ajouter une séquence" @change="add"><option value="">+ Ajouter un fichier du Space…</option><option v-for="f in files" :key="f" :value="f">{{ f }}</option></select>
        <button type="button" @click="fromComputer">Depuis l'ordinateur</button>
        <span role="status">{{ note }}</span>
        <button type="button" class="main" :disabled="busy || !spec.clips.length" @click="render">Exporter</button>
      </div>
      <div class="scroll">
        <video v-if="made && !soundOnly" :key="made.at" :src="`${ws.raw(out)}&v=${made.at}`" controls></video>
        <audio v-else-if="made" :key="made.at" :src="`${ws.raw(out)}&v=${made.at}`" controls></audio>
        <ol>
          <li v-for="(c, i) in spec.clips" :key="i">
            <div class="top">
              <b>{{ i + 1 }}. {{ c.file }}</b>
              <button type="button" :aria-label="`Monter la séquence ${i + 1}`" :disabled="!i" @click="shift(i, -1)">↑</button>
              <button type="button" :aria-label="`Descendre la séquence ${i + 1}`" :disabled="i === spec.clips.length - 1" @click="shift(i, 1)">↓</button>
              <button type="button" :aria-label="`Retirer la séquence ${i + 1}`" @click="drop(i)">×</button>
            </div>
            <div class="set">
              <label v-if="PICTURE.test(c.file)">Durée (s)<input v-model.number="c.seconds" type="number" min="0.5" step="0.5" @change="save" /></label>
              <template v-else>
                <label>De (s)<input v-model.number="c.from" type="number" min="0" step="0.1" @change="save" /></label>
                <label>À (s)<input v-model.number="c.to" type="number" min="0" step="0.1" placeholder="fin" @change="save" /></label>
                <label>Volume<input v-model.number="c.volume" type="number" min="0" max="4" step="0.1" placeholder="1" @change="save" /></label>
                <label v-if="VIDEO.test(c.file)" class="check"><input v-model="c.mute" type="checkbox" @change="save" /> Couper le son</label>
              </template>
              <label>Fondu (s)<input v-model.number="c.fade" type="number" min="0" max="5" step="0.1" @change="save" /></label>
              <label v-if="!soundOnly" class="wide">Titre à l'image<input v-model="c.text" @change="save" /></label>
            </div>
          </li>
        </ol>
        <p v-if="!spec.clips.length" class="dim">Ajoute des vidéos, des images ou des sons, dans l'ordre voulu.</p>
        <div class="set general">
          <label v-if="!soundOnly">Format<select v-model="spec.size" @change="save"><option value="1280x720">Paysage</option><option value="1920x1080">Paysage HD</option><option value="1080x1920">Vertical</option><option value="1080x1080">Carré</option></select></label>
          <label>Musique de fond<select :value="spec.music?.file ?? ''" @change="music"><option value="">Aucune</option><option v-for="f in sounds" :key="f" :value="f">{{ f }}</option></select></label>
          <label v-if="spec.music">Volume de la musique<input v-model.number="spec.music.volume" type="number" min="0" max="2" step="0.1" @change="save" /></label>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped>
.montage { flex: 1; min-height: 0; display: flex; flex-direction: column; color: #E8E6F5; }
.bar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 8px 12px; } .bar span { flex: 1; min-width: 0; font-size: 13px; color: #9B98B8; } .bar select { max-width: 260px; }
button, input, select { border: 0; border-radius: 8px; background: #1C1A2E; color: inherit; font: inherit; font-size: 13px; padding: 6px 10px; }
button { cursor: pointer; } button.main { background: #7B6EF6; color: #0B0A12; font-weight: 700; } button:disabled { opacity: .4; cursor: default; }
.scroll { flex: 1; min-height: 0; overflow: auto; padding: 0 12px 16px; display: flex; flex-direction: column; gap: 12px; }
video { max-width: 100%; max-height: 320px; align-self: center; border-radius: 10px; flex: none; } audio { width: 100%; flex: none; }
ol { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 8px; }
li, .general { background: #151423; border-radius: 12px; padding: 10px 12px; }
.top { display: flex; align-items: center; gap: 6px; margin-bottom: 8px; } .top b { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; }
.set { display: flex; flex-wrap: wrap; gap: 10px; align-items: flex-end; } label { display: flex; flex-direction: column; gap: 3px; font-size: 11px; color: #8C89A8; } label input[type="number"] { width: 90px; }
.check { flex-direction: row; align-items: center; } .wide { flex: 1; min-width: 160px; }
.dim { color: #9B98B8; text-align: center; font-size: 13px; }
</style>
