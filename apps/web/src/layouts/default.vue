<script setup lang="ts">
const route = useRoute();
const items = [
  { label: "Accueil", to: "/", path: "M3 11l9-8 9 8v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z" },
  { label: "Fichiers", path: "M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" },
  { label: "Vault", path: "M6 11V8a6 6 0 0 1 12 0v3M5 11h14v10H5z" },
  { label: "Store", path: "M4 7h16l-1 13H5zM8 7a4 4 0 0 1 8 0" },
  { label: "Historique", path: "M12 7v5l3 2M3 12a9 9 0 1 0 3-6.7M3 4v4h4" },
];
</script>
<template>
  <div class="shell">
    <nav class="rail" aria-label="Navigation principale">
      <template v-for="i in items" :key="i.label">
        <NuxtLink v-if="i.to" :to="i.to" class="ico" :class="{ active: route.path === i.to }" :title="i.label" :aria-label="i.label">
          <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path :d="i.path" /></svg>
        </NuxtLink>
        <button v-else type="button" class="ico" aria-disabled="true" :title="`${i.label} (bientôt)`" :aria-label="`${i.label} (bientôt)`">
          <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path :d="i.path" /></svg>
        </button>
      </template>
      <div class="grow" />
      <button type="button" class="ico" aria-disabled="true" title="Réglages (bientôt)" aria-label="Réglages (bientôt)">
        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="12" cy="12" r="3" /><path d="M12 2v3M12 19v3M2 12h3M19 12h3" /></svg>
      </button>
    </nav>
    <main class="main"><slot /></main>
  </div>
</template>
