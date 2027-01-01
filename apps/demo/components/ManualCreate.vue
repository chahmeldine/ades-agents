<script setup lang="ts">
// La page « Créer à la main » : la fiche seule, sans conversation ni agent.
import { onMounted } from "vue";
import FicheProjet from "./FicheProjet.vue";

const props = defineProps<{ logic: any; importer: any }>();
onMounted(() => { if (!props.logic.state.manual?.fiche) props.importer.byHand(); });
</script>
<template>
  <FicheProjet :logic="logic" :importer="importer" manual />
</template>
