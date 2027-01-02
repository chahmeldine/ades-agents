<script setup lang="ts">
// Le premier écran, avant que l'application soit prête : le logo ADÈS.
</script>
<template>
  <div class="splash" role="status" aria-label="ADES SYSTEM démarre">
    <img src="/favicon.svg" alt="ADES SYSTEM" width="84" height="84" />
    <b>ADES SYSTEM</b>
    <i></i>
  </div>
</template>
<style>
html, body { margin: 0; background: #0B0A12; }
.splash { position: fixed; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 16px; color: #E8E6F5; font: 700 22px Syne, system-ui, sans-serif; letter-spacing: .18em; }
.splash img { display: block; }
.splash i { width: 96px; height: 3px; border-radius: 3px; background: linear-gradient(90deg, transparent, #7B6EF6, transparent); background-size: 200% 100%; animation: splash 1.1s linear infinite; }
@keyframes splash { from { background-position: 100% 0 } to { background-position: -100% 0 } }
@media (prefers-reduced-motion: reduce) { .splash i { animation: none } }
</style>
