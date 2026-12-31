<script setup lang="ts">
// Ajouter à partir d'une adresse : le modèle lit la page, l'humain relit, puis enregistre.
const props = defineProps<{ kind: "skill" | "model" }>();
const emit = defineEmits<{ close: []; done: [message: string] }>();
const url = ref(""), content = ref(""), card = ref<any>(null), generated = ref(false), error = ref(""), busy = ref(false);
const skill = props.kind === "skill";
async function call(path: string, body: any) {
  busy.value = true; error.value = "";
  try { return await $fetch<any>(path, { method: "POST", body }); }
  catch (e: any) { error.value = e.data?.message ?? e.message; return null; }
  finally { busy.value = false; }
}
async function read() {
  content.value = ""; card.value = null;
  const r = await call(skill ? "/api/skills/draft" : "/api/modelcard", { url: url.value });
  if (!r) return;
  if (skill) { content.value = r.content; generated.value = r.generated; } else card.value = r;
}
async function keep() {
  const r = await call(skill ? "/api/skills/save" : "/api/modelcard/keep", skill ? { url: url.value, content: content.value } : { url: url.value });
  if (r) emit("done", r.message);
}
</script>
<template>
  <div class="veil" @click.self="emit('close')">
    <form class="box" role="dialog" :aria-label="skill ? 'Ajouter ma compétence' : 'Ajouter mon modèle'" @submit.prevent="read">
      <h2>{{ skill ? "Ajouter ma compétence" : "Ajouter mon modèle" }}</h2>
      <p class="sub">{{ skill ? "Colle l'adresse GitHub ou GitLab d'un dépôt, d'un dossier ou d'un fichier." : "Colle l'adresse Hugging Face du modèle." }}</p>
      <div class="line"><input v-model="url" aria-label="Adresse" :placeholder="skill ? 'https://github.com/…' : 'https://huggingface.co/organisation/modele'" /><button class="main" type="submit" :disabled="busy || url.length < 10">{{ busy ? "Lecture…" : "Lire" }}</button></div>
      <p v-if="error" class="sub">⚠ {{ error }}</p>
      <template v-if="content">
        <p class="sub">{{ generated ? "Aucun SKILL.md trouvé : brouillon rédigé par le modèle. Relis-le." : "SKILL.md trouvé, repris tel quel." }}</p>
        <textarea v-model="content" aria-label="Contenu de la compétence" rows="14"></textarea>
      </template>
      <template v-if="card">
        <h3>{{ card.name }}</h3>
        <p class="sub">{{ card.desc }}</p>
        <dl><template v-for="[k, v] in card.rows" :key="k"><dt>{{ k }}</dt><dd>{{ v }}</dd></template></dl>
        <ul><li v-for="b in card.bench" :key="b">{{ b }}</li></ul>
      </template>
      <div class="foot"><button type="button" @click="emit('close')">Fermer</button><button v-if="content || card" type="button" class="main" :disabled="busy" @click="keep">{{ skill ? "Ajouter à Mes compétences" : "Ajouter à Mes modèles" }}</button></div>
    </form>
  </div>
</template>
<style scoped>
.veil { position: fixed; inset: 0; background: rgba(5,4,10,.7); display: grid; place-items: center; z-index: 50; font-family: -apple-system, BlinkMacSystemFont, "Inter", sans-serif; color: #E8E6F5; }
.box { width: 600px; max-height: 88vh; overflow: auto; background: #151423; border-radius: 16px; padding: 22px; box-shadow: inset 0 0 0 1px rgba(123,110,246,.3); display: flex; flex-direction: column; gap: 10px; }
h2 { margin: 0; font: 700 20px Syne, sans-serif; } h3 { margin: 4px 0 0; font-size: 16px; } .sub { margin: 0; color: #A9A6C6; font-size: 13.5px; }
.line { display: flex; gap: 8px; } .line input { flex: 1; }
input, textarea { background: #252238; border: 0; border-radius: 10px; padding: 11px 13px; color: inherit; font-family: inherit; }
textarea { font: 12.5px "DM Mono", monospace; resize: vertical; flex-shrink: 0; }
dl { display: grid; grid-template-columns: 170px 1fr; gap: 6px; margin: 0; font-size: 14px; } dt { color: #A9A6C6; } dd { margin: 0; } ul { margin: 0; padding-left: 18px; font-size: 13.5px; }
button { border: 0; border-radius: 10px; padding: 10px 16px; background: #252238; color: inherit; cursor: pointer; font-family: inherit; font-weight: 600; }
button.main { background: #7B6EF6; color: #0B0A12; } button:disabled { opacity: .5; }
.foot { display: flex; justify-content: flex-end; gap: 8px; }
</style>
