<script setup lang="ts">
import { SPACE_LABEL, type Project, type SpaceType } from "~/features/projects/domain/Project";
const project = inject<Ref<Project | null>>("project")!;
const route = useRoute();
const { $container } = useNuxtApp();
const name = ref("");
const type = ref<SpaceType>("write");
const adding = ref(false);
async function add() {
  if (!name.value.trim()) return;
  project.value = await $container.projects.addSpace(route.params.id as string, name.value.trim(), type.value);
  name.value = ""; adding.value = false;
}
</script>
<template>
  <section>
    <div class="grid">
      <NuxtLink v-for="s in project?.spaces" :key="s.id" :to="`/projects/${project?.id}/spaces/${s.id}`" class="card"><span class="pill">{{ SPACE_LABEL[s.type] }}</span><h3>{{ s.name }}</h3><span class="meta">0 Agents · 0 Tâches</span></NuxtLink>
      <button v-if="!adding" type="button" class="card dashed" @click="adding = true">+ Ajouter un Space</button>
      <form v-else class="card" @submit.prevent="add">
        <input v-model="name" aria-label="Nom du Space" placeholder="Cahier des charges" autofocus />
        <select v-model="type" aria-label="Type"><option value="write">Écrit</option><option value="graphic">Graphique</option><option disabled>Code (bientôt)</option></select>
        <button class="btn" type="submit">Ajouter</button>
      </form>
    </div>
  </section>
</template>
