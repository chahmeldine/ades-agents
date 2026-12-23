<script setup lang="ts">
import { SPACE_LABEL } from "~/features/projects/domain/Project";
const { $container } = useNuxtApp();
const { data: projects, error, refresh } = await useAsyncData("projects", () => $container.projects.list());
const name = ref("");
const creating = ref(false);
async function create() {
  if (!name.value.trim()) return;
  const p = await $container.projects.create(name.value.trim());
  await navigateTo(`/projects/${p.id}`);
}
</script>
<template>
  <div>
    <h1>Salut, quel projet on lance ?</h1>
    <p v-if="error" class="err">L'API ne répond pas. Réessaie dans un instant. <button class="btn" @click="refresh()">Réessayer</button></p>
    <div class="grid">
      <button v-if="!creating" type="button" class="card dashed" @click="creating = true">+ Créer un projet</button>
      <form v-else class="card" @submit.prevent="create">
        <label for="n">Nom du projet</label>
        <input id="n" v-model="name" autofocus placeholder="Mon projet" />
        <button class="btn" type="submit">Créer</button>
      </form>
      <NuxtLink v-for="p in projects ?? []" :key="p.id" :to="`/projects/${p.id}`" class="card">
        <div class="initial">{{ p.name.charAt(0).toUpperCase() }}</div>
        <h3>{{ p.name }}</h3>
        <span class="err">{{ p.description }}</span>
        <span class="meta">{{ p.spaces.length }} Spaces · {{ p.spaces.map(s => SPACE_LABEL[s.type]).join(", ") || "aucun" }}</span>
      </NuxtLink>
    </div>
  </div>
</template>
