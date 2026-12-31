// Protéger un Space en lecture, en écriture ou les deux : les deux cases des réglages du Space. L'API garde le réglage ; la page ne fait que le montrer.
import { reactive, watch } from "vue";

export function useProtection(logic: any, ws: any) {
  const items = reactive<Record<string, { r: boolean; w: boolean }>>({});
  const mine = () => items[`${ws.project}|${ws.space}`] ?? { r: false, w: false };

  async function load() {
    if (!ws.project) return;
    const project = ws.project;
    const got = await $fetch<any>("/api/ui/protection", { query: { project } }).catch(() => null);
    if (!got || project !== ws.project) return;
    for (const k of Object.keys(items)) if (k.startsWith(`${project}|`)) delete items[k];
    for (const i of got.items) if (!i.path && !i.fact) items[`${project}|${i.space}`] = { r: i.read, w: i.write };
  }
  watch(() => ws.project, load, { immediate: true });

  async function set(read: boolean, write: boolean) {
    const key = `${ws.project}|${ws.space}`, before = { ...mine() };
    items[key] = { r: read, w: write };
    try {
      await $fetch("/api/ui/protection", { method: "POST", body: { project: ws.project, space: ws.space, read, write } });
      logic.setState({ toast: read || write ? "Protection réglée." : "Plus de protection sur ce Space." });
    } catch {
      items[key] = before;
      logic.setState({ toast: "La protection n'a pas pu être réglée." });
    }
  }

  function patch(out: any) {
    const p = mine();
    out.spProtR = p.r;
    out.spProtW = p.w;
    out.spProtSetR = (e: any) => set(!!e.target.checked, p.w);
    out.spProtSetW = (e: any) => set(p.r, !!e.target.checked);
    return out;
  }
  return { patch, load };
}
