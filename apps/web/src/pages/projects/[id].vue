<script setup lang="ts">
const route = useRoute();
const { $container } = useNuxtApp();
const id = route.params.id as string;
const inSpace = computed(() => !!route.params.spaceId);
const { data: project } = await useAsyncData(`project-${id}`, () => $container.projects.get(id));
provide("project", project);
const links = [
  { label: "Vue d'ensemble", to: `/projects/${id}` },
  { label: "Spaces", to: `/projects/${id}/spaces` },
];
const disabled = ["Documentation", "Historique", "Stats", "Monitoring", "Revue de code", "Vault", "Fichiers"];
</script>
<template>
  <div>
    <template v-if="!inSpace">
    <div class="crumbs"><NuxtLink to="/">Accueil</NuxtLink> › {{ project?.name }}</div>
    <h1>{{ project?.name }}</h1>
    <p class="err">{{ project?.description }}</p>
    <div class="sub">
      <NuxtLink v-for="l in links" :key="l.to" :to="l.to" :class="{ active: $route.path === l.to }">{{ l.label }}</NuxtLink>
      <span v-for="d in disabled" :key="d" aria-disabled="true" :title="`${d} (bientôt)`">{{ d }}</span>
    </div>
    </template>
    <NuxtPage />
  </div>
</template>
