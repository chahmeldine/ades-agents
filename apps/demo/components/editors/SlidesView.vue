<script setup lang="ts">
// Un PowerPoint lu diapositive par diapositive : le texte et les images. La mise en page reste celle du fichier.
import { onMounted, ref } from "vue";
const props = defineProps<{ ws: any; path: string }>();
const slides = ref<{ lines: string[]; images: string[] }[]>([]), note = ref("Ouverture…");
// Modifier le texte : enregistré dans une copie à la mise en page simple ; l'original reste tel quel.
const draft = ref<{ title: string; text: string }[] | null>(null);
const edit = () => (draft.value = slides.value.map((s) => ({ title: s.lines[0] ?? "", text: s.lines.slice(1).join("\n") })));
async function keep() {
  note.value = "";
  try {
    const r = await $fetch<any>("/api/ui/make", { method: "POST", body: { project: props.ws.project, space: props.ws.space, out: props.path.replace(/\.pptx$/i, "-modifié.pptx"), slides: draft.value!.map((s) => ({ title: s.title, lines: s.text.split("\n").filter((l) => l.trim()) })) } });
    await props.ws.refresh();
    props.ws.openFile(r.path);
  } catch (e: any) { note.value = e?.data?.message || "La présentation n'a pas été enregistrée."; }
}
onMounted(async () => {
  try {
    slides.value = (await $fetch<any>("/api/ui/slides", { query: props.ws.query({ path: props.path }) })).slides;
    note.value = "";
  } catch (e: any) { note.value = e.data?.message ?? "Cette présentation ne s'ouvre pas."; }
});
</script>

<template>
  <div class="deck">
    <p v-if="note" class="note">{{ note }}</p>
    <div v-if="draft" class="tools"><button type="button" class="main" @click="keep">Enregistrer une copie</button><button type="button" @click="draft.push({ title: '', text: '' })">+ Diapositive</button><button type="button" @click="draft = null">Annuler</button><small>La copie a une mise en page simple, sans les images.</small></div>
    <div v-else-if="slides.length" class="tools"><button type="button" @click="edit">Modifier le texte</button></div>
    <article v-for="(s, i) in draft ?? []" :key="'e' + i" :aria-label="`Édition de la diapositive ${i + 1}`">
      <input v-model="s.title" :aria-label="`Titre ${i + 1}`" placeholder="Titre" />
      <textarea v-model="s.text" rows="6" :aria-label="`Texte ${i + 1}`" placeholder="Une ligne par point"></textarea>
      <button type="button" @click="draft!.splice(i, 1)">Retirer</button>
    </article>
    <article v-for="(s, i) in draft ? [] : slides" :key="i" :aria-label="`Diapositive ${i + 1}`">
      <span class="n">{{ i + 1 }}</span>
      <h3 v-if="s.lines[0]">{{ s.lines[0] }}</h3>
      <p v-for="(line, k) in s.lines.slice(1)" :key="k">{{ line }}</p>
      <img v-for="(src, k) in s.images" :key="'i' + k" :src="src" alt="" />
      <p v-if="!s.lines.length && !s.images.length" class="note">Diapositive sans texte ni image.</p>
    </article>
  </div>
</template>

<style scoped>
.deck { flex: 1; min-height: 0; overflow: auto; display: flex; flex-direction: column; align-items: center; gap: 14px; padding: 18px; }
article { position: relative; width: min(100%, 820px); min-height: 200px; flex: 0 0 auto; box-sizing: border-box; padding: 30px 40px; border-radius: 10px; background: #fff; color: #1A1830; }
h3 { margin: 0 0 14px; font-size: 24px; } article p { margin: 6px 0; line-height: 1.5; }
img { display: block; max-width: 100%; max-height: 320px; margin: 12px auto 0; }
.n { position: absolute; right: 14px; bottom: 10px; font-size: 12px; color: #6b6880; }
.note { color: #9B98B8; }
.tools { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; color: #9B98B8; }
.tools button { border: 0; border-radius: 8px; padding: 6px 12px; background: #1C1A2E; color: #E8E6F5; cursor: pointer; } .tools button.main { background: #7B6EF6; color: #0B0A12; font-weight: 700; }
article input, article textarea { display: block; width: 100%; box-sizing: border-box; border: 0; border-radius: 6px; background: #F1F0F8; color: #1A1830; font: inherit; padding: 8px; margin-bottom: 8px; } article input { font-size: 20px; font-weight: 700; }
</style>
