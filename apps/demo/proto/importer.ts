import { currentModel } from "./models";
// « Nouveau projet » de la maquette, branché sur un vrai dossier : un chemin dans le message lance l'analyse par ONE.
import { reactive, watch } from "vue";

const PATH = /https:\/\/github\.com\/[\w.-]+\/[\w.-]+|[A-Za-z]:\\[^\n"<>|?*]+/;
const KEPT = ["pNew", "pSeq", "pGone", "spNames", "spSpec", "brTxt", "brUpd", "brAuto", "brSig", "logos", "onExtra", "onGone", "pEdit", "lnkExtra", "added", "inst", "ovGoals", "goals", "tour"];
const MAPS = ["added", "inst", "goals", "lnkExtra", "spNames", "spSpec", "brTxt", "brUpd", "brAuto", "brSig", "logos", "onExtra", "onGone", "pEdit", "tour"];
const SPEC_KEYS = ["obj", "out", "rules", "need"];

/** Réduit une image choisie à une vignette carrée. */
async function thumbnail(file: File) {
  const img = await createImageBitmap(file), c = document.createElement("canvas"), size = 128, k = size / Math.max(img.width, img.height);
  c.width = c.height = size;
  c.getContext("2d")!.drawImage(img, (size - img.width * k) / 2, (size - img.height * k) / 2, img.width * k, img.height * k);
  return c.toDataURL("image/png");
}

export function useImporter(logic: any) {
  const state = reactive({ busy: "", loaded: !!(window as any).__acromPorte });
  // Les projets créés sont mémorisés par le serveur : ils sont là dans tous les navigateurs.
  const kept = () => JSON.stringify(Object.fromEntries(KEPT.map((k) => [k, logic.state[k]])));
  const save = (v: string) => $fetch("/api/ui/projects", { method: "POST", body: JSON.parse(v) }).catch((e) => console.error("[projets]", e));
  if (!(window as any).__acromPorte) $fetch<any>("/api/ui/projects").then((server) => {
    const local = JSON.parse(localStorage.getItem("acrom.projects") || "{}");
    // Le serveur fait foi dès qu'il a gardé quelque chose, même sans projet créé.
    const kepthere = Object.keys(server || {}).length > 0;
    const from = kepthere ? server : local;
    // Les objectifs saisis avant qu'ils soient gardés par le serveur sont repris une fois.
    const goals = from.ovGoals ?? JSON.parse(localStorage.getItem("ades.goals") || "null");
    if (goals) logic.setState({ ovGoals: goals });
    logic.setState({ ...from, ...(goals ? { ovGoals: goals } : {}), ...Object.fromEntries(MAPS.map((k) => [k, { ...logic.state[k], ...from[k] }])) });
    if (!kepthere && local.pNew) save(kept());
    watch(kept, save);
    state.loaded = true;
  }).catch((e) => console.error("[projets]", e));

  /** Pré-remplit le Brief et les Specs quand les documents du projet ont changé. Ce que tu as écrit reste. */
  const filling = new Set<string>();
  async function fill(id: string) {
    if (filling.has(id) || !(logic.state.pNew || []).some((p: any) => p.id === id && p.imported !== false)) return;
    filling.add(id);
    try {
      const r = await $fetch<any>("/api/ui/brief", { method: "POST", body: { id, since: (logic.state.brSig || {})[id] || "" } });
      if (!r.unchanged) {
        const s = logic.state, brTxt = { ...s.brTxt }, brAuto = { ...s.brAuto }, spSpec = { ...s.spSpec };
        let n = 0;
        // La fiche validée par la personne ne se réécrit pas toute seule.
        const fixed = new Set(((s.pNew || []).find((p: any) => p.id === id)?.brief || []).filter((row: any) => row[2] !== "À compléter").map((row: any) => row[0]));
        for (const [k, v] of Object.entries<any>(r.brief)) {
          if (fixed.has(k)) continue;
          const key = `${id}:${k}`;
          if (typeof v !== "string" || !v.trim() || (brTxt[key] !== undefined && brTxt[key] !== brAuto[key])) continue;
          brTxt[key] = brAuto[key] = v.trim(); n++;
        }
        for (const [space, f] of Object.entries<any>(r.specs)) {
          const key = `${id}|${space}`, cur = { ...spSpec[key] };
          for (const k of SPEC_KEYS) if (typeof f?.[k] === "string" && !cur[k]) cur[k] = f[k];
          spSpec[key] = cur;
        }
        logic.setState({
          brTxt, brAuto, spSpec, brSig: { ...s.brSig, [id]: r.sig }, brUpd: { ...s.brUpd, [id]: "par ONE · à l'instant" },
          onExtra: s.onExtra?.[id]?.length ? s.onExtra : { ...s.onExtra, [id]: r.vocabulaire.filter((x: any) => x?.[0] && x?.[1]) },
          logos: r.logo && s.logos?.[id] === undefined ? { ...s.logos, [id]: r.logo } : s.logos,
          toast: `ONE a lu ${r.read} documents et rempli ${n} sections du Brief.`,
        });
      }
    } catch (e: any) { logic.setState({ toast: `Brief non rempli : ${e.data?.message ?? e.message}` }); }
    filling.delete(id);
  }
  watch(() => [logic.state.page, logic.state.sub, logic.state.project, (logic.state.pNew || []).length], ([page, sub, id]) => {
    if (page === "project" && sub === "brief") fill(id as string);
  }, { immediate: true });

  // Historique réel : chaque mission d'agent, avec son état, sa durée et son coût.
  const ROLE: Record<string, string> = { coding: "Codeur", graphic: "Designer", knowledge: "Documentaliste", write: "Rédacteur", legal: "Juriste", marketing: "Growth" };
  const STATE: Record<string, string> = { done: "done", to_validate: "done", waiting: "wait", asking: "wait", validated: "done", doing: "doing", running: "doing", blocked: "block", refused: "block", failed: "block" };
  const when = (iso: string, year = true) => { const d = new Date(iso); return `${d.getDate()} ${d.toLocaleString("fr-FR", { month: "short" })}${year ? ` ${d.getFullYear()}` : ""} · ${d.toTimeString().slice(0, 5)}`; };
  // Tokens d'une mission : lus et écrits, modèle(s), détail par agent (info-bulle).
  const kilo = (n: number) => (n >= 1000 ? `${(n / 1000).toFixed(1).replace(".", ",")} k` : String(n));
  const usageOf = (m: any) => {
    const u: any[] = m.usage || [];
    if (!u.length) return null;
    const tin = u.reduce((a, x) => a + x.tokens_in, 0), tout = u.reduce((a, x) => a + x.tokens_out, 0);
    const models = [...new Set(u.map((x) => x.model).filter(Boolean))];
    return { tin, tout, txt: `${kilo(tin)} lus · ${kilo(tout)} écrits`, model: models.join(" + ") || "modèle inconnu",
      tip: u.map((x) => `${x.agent} · ${x.model || "?"} · ${kilo(x.tokens_in)} lus · ${kilo(x.tokens_out)} écrits${Object.keys(x.tools).length ? ` · outils : ${Object.entries(x.tools).map(([k, v]) => (v > 1 ? `${k} ×${v}` : k)).join(", ")}` : ""}`).join("\n") };
  };
  // Le détail d'une tâche : heures exactes, une ligne par tentative, total avec les sous-missions.
  const HIDDEN = new Set(["wrote", "read", "output_schema"]);
  const detailOf = (m: any) => ({
    created: m.created_at, ended: m.ended_at, seconds: m.seconds, verified: m.verified_at, validated: m.validated_at, answers: m.answers || 0,
    attempts: m.attempts || [], timeline: (m.timeline || []).filter((e: any) => !HIDDEN.has(e.event)),
    total: { ...(m.total || {}), cost: Math.round(((m.total || {}).cost_usd || 0) * 92) / 100 },
  });
  let metas: { project: string; space: string; files: { path: string; line?: number; node?: string }[] }[] = [];
  async function loadHist() {
    try {
      const list = await $fetch<any[]>("/api/ui/missions"), names = logic.state.spNames || {};
      const spaceOf = (m: any) => {
        const name = String(m.agent_name || "").replace(/^(THREE|FIVE|SIX)-/, "");
        const found = Object.keys(names).find((k) => k.startsWith(`${m.project_id}|`) && names[k] === name);
        return m.level === "two" || m.level === "one" ? "" : found ? found.split("|")[1] : ROLE[name.toLowerCase()] ? name.toLowerCase() : /identit|design|graph/i.test(name) ? "graphic" : /doc|cahier|r[ée]dac/i.test(name) ? "write" : /finance/i.test(name) ? "finance" : "coding";
      };
      const realHist = list.map((m) => { const sp = spaceOf(m); return [m.project_id, sp, m.task, ROLE[sp] || "Codeur", when(m.created_at), STATE[m.status] || "doing"]; });
      const realExt = list.map((m) => {
        const mins = m.ended_at ? Math.max(1, Math.round((+new Date(m.ended_at) - +new Date(m.created_at)) / 60000)) : 0;
        return [when(m.created_at, false), m.ended_at ? when(m.ended_at, false) : "", m.ended_at ? `${mins} min` : "en cours", m.requester, m.hours || 0, Math.round((m.cost_usd || 0) * 92) / 100, usageOf(m), detailOf(m)];
      });
      // Données brutes pour les Stats : une ligne par mission réelle.
      const realMis = list.map((m) => {
        const sp = spaceOf(m), d = new Date(m.created_at), u: any[] = m.usage || [];
        return { p: m.project_id, space: sp, spaceName: m.level === "two" ? "Projet" : names[`${m.project_id}|${sp}`] || sp, agent: m.agent_name, task: m.task, state: STATE[m.status] || "doing",
          day: `${d.getFullYear()}-${d.getMonth() + 1}-${d.getDate()}`, mins: m.ended_at ? Math.max(1, Math.round((+new Date(m.ended_at) - +d) / 60000)) : 0,
          cost: Math.round((m.cost_usd || 0) * 92) / 100, tin: u.reduce((a, x) => a + x.tokens_in, 0), tout: u.reduce((a, x) => a + x.tokens_out, 0),
          usage: u.map((x) => ({ model: x.model, tokens_in: x.tokens_in, tokens_out: x.tokens_out, cost: Math.round((x.cost_usd || 0) * 92) / 100 })) };
      });
      metas = list.map((m) => ({ project: m.project_id, space: spaceOf(m), files: m.files || [] }));
      if (JSON.stringify(realHist) !== JSON.stringify(logic.state.realHist) || JSON.stringify(realMis) !== JSON.stringify(logic.state.realMis)) logic.setState({ realHist, realExt, realMis });
    } catch (e) { console.error("[historique]", e); }
  }
  loadHist(); setInterval(loadHist, 10000);

  function chooseLogo(id: string) {
    const input = Object.assign(document.createElement("input"), { type: "file", accept: "image/*" });
    input.onchange = async () => {
      const file = input.files?.[0];
      if (!file) return;
      try { logic.setState({ logos: { ...logic.state.logos, [id]: await thumbnail(file) }, toast: "Logo mis à jour." }); }
      catch { logic.setState({ toast: "Je ne lis pas cette image." }); }
    };
    input.click();
  }

  const me = (text: string) => ({ me: true, one: false, text });
  const one = (text: string) => ({ me: false, one: true, text });
  const add = (more: any[], patch: object = {}) => {
    const d = logic.state.draft || { msgs: [], items: [] };
    logic.setState({ draft: { ...d, ...patch, msgs: [...d.msgs, ...more] }, genOpen: false });
  };
  const call = (url: string, body: any) => $fetch<any>(url, { method: "POST", body }).catch((e) => { throw new Error(e.data?.message ?? e.data?.statusMessage ?? e.message); });

  /** Personne n'a rien dit à ONE : la personne fait tout à la main, sans modèle. */
  const byMyself = () => !(logic.state.draft?.msgs || []).some((m: any) => m.me);
  /** La fiche vide, à remplir soi-même. */
  async function byHand() {
    try {
      const fiche = await call("/api/ui/sheet", { sheet: {}, value: null });
      logic.setState({ page: "newproject", draft: { msgs: [], items: [], fiche } });
    } catch (e: any) { logic.setState({ toast: e.message }); }
  }
  /** Un dossier ou un dépôt existant : lu sans modèle, puis la fiche à compléter. */
  async function fromFolder(path: string) {
    state.busy = "scan";
    try {
      const r = await call("/api/ui/import-scan", { path, manual: true });
      const c = r.counts;
      const fiche = await call("/api/ui/sheet", { sheet: {}, id: "nom", value: r.name.slice(0, 60) });
      const found = `J'ai trouvé ${c.code} fichiers de code, ${c.designs} visuels et ${c.documents + c.legal} documents dans « ${r.name} ».${r.keys.length ? ` Clés attendues (noms seulement) : ${r.keys.join(", ")}.` : ""} Complète la fiche, puis valide.`;
      logic.setState({ page: "newproject", draft: { msgs: [one(found)], items: [], folder: r.path, name: r.name, fiche } });
    } catch (e: any) { logic.setState({ toast: `Je ne peux pas lire ce dossier : ${e.message}` }); }
    state.busy = "";
  }

  async function scan(path: string, text: string) {
    add([me(text)]);
    state.busy = "scan";
    try {
      const r = await call("/api/ui/import-scan", { path });
      const c = r.counts;
      add([one(`${r.intro}\n\nJ'ai trouvé ${c.code} fichiers, dont ${c.designs} visuels et ${c.documents + c.legal} documents.${r.keys.length ? `\nClés attendues (noms seulement) : ${r.keys.join(", ")}` : ""}\n\n${r.questions.map((q: string, i: number) => `${i + 1}. ${q}`).join("\n")}`)], { folder: r.path, name: r.name });
    } catch (e: any) { add([one(`Je ne peux pas lire ce dossier : ${e.message}`)]); }
    state.busy = "";
  }

  // Les fichiers joints pendant cette session, que ONE lit avec le message.
  const attached = async (items: string[] = []) => (await Promise.all(items.map((name) => logic.pieces?.[name]))).filter(Boolean).slice(-5);

  // ONE discute pour de vrai, puis conçoit le projet entier.
  async function talk(text: string) {
    add([me(text)]);
    state.busy = "chat";
    try {
      const msgs = (logic.state.draft?.msgs || []).map((m: any) => ({ me: !!m.me, text: m.text }));
      const d = logic.state.draft, files = await attached(d?.items);
      const r = await call("/api/ui/one", { messages: msgs, files, sheet: d?.fiche?.sheet ?? {}, folder: d?.folder, ...currentModel() });
      const { reply, ...fiche } = r;
      add([one(reply)], { fiche });
    } catch (e: any) { add([one(`Je n'arrive pas à répondre : ${e.message}`)]); }
    state.busy = "";
  }
  /** Un champ de la fiche écrit à la main : le serveur le vérifie, sans modèle. */
  async function edit(id: string, value: unknown) {
    try {
      const fiche = await call("/api/ui/sheet", { sheet: logic.state.draft?.fiche?.sheet ?? {}, id, value });
      logic.setState({ draft: { ...logic.state.draft, fiche } });
    } catch (e: any) { logic.setState({ toast: e.message }); }
  }
  /** La personne a relu la fiche : on crée, ou on importe le dossier. */
  function confirm() {
    const draft = logic.state.draft;
    if (state.busy || !draft?.fiche?.ready) return;
    if (draft.folder) return void generate(draft);
    void create();
  }
  async function create() {
    const draft = logic.state.draft;
    state.busy = "gen";
    try {
      const id = `p${Date.now().toString(36)}`;
      const manual = byMyself(), conversation = draft.msgs.map((m: any) => `${m.me ? "Personne" : "ONE"} : ${m.text}`);
      const r = await call("/api/ui/create", { id, sheet: draft.fiche.sheet, validated: true, conversation, files: await attached(draft.items), manual, ...currentModel() });
      const ROLES: Record<string, string> = { coding: "Codeur", graphic: "Designer", knowledge: "Documentaliste", write: "Rédacteur", image: "Illustrateur", "3d": "Modeleur", movie: "Monteur", audio: "Ingénieur son", mail: "Communicant" };
      const made: { key: string; name: string; type: string; objective: string; out: string; rules: string }[] = r.spaces;
      // Un second Space du même type (« coding~2 ») rejoint les Spaces ajoutés, que l'interface sait déjà afficher.
      const extra = made.filter((s) => s.key.includes("~")).map((s) => s.key);
      const entry = {
        id, ...(manual ? { imported: false } : {}), name: r.name, blurb: r.blurb, brief: r.brief, spaces: made.filter((s) => !s.key.includes("~")).map((s) => s.key), origin: draft.msgs.filter((m: any) => m.me).map((m: any) => m.text), files: [],
        agents: made.map((s) => [ROLES[s.key.split("~")[0]!] || s.name, s.key, s.objective, ""]),
      };
      // L'objectif de chaque Space devient ses consignes, que ses agents lisent et que tu peux corriger.
      const spSpec = { ...logic.state.spSpec, ...Object.fromEntries(made.map((s) => [`${id}|${s.key}`, { obj: s.objective, out: s.out, rules: s.rules, need: s.need }])) };
      logic.setState({ pNew: [...(logic.state.pNew || []), entry], spSpec, added: { ...logic.state.added, [id]: extra }, spNames: { ...(logic.state.spNames || {}), ...Object.fromEntries(made.map((s) => [`${id}|${s.key}`, s.name])) }, draft: null, genOpen: false, brEd: "", page: "project", project: id, sub: "brief", brTab: "obj", toast: `${r.name} est créé, avec ${made.length} Spaces : ${made.map((s) => s.name).join(", ")}.` });
    } catch (e: any) { add([one(`La création a échoué : ${e.message}`)]); }
    state.busy = "";
  }

  async function generate(draft: any) {
    state.busy = "gen";
    const name = draft.fiche.sheet.nom.value;
    try {
      const id = `imp${Date.now().toString(36)}`;
      const answers = draft.msgs.filter((m: any) => m.me && !PATH.test(m.text)).map((m: any) => m.text);
      const r = await call("/api/ui/import", { id, sheet: draft.fiche.sheet, validated: true, path: draft.folder, answers, manual: byMyself() });
      // Les Spaces réellement créés par le serveur.
      const made: { key: string; name: string; type: string }[] = r.spaces;
      const ROLES: Record<string, string> = { coding: "Codeur", graphic: "Designer", write: "Rédacteur", legal: "Juriste", knowledge: "Documentaliste" };
      const entry = {
        id, ...(byMyself() ? { imported: false } : {}), name, blurb: r.blurb, brief: r.brief, spaces: made.map((s) => s.key), origin: answers, files: [],
        agents: made.map((s) => [ROLES[s.key] || s.name, s.key, s.name, ""]),
      };
      logic.setState({ pNew: [...(logic.state.pNew || []), entry], spNames: { ...(logic.state.spNames || {}), ...Object.fromEntries(made.map((s) => [`${id}|${s.key}`, s.name])) }, draft: null, genOpen: false, brEd: "", page: "project", project: id, sub: "brief", brTab: "obj", toast: `${name} est importé : ${r.counts.map((c: any) => `${c.files} dans ${c.name}`).join(", ")}.` });
    } catch (e: any) { add([one(`L'import a échoué : ${e.message}`)]); }
    state.busy = "";
  }

  const projectIds = () => ["orbite", "pagina", "bavard", "lunaire", ...(logic.state.pNew || []).map((p: any) => p.id)].filter((id) => !(logic.state.pGone || []).includes(id));
  function patch(out: any) {
    const draft = logic.state.draft;
    if (state.busy) out.npMsgs = [...out.npMsgs, { think: true, l1: true, text: state.busy === "scan" ? "ONE lit le dossier…" : state.busy === "chat" ? "ONE réfléchit…" : "ONE conçoit le projet : documentation, design system, maquettes, site et API…" }];
    // La même conversation, à droite des autres pages.
    out.oneMsgs = out.npMsgs.map((m: any) => ({ text: m.text, side: m.me ? "flex-end" : "flex-start", bg: m.me ? "#3A3368" : "#1C1A2E" }));
    out.npSend = () => {
      const el = document.getElementById("np-in") as HTMLTextAreaElement | null, text = el?.value.trim() ?? "";
      if (!text || state.busy) return;
      const path = PATH.exec(text)?.[0].trim().replace(/[\\.\s]+$/, "");
      if (!path && !draft?.folder) { el!.value = ""; return void talk(text); }
      el!.value = "";
      // Une adresse donnée en réponse à une question (le dépôt, par exemple) n'est pas une demande d'import.
      if (path && (!draft?.fiche?.filled || /import/i.test(text))) return void scan(path, text);
      if (path) return void talk(text);
      void talk(text);
    };
    // Historique : un clic ouvre ce que la tâche a produit (artefact ou fact), dans son Space.
    out.hDays?.flatMap((d: any) => d.rows).forEach((row: any) => {
      const m = metas[row.idx];
      if (!m || !m.space) return;
      const f = m.files.at(-1);
      // Sans fichier produit, la ligne ouvre le Space sur les vérifications enregistrées.
      if (!f) return;
      row.open = () => { logic.setState({ page: "space", project: m.project, space: m.space, openAt: f ? JSON.stringify(f) : "", toast: m.files.map((x) => x.path + (x.line ? ` (ligne ${x.line})` : "")).join(", ") }); };
    });
    const sel = metas[logic.state.msnSel];
    if (typeof logic.state.msnSel === "number" && sel?.space) out.msnGo = () => logic.setState({ msnSel: "", page: "space", project: sel.project, space: sel.space, openAt: sel.files.at(-1) ? JSON.stringify(sel.files.at(-1)) : "", toast: sel.files.length ? sel.files.map((x: any) => x.path).join(", ") : "Tâche antérieure au suivi des fichiers." });
    const logos = logic.state.logos || {};
    out.brRows = out.brRows?.filter((r: any) => r.id !== "fich");
    out.projectCards?.forEach((card: any) => {
      // La maquette ne donne que le nom : on retrouve le projet par sa position dans la liste.
      const id = projectIds()[out.projectCards.indexOf(card)]!;
      Object.assign(card, { logo: logos[id] || "", noLogo: !logos[id], tile: logos[id] ? "transparent" : card.tile });
    });
    if (out.proj) out.proj = { ...out.proj, logo: logos[logic.state.project] || "" };
    out.pfNoLogo = !logos[logic.state.project];
    // Un logo garde sa transparence : le fond clair ne sert qu’à l’initiale.
    out.pfTile = out.pfNoLogo ? "#E8E6F5" : "transparent";
    out.pfSetLogo = () => chooseLogo(logic.state.project);
    out.pfDelLogo = () => logic.setState({ logos: { ...logos, [logic.state.project]: "" }, toast: "Logo retiré." });
    return out;
  }
  return { patch, state, edit, confirm, byHand, fromFolder };
}
