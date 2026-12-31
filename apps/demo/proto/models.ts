// Le sélecteur de modèle de la maquette. Chaque agent a le modèle de son poids (« Auto ») ;
// un autre choix ne vaut que pour la discussion où il est fait, jamais pour les sous-agents.
import { reactive } from "vue";

interface Pick { id: string; name: string; hint: string; effort?: string }
const state = reactive({ list: [] as Pick[], chosen: {} as Record<string, Pick>, slot: "one", loading: false, loaded: false });
const WEIGHT: Record<string, string> = { one: "MAX", two: "XL", three: "L" };
let assigned: Record<string, { name?: string }> = {};
try { state.chosen = JSON.parse(localStorage.getItem("acrom.models") || "{}"); localStorage.removeItem("acrom.model"); } catch {}

/** Ce que les appels aux agents envoient : rien en Auto. */
export const currentModel = () => { const c = state.chosen[state.slot]; return c ? { model: c.id, modelName: c.name, ...(c.effort ? { effort: c.effort } : {}) } : {}; };

async function load() {
  if (state.loaded || state.loading) return;
  state.loading = true;
  try {
    const r: any = await $fetch("/api/models", { query: { view: "mine", kinds: "conversation" } });
    // Un fournisseur sans solde ne répondrait pas : on ne le propose pas.
    state.list = (r.owned ?? []).filter((m: any) => m.via && !/solde à 0/.test(m.via)).map((m: any) => ({ id: m.id, name: m.name, hint: m.via }));
    assigned = r.levels ?? {};
    state.loaded = true;
  } catch { /* on garde Auto */ } finally { state.loading = false; }
}

export function useModels(logic: any, ws: any) {
  function patch(out: any) {
    const level = logic.state.page === "newproject" ? "one" : ws.chatSpace ? "three" : "two";
    const slot = level === "one" ? "one" : `${level}:${ws.project}:${ws.chatSpace}`;
    if (state.slot !== slot) queueMicrotask(() => (state.slot = slot));
    const chosen = state.chosen[slot], auto = { id: "", name: `Auto · ${WEIGHT[level]}`, hint: assigned[level]?.name ?? "Le modèle du poids de cet agent", poids: WEIGHT[level] };
    const effort: Record<string, string> = { low: "Faible", medium: "Moyen", high: "Élevé" };
    out.modelLabel = chosen ? `${chosen.name}${chosen.effort ? ` · ${effort[chosen.effort]}` : ""}` : auto.name;
    if (logic.state.modelOpen) load();
    const save = () => { localStorage.setItem("acrom.models", JSON.stringify(state.chosen)); logic.setState({ mfav: (logic.state.mfav || 0) + 1 }); };
    const rows = [auto, ...state.list];
    out.picker = logic.selecteur(rows, chosen?.id ?? "", chosen?.effort ?? "",
      (m: Pick) => { if (m.id) state.chosen[slot] = { ...m, effort: chosen?.effort }; else delete state.chosen[slot]; save(); },
      (value: string) => { if (!chosen) return; state.chosen[slot] = { ...chosen, effort: value }; save(); });
    if (state.loading && !state.loaded) out.picker.vide = "Recherche de tes modèles…";
    out.modelLogo = out.picker.logo;
    return out;
  }
  return { patch };
}
