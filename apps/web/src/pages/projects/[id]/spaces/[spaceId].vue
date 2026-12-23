<script setup lang="ts">
import type { Project } from "~/features/projects/domain/Project";
import SpaceView from "~/features/projects/presentation/components/SpaceView.vue";
const project = inject<Ref<Project | null>>("project")!;
const route = useRoute();
const space = computed(() => project.value?.spaces.find((s) => s.id === route.params.spaceId));
if (project.value && !space.value) throw createError({ statusCode: 404, statusMessage: "Space introuvable" });
</script>
<template>
  <SpaceView v-if="project && space" :project="project" :space="space" />
</template>
