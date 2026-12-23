<script setup lang="ts">
import { SPACE_LABEL, type Project } from "~/features/projects/domain/Project";
const project = inject<Ref<Project | null>>("project")!;
</script>
<template>
  <section>
    <h2>Les Spaces du projet</h2>
    <p v-if="!project?.spaces.length" class="err">Pas encore de Space. Ajoute-en un depuis l'onglet Spaces.</p>
    <div class="grid">
      <NuxtLink v-for="s in project?.spaces" :key="s.id" :to="`/projects/${project?.id}/spaces/${s.id}`" class="card"><span class="pill">{{ SPACE_LABEL[s.type] }}</span><h3>{{ s.name }}</h3></NuxtLink>
    </div>
  </section>
</template>
