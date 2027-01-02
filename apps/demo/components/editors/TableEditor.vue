<script setup lang="ts">
// Tableur simple pour Excel et CSV : valeurs modifiables, lignes, colonnes, feuilles.
import { LOCALE } from "~/proto/lang";
import { computed, ref } from "vue";
import { shown } from "../../proto/formula";

const props = defineProps<{ sheets: { name: string; rows: string[][] }[]; csv: boolean }>();
const emit = defineEmits<{ change: [sheets: any[]] }>();
const pad = (rows: string[][]) => { const w = Math.max(6, ...rows.map((r) => r.length)); const out = rows.map((r) => Array.from({ length: w }, (_, i) => r[i] ?? "")); while (out.length < 20) out.push(Array(w).fill("")); return out; };
const data = ref(props.sheets.map((s) => ({ name: s.name, rows: pad(s.rows) })));
const at = ref(0);
const rows = computed(() => data.value[at.value]!.rows);
const column = (i: number): string => (i >= 26 ? column(Math.floor(i / 26) - 1) : "") + String.fromCharCode(65 + (i % 26));
// La case en cours d'écriture montre sa formule, les autres leur résultat.
const editing = ref("");
const display = (r: number, c: number) => (editing.value === `${r}:${c}` ? rows.value[r]![c]! : shown(rows.value, r, c));
// Seules les cellules remplies sont enregistrées.
const trim = (r: string[][]) => { let h = r.length; while (h && r[h - 1]!.every((c) => !c)) h--; const kept = r.slice(0, h); let w = 0; for (const l of kept) l.forEach((c, i) => c && (w = Math.max(w, i + 1))); return kept.map((l) => l.slice(0, w)); };
const changed = () => emit("change", data.value.map((s) => ({ name: s.name, rows: trim(s.rows) })));
const edit = (r: number, c: number, e: Event) => { rows.value[r]![c] = (e.target as HTMLInputElement).value; changed(); };
const addRow = () => rows.value.push(Array(rows.value[0]!.length).fill(""));
const addColumn = () => rows.value.forEach((r) => r.push(""));
function removeRow(r: number) { rows.value.splice(r, 1); if (!rows.value.length) addRow(); changed(); }
const total = computed(() => {
  const sums = rows.value[0]!.map((_, c) => rows.value.reduce((t, _, i) => { const v = shown(rows.value, i, c), n = Number(v.replace(/\s/g, "").replace(",", ".")); return v && Number.isFinite(n) ? { sum: t.sum + n, n: t.n + 1 } : t; }, { sum: 0, n: 0 }));
  return sums.map((s) => (s.n > 1 ? s.sum.toLocaleString(LOCALE, { maximumFractionDigits: 2 }) : ""));
});
</script>
<template>
  <div class="bar">
    <button type="button" @click="addRow">+ Ligne</button><button type="button" @click="addColumn">+ Colonne</button>
    <span class="grow"></span>
    <template v-if="!csv"><button v-for="(s, i) in data" :key="i" type="button" :class="{ on: at === i }" @click="at = i">{{ s.name }}</button></template>
  </div>
  <div class="scroll">
    <table :key="at">
      <thead><tr><th></th><th v-for="(_, c) in rows[0]" :key="c">{{ column(c) }}</th></tr></thead>
      <tbody><tr v-for="(r, i) in rows" :key="i"><th><button type="button" :title="`Supprimer la ligne ${i + 1}`" @click="removeRow(i)">{{ i + 1 }}</button></th><td v-for="(v, c) in r" :key="c" :class="{ formula: v.startsWith('=') }"><input :value="display(i, c)" :title="v.startsWith('=') ? v : undefined" :aria-label="column(c) + (i + 1)" @focus="editing = `${i}:${c}`" @blur="editing = ''" @input="edit(i, c, $event)" /></td></tr></tbody>
      <tfoot><tr><th title="Somme de la colonne">Σ</th><td v-for="(t, c) in total" :key="c" class="sum">{{ t }}</td></tr></tfoot>
    </table>
  </div>
</template>
<style scoped>
.bar { display: flex; gap: 6px; padding: 8px 12px; border-bottom: 1px solid rgba(123,110,246,.16); } .grow { flex: 1; }
.bar button { border: 0; border-radius: 8px; background: #1C1A2E; color: #E8E6F5; padding: 6px 11px; cursor: pointer; font-size: 13px; } .bar button.on { background: #7B6EF6; color: #0B0A12; }
.scroll { flex: 1; min-height: 0; overflow: auto; } table { border-collapse: collapse; font-size: 13.5px; }
th, td { border: 1px solid rgba(123,110,246,.18); } th { background: #151423; color: #9A97B5; font-weight: 600; min-width: 36px; padding: 4px 6px; position: sticky; top: 0; }
th button { border: 0; background: transparent; color: inherit; cursor: pointer; } td input { width: 130px; box-sizing: border-box; border: 0; background: transparent; color: #E8E6F5; padding: 7px 9px; font-family: inherit; } td input:focus { outline: 2px solid #7B6EF6; }
td.formula input { color: #D9D5FF; }
.sum { padding: 6px 9px; color: #D9D5FF; font-weight: 600; background: #100F1A; }
</style>
