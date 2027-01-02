<template>
  <div class="page">
    <header>
      <a class="brand" href="/"><img src="/favicon.svg" alt="" />ADES SYSTEM</a>
      <nav>
        <a href="https://ades-system-docs.vercel.app" target="_blank" rel="noopener">Documentation</a>
        <NuxtLink class="btn ghost" to="/connexion">Se connecter</NuxtLink>
      </nav>
    </header>
    <main>
      <section class="hero">
        <h1>L’OS agentique<br /><span>pour faire tourner tes projets.</span></h1>
        <p>Tu dis ce que tu veux. Les agents s'organisent, produisent, se relisent. Rien d'important ne part sans ton accord.</p>
        <div class="cta">
          <NuxtLink class="btn" to="/connexion?nouveau">Essayer la démo</NuxtLink>
          <a class="btn ghost" href="https://ades-system-docs.vercel.app" target="_blank" rel="noopener">Comment ça marche</a>
        </div>
        <img class="schema" src="/ades-logique.webp" alt="Un agent ONE, un TWO par projet, un THREE par Space, des FOURTH, des FIVE et des SIX dans chaque Space" width="1920" height="1425" />
      </section>
      <section class="levels">
        <article><b>ONE</b><h3>Il conseille</h3><p>Un seul, pour tous tes projets.</p></article>
        <article><b>TWO</b><h3>Il dirige</h3><p>Un par projet. C'est à lui que tu parles.</p></article>
        <article><b>THREE</b><h3>Il relit</h3><p>Un par Space : code, design, documents.</p></article>
        <article><b>FOURTH</b><h3>Ils produisent</h3><p>Autant qu'il en faut, chacun sur sa tâche.</p></article>
      </section>
    </main>
    <footer>Auto-hébergeable, avec les modèles de ton choix.</footer>
  </div>
</template>
<style>
html, body { margin: 0; background: #0B0A12; color: #F4F2FA; font-family: "DM Sans", sans-serif; }
</style>
<style scoped>
.page { min-height: 100vh; background: radial-gradient(900px 520px at 50% -80px, rgba(123, 110, 246, 0.22), transparent 70%); }
header, main, footer { max-width: 1080px; margin: 0 auto; padding: 0 24px; }
header { display: flex; align-items: center; justify-content: space-between; height: 68px; }
.brand { display: flex; align-items: center; gap: 10px; font-family: "Syne", sans-serif; font-weight: 700; font-size: 19px; color: inherit; text-decoration: none; }
.brand img { width: 30px; height: 30px; }
nav { display: flex; align-items: center; gap: 18px; }
nav a:not(.btn) { color: #C9C6D6; text-decoration: none; font-size: 15px; }
.btn { display: inline-flex; align-items: center; height: 44px; padding: 0 22px; border-radius: 12px; background: #7B6EF6; color: #0B0A12; font-weight: 600; text-decoration: none; }
.btn:hover { background: #A79EFA; }
.btn.ghost { background: #1C1A2E; color: #F4F2FA; }
.btn.ghost:hover { background: #252238; }
.hero { text-align: center; padding-top: 64px; }
h1 { font-family: "Syne", sans-serif; font-weight: 700; font-size: clamp(30px, 5vw, 54px); line-height: 1.12; margin: 0; }
h1 span { color: #A79EFA; }
.hero p { max-width: 560px; margin: 22px auto 0; font-size: 18px; line-height: 1.6; color: #C9C6D6; }
.cta { display: flex; gap: 12px; justify-content: center; flex-wrap: wrap; margin-top: 30px; }
.schema { display: block; width: 100%; max-width: 900px; height: auto; margin: 54px auto 0; border-radius: 22px; border: 1px solid #252238; }
.levels { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 12px; margin-top: 40px; }
article { padding: 20px; border-radius: 16px; background: #151423; }
article b { font-family: "DM Mono", monospace; font-weight: 500; font-size: 13px; color: #A79EFA; }
article h3 { font-family: "Syne", sans-serif; font-size: 19px; margin: 8px 0 6px; }
article p { margin: 0; color: #8F8BA0; font-size: 15px; line-height: 1.5; }
footer { padding: 56px 24px 40px; text-align: center; color: #8F8BA0; font-size: 14px; }
</style>
