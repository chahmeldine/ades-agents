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

/** Le niveau d'un agent, d'après la clé de sa fiche : « two|0 », « Space|0 », « Space|1 », « Space|five ». */
export function agentOf(key: string) {
  const cut = key.lastIndexOf("|"), space = key.slice(0, cut), rank = key.slice(cut + 1);
  if (cut < 0 || rank === "six") return null;
  return space === "two" ? { space: "", level: "two" } : { space, level: rank === "0" ? "three" : rank === "five" ? "five" : "four" };
}

interface Skill { id: string; name: string }
interface Rule { project: string; space: string; level: string; skill: string; given: number }
/** Les skills qu'un agent peut lire : ce que dit sa fiche, sinon la règle commune, sinon tous ceux de « Mes skills ». */
export function skillsOf(real: { skills?: Skill[]; skillRules?: Rule[] } | undefined, who: { space: string; level: string }) {
  const rules = real?.skillRules ?? [];
  return (real?.skills ?? []).filter((k) => {
    const rule = rules.find((r) => r.project && r.space === who.space && r.level === who.level && r.skill === k.id) ?? rules.find((r) => !r.project && r.skill === k.id);
    return rule ? !!rule.given : true;
  });
}

export function useModels(logic: any, ws: any) {
  // Les modèles des agents du projet ouvert, relus à chaque changement de page.
  let seen = "";
  const keep = (project: string, r: any) => logic.setState({ agReal: { ...(logic.state.agReal || {}), [project]: r } });
  async function agents(project: string) {
    try { keep(project, await $fetch("/api/ui/agents", { query: { project } })); } catch { seen = ""; }
  }
  async function give(project: string, who: { space: string; level: string }, m: Partial<Pick>, effort?: string) {
    try {
      keep(project, await $fetch("/api/ui/agents", { method: "POST", body: { project, ...who, ...(m.id ? { model: m.id, modelName: m.name, ...(effort ? { effort } : {}) } : {}) } }));
      logic.setState({ toast: m.id ? `${m.name} est maintenant son modèle.` : "Il reprend le modèle de son niveau." });
    } catch (e: any) { logic.setState({ toast: e?.data?.message ?? "Le modèle n'a pas changé." }); }
  }
  // Les skills proposés sur une fiche : les miens et ceux du catalogue. « open » est la fiche où la liste est ouverte.
  const shelf = reactive({ list: [] as any[], open: "", q: "", loading: false, busy: false });
  async function browse() {
    if (shelf.list.length || shelf.loading) return;
    shelf.loading = true;
    try { shelf.list = await $fetch<any[]>("/api/skills"); } catch (e: any) { logic.setState({ toast: e?.data?.message ?? "Skills injoignables" }); } finally { shelf.loading = false; }
  }
  async function teach(project: string, who: { space: string; level: string }, k: Skill, given: boolean) {
    if (shelf.busy) return;
    shelf.busy = true;
    try {
      keep(project, await $fetch("/api/ui/agents/skill", { method: "POST", body: { project, ...who, skill: k.id, given } }));
      logic.setState({ toast: given ? `${k.name} ajouté à cet agent.` : `${k.name} retiré de cet agent.` });
    } catch (e: any) { logic.setState({ toast: e?.data?.message ?? "Les skills n'ont pas changé." }); } finally { shelf.busy = false; }
  }
  function skillSheet(out: any, who: { space: string; level: string }) {
    const s = logic.state, key = `${s.project}|${s.agSel}`, mine = skillsOf(s.agReal?.[s.project], who), open = shelf.open === key;
    out.agSkOn = true;
    out.agSkMine = mine.map((k) => ({ name: k.name, rmLabel: `Retirer ${k.name}`, rm: () => teach(s.project, who, k, false) }));
    out.agSkNone = !mine.length;
    out.agSkLabel = open ? "Fermer" : "Ajouter un skill";
    out.agSkTog = () => { shelf.open = open ? "" : key; shelf.q = ""; if (!open) browse(); };
    out.agSkPick = open;
    out.agSkQ = shelf.q;
    out.agSkSet = (e: any) => { shelf.q = e.target.value; };
    const needle = shelf.q.trim().toLowerCase();
    out.agSkRows = !open ? [] : shelf.list.filter((k) => !mine.some((m) => m.id === k.id) && `${k.name} ${k.description}`.toLowerCase().includes(needle))
      .map((k) => ({ name: k.name, hint: k.description.length > 110 ? `${k.description.slice(0, 110)}…` : k.description, pick: () => teach(s.project, who, k, true) }));
    out.agSkVide = out.agSkRows.length ? "" : shelf.loading ? "Recherche des skills…" : "Aucun skill trouvé";
  }
  /** La fiche d'un agent : choisir son modèle et ses skills. */
  function sheet(out: any) {
    const s = logic.state, where = `${s.project}|${s.page}|${s.sub}`;
    if (!s.reel || !["project", "space"].includes(s.page)) return;
    if (seen !== where) { seen = where; queueMicrotask(() => agents(s.project)); }
    const who = out.agOpen ? agentOf(s.agSel || "") : null;
    if (!who) return;
    const own = s.agReal?.[s.project]?.own.find((o: any) => o.space === who.space && o.level === who.level)?.model;
    if (who.level === "three" || who.level === "four") skillSheet(out, who);
    out.agReset = () => give(s.project, who, {});
    if (!s.agChg) return;
    load();
    const weight = ({ two: "XL", three: "L", four: "M", five: "M" } as Record<string, string>)[who.level]!;
    const auto = { id: "", name: "Automatique", hint: logic.nomModele(s.agReal?.[s.project]?.levels[who.level]?.name), poids: weight };
    out.agPick = logic.selecteur([auto, ...state.list], own?.id ?? "", own?.effort ?? "", (m: Pick) => give(s.project, who, m, own?.effort), (value: string) => own && give(s.project, who, own, value));
    if (state.loading && !state.loaded) out.agPick.vide = "Recherche de tes modèles…";
    out.agPickOn = true;
  }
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
    sheet(out);
    return out;
  }
  return { patch };
}
