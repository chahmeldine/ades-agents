<script setup lang="ts">
const route = useRoute();
const signup = ref("nouveau" in route.query);
const name = ref(""), email = ref(""), password = ref(""), error = ref(""), busy = ref(false);
const MESSAGES: Record<string, string> = {
  USER_ALREADY_EXISTS: "Cet email a déjà un compte. Connecte-toi.", USER_ALREADY_EXISTS_USE_ANOTHER_EMAIL: "Cet email a déjà un compte. Connecte-toi.",
  INVALID_EMAIL_OR_PASSWORD: "Email ou mot de passe incorrect.", INVALID_EMAIL: "Cet email n'est pas valide.", PASSWORD_TOO_SHORT: "Le mot de passe doit faire au moins 8 caractères.",
};
async function submit() {
  error.value = ""; busy.value = true;
  try {
    await $fetch(`/api/auth/sign-${signup.value ? "up" : "in"}/email`, { method: "POST", body: signup.value ? { name: name.value, email: email.value, password: password.value } : { email: email.value, password: password.value } });
    location.href = "/app";
  } catch (e: any) { error.value = MESSAGES[e.data?.code] ?? "Ça n'a pas marché. Réessaie dans un instant."; busy.value = false; }
}
</script>
<template>
  <div class="page">
    <form @submit.prevent="submit">
      <NuxtLink class="brand" to="/"><img src="/favicon.svg" alt="" />ADES SYSTEM</NuxtLink>
      <h1>{{ signup ? "Essayer la démo" : "Content de te revoir" }}</h1>
      <label v-if="signup">Prénom<input v-model="name" required autocomplete="given-name" /></label>
      <label>Email<input v-model="email" type="email" required autocomplete="email" /></label>
      <label>Mot de passe<input v-model="password" type="password" required minlength="8" :autocomplete="signup ? 'new-password' : 'current-password'" /></label>
      <p v-if="error" class="error" role="alert">{{ error }}</p>
      <button type="submit" :disabled="busy">{{ signup ? "Créer mon compte" : "Se connecter" }}</button>
      <button type="button" class="link" @click="signup = !signup; error = ''">{{ signup ? "J'ai déjà un compte" : "Je n'ai pas encore de compte" }}</button>
      <small>Projets d'exemple, agents simulés. Ne mets rien de confidentiel.</small>
    </form>
  </div>
</template>
<style>
html, body { margin: 0; background: #0B0A12; color: #F4F2FA; font-family: "DM Sans", sans-serif; }
</style>
<style scoped>
.page { min-height: 100vh; display: grid; place-items: center; padding: 24px; background: radial-gradient(700px 460px at 50% 0, rgba(123, 110, 246, 0.22), transparent 70%); }
form { width: 100%; max-width: 380px; box-sizing: border-box; padding: 30px; border-radius: 20px; background: #151423; border: 1px solid #252238; display: flex; flex-direction: column; gap: 14px; }
.brand { display: flex; align-items: center; justify-content: center; gap: 10px; font-family: "Syne", sans-serif; font-weight: 700; font-size: 19px; color: inherit; text-decoration: none; }
.brand img { width: 30px; height: 30px; }
h1 { font-family: "Syne", sans-serif; font-size: 23px; text-align: center; margin: 6px 0 4px; }
label { display: flex; flex-direction: column; gap: 6px; font-size: 13px; color: #C9C6D6; }
input { height: 44px; padding: 0 12px; border-radius: 11px; border: 1px solid #252238; background: #0B0A12; color: #F4F2FA; font: inherit; }
input:focus { outline: 2px solid #7B6EF6; border-color: transparent; }
button[type="submit"] { height: 46px; margin-top: 4px; border: 0; border-radius: 12px; background: #7B6EF6; color: #0B0A12; font: inherit; font-weight: 600; cursor: pointer; }
button[type="submit"]:disabled { opacity: 0.6; }
.link { border: 0; background: none; color: #A79EFA; font: inherit; font-size: 14px; cursor: pointer; }
.error { margin: 0; font-size: 13px; color: #D9D5FF; }
small { text-align: center; color: #8F8BA0; font-size: 12px; }
</style>
