<script setup lang="ts">
// Les ondes de la voix : elles suivent le micro quand tu parles, et ondulent seules quand l'agent répond ou réfléchit.
import { onBeforeUnmount, onMounted, ref } from "vue";

const props = defineProps<{ mode: "voix" | "parle" | "pense" | "repos"; level: number }>();
const SHAPE = [.35, .55, .8, 1, .85, 1, .8, .55, .35], bars = ref(SHAPE.map(() => .1));
let timer: ReturnType<typeof setInterval>, t = 0;
onMounted(() => (timer = setInterval(() => {
  t++;
  bars.value = SHAPE.map((s, i) => {
    const force = props.mode === "voix" ? props.level * (.55 + Math.random() * .45) : props.mode === "parle" ? .3 + Math.abs(Math.sin(t * .42 + i * .9)) * .55 : props.mode === "pense" ? .12 + Math.max(0, Math.sin(t * .35 - i * .7)) * .3 : 0;
    return Math.max(.1, s * force);
  });
}, 70)));
onBeforeUnmount(() => clearInterval(timer));
</script>
<template><div class="ondes" aria-hidden="true"><i v-for="(h, i) in bars" :key="i" :style="{ transform: `scaleY(${h})` }" /></div></template>
<style scoped>
.ondes { flex: none; display: flex; align-items: center; gap: 3px; height: 34px; } i { width: 3px; height: 100%; border-radius: 3px; background: #a79efa; transition: transform .09s linear; }
</style>
