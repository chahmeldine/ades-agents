<script setup lang="ts">
// Le curseur de tous les réglages : la partie remplie part de la valeur neutre (le milieu pour une position, le début pour un volume).
import { computed } from "vue";
const props = defineProps<{ value: number; min: number | string; max: number | string; origin?: number }>();
const at = (v: number) => Math.min(1, Math.max(0, (v - +props.min) / (+props.max - +props.min || 1)));
// Le rond ne sort pas du rail : son centre va de 7 px à 100 % - 7 px.
const spot = (v: number) => `calc(7px + ${at(v)} * (100% - 14px))`;
const look = computed(() => { const a = props.origin ?? +props.min, [from, to] = a < props.value ? [a, props.value] : [props.value, a]; return { "--from": from <= +props.min ? "0%" : spot(from), "--to": spot(to) }; });
</script>
<template><input type="range" class="slide" :min="min" :max="max" :value="value" :style="look" /></template>
<style scoped>
.slide { --rail: #2F2B4D; appearance: none; height: 18px; margin: 0; padding: 0; border: 0; background: none; cursor: pointer; outline: none; touch-action: pan-y; }
.slide::-webkit-slider-runnable-track { height: 4px; border-radius: 4px; background: linear-gradient(90deg, var(--rail) var(--from), #7B6EF6 var(--from), #7B6EF6 var(--to), var(--rail) var(--to)); }
.slide::-moz-range-track { height: 4px; border-radius: 4px; background: linear-gradient(90deg, var(--rail) var(--from), #7B6EF6 var(--from), #7B6EF6 var(--to), var(--rail) var(--to)); }
.slide::-webkit-slider-thumb { appearance: none; width: 14px; height: 14px; margin-top: -5px; border: 0; border-radius: 50%; background: #fff; box-shadow: 0 1px 4px rgba(0,0,0,.5); transition: box-shadow .12s; }
.slide::-moz-range-thumb { width: 14px; height: 14px; border: 0; border-radius: 50%; background: #fff; box-shadow: 0 1px 4px rgba(0,0,0,.5); }
.slide:hover::-webkit-slider-thumb { box-shadow: 0 1px 4px rgba(0,0,0,.5), 0 0 0 4px rgba(123,110,246,.3); } .slide:focus-visible::-webkit-slider-thumb, .slide:active::-webkit-slider-thumb { box-shadow: 0 1px 4px rgba(0,0,0,.5), 0 0 0 5px rgba(123,110,246,.5); }
.slide:disabled { opacity: .35; cursor: default; }
</style>
