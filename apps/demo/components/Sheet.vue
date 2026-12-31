<script setup lang="ts">
// Fiche en lecture seule : un modèle (statistiques) ou un skill (son Markdown).
defineProps<{ sheet: any }>();
const emit = defineEmits<{ close: [] }>();
</script>
<template>
  <div class="veil" @click.self="emit('close')">
    <div class="box" role="dialog" :aria-label="sheet.title">
      <h2><img v-if="sheet.logo" :src="sheet.logo" alt="" />{{ sheet.title }}</h2>
      <p class="sub">{{ sheet.sub }}</p>
      <dl v-if="sheet.rows"><template v-for="[k, v] in sheet.rows" :key="k"><dt>{{ k }}</dt><dd>{{ v }}</dd></template></dl>
      <template v-if="sheet.bench?.length"><p class="sub">{{ sheet.listTitle }}</p><ul><li v-for="b in sheet.bench" :key="b">{{ b }}</li></ul></template>
      <template v-if="sheet.savedAs"><p v-if="sheet.command" class="sub">En ligne de commande : <code>{{ sheet.command }}</code></p><p class="sub">Enregistré dans {{ sheet.savedAs }}, pour tout le compte.</p></template>
      <pre v-if="sheet.text">{{ sheet.text }}</pre>
      <div class="foot"><a v-if="sheet.url" :href="sheet.url" target="_blank" rel="noopener noreferrer">Voir sur GitHub</a><button @click="emit('close')">Fermer</button><button v-if="sheet.install" class="main" @click="sheet.install()">Installer</button></div>
    </div>
  </div>
</template>
<style scoped>
.veil { position: fixed; inset: 0; background: rgba(5,4,10,.7); display: grid; place-items: center; z-index: 50; font-family: -apple-system, BlinkMacSystemFont, "Inter", sans-serif; color: #E8E6F5; }
.box { width: 600px; max-height: 86vh; overflow: auto; background: #151423; border-radius: 16px; padding: 22px; box-shadow: inset 0 0 0 1px rgba(123,110,246,.3); display: flex; flex-direction: column; gap: 10px; }
h2 { margin: 0; font: 700 20px Syne, sans-serif; display: flex; gap: 10px; align-items: center; } h2 img { width: 30px; height: 30px; background: #fff; border-radius: 7px; padding: 3px; box-sizing: border-box; }
.sub { margin: 0; color: #A9A6C6; font-size: 13.5px; }
dl { display: grid; grid-template-columns: 150px 1fr; gap: 6px; margin: 0; font-size: 14px; } dt { color: #A9A6C6; } dd { margin: 0; }
ul { margin: 0; padding-left: 18px; font-size: 13.5px; }
pre { margin: 0; white-space: pre-wrap; background: #1C1A2E; border-radius: 10px; padding: 12px; font: 12.5px "DM Mono", monospace; max-height: 340px; overflow: auto; flex-shrink: 0; }
.foot { display: flex; justify-content: flex-end; gap: 12px; align-items: center; } a { color: #A79EFA; font-size: 14px; }
button { border: 0; border-radius: 10px; padding: 10px 16px; background: #252238; color: inherit; cursor: pointer; font-family: inherit; font-weight: 600; }
button.main { background: #7B6EF6; color: #0B0A12; } code { color: #D9D5FF; user-select: all; }
</style>
