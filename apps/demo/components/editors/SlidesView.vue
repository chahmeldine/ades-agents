<script setup lang="ts">
// Un PowerPoint lu diapositive par diapositive : le texte et les images. La mise en page reste celle du fichier.
import { onMounted, ref } from "vue";
const props = defineProps<{ ws: any; path: string }>();
const slides = ref<{ lines: string[]; images: string[] }[]>([]), note = ref("Ouverture…");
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
    <article v-for="(s, i) in slides" :key="i" :aria-label="`Diapositive ${i + 1}`">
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
</style>
