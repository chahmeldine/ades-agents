// Le sélecteur de modèle de la maquette. Chaque agent a le modèle de son poids (« Auto ») ;
// un autre choix ne vaut que pour la discussion où il est fait, jamais pour les sous-agents.
import { reactive } from "vue";

interface Pick { id: string; name: string; hint: string }
const state = reactive({ list: [] as Pick[], chosen: {} as Record<string, Pick>, slot: "one", loading: false, loaded: false });
const DEFAULT: Record<string, string> = { one: "GPT-6 Astra", two: "GPT-6.2 Astra", three: "GPT-6.2 Sol" };
try { state.chosen = JSON.parse(localStorage.getItem("acrom.models") || "{}"); localStorage.removeItem("acrom.model"); } catch {}

/** Ce que les appels aux agents envoient : rien en Auto. */
export const currentModel = () => { const c = state.chosen[state.slot]; return c ? { model: c.id, modelName: c.name } : {}; };

async function load() {
  if (state.loaded || state.loading) return;
  state.loading = true;
  try {
    const r: any = await $fetch("/api/models", { query: { view: "mine", kinds: "conversation" } });
    // Un fournisseur sans solde ne répondrait pas : on ne le propose pas.
    state.list = (r.owned ?? []).filter((m: any) => m.via && !/solde à 0/.test(m.via)).map((m: any) => ({ id: m.id, name: m.name, hint: m.via }));
    state.loaded = true;
  } catch { /* on garde Auto */ } finally { state.loading = false; }
}

export function useModels(logic: any, ws: any) {
  function patch(out: any) {
    const level = logic.state.page === "newproject" ? "one" : ws.chatSpace ? "three" : "two";
    const slot = level === "one" ? "one" : `${level}:${ws.project}:${ws.chatSpace}`;
    if (state.slot !== slot) queueMicrotask(() => (state.slot = slot));
    const chosen = state.chosen[slot], auto = { id: "", name: `Auto · ${DEFAULT[level]}`, hint: "Le modèle prévu pour cet agent" };
    out.modelLabel = chosen?.name ?? auto.name;
    if (logic.state.modelOpen) load();
    const rows = [auto, ...state.list, ...(state.loading && !state.loaded ? [{ id: "…", name: "Recherche de tes modèles…", hint: "" }] : [])];
    out.modelOptions = rows.map((m) => ({
      label: m.name, hint: m.hint, bg: m.id === (chosen?.id ?? "") ? "#1C1A2E" : "transparent",
      pick: () => {
        if (m.id === "…") return;
        if (m.id) state.chosen[slot] = m; else delete state.chosen[slot];
        localStorage.setItem("acrom.models", JSON.stringify(state.chosen));
        logic.setState({ modelOpen: false, toast: m.id ? `${m.name} répondra dans cette discussion.` : "Cet agent reprend son modèle prévu." });
      },
    }));
    return out;
  }
  return { patch };
}
