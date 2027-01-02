// Remplace les données factices de la maquette par les vraies, écran par écran (Vault et Modèles).
import { loginKey, parsePasswords, siteOf, type Login } from "./passwords";
import { h, reactive, watch } from "vue";
import { useWorkspace } from "./workspace";
import { useSync } from "./sync";

export const KINDS: Record<string, string> = { conversation: "Conversation", image: "Image", video: "Vidéo", voix: "Voix et audio", decision: "Décision", embeddings: "Embeddings", monde: "Monde (world)" };
const METHOD: Record<string, string> = { abonnement: "Abonnement", api: "Clé API", openrouter: "OpenRouter", huggingface: "Hugging Face", local: "En local" };

export function useLive(logic: any) {
  const live = reactive({ owned: [] as any[], skills: [] as any[], connections: [] as any[], menu: "", toolKind: "", types: [] as string[], url: "" as "" | "skill" | "model", devices: false, passwords: false, sheet: null as any, tool: "", mySk: {} as Record<string, boolean>, levels: {} as Record<string, any>, families: [] as any[], total: 0, kinds: [] as string[], licences: [] as string[], view: "mine", filter: "", sub: {} as Record<string, string>, cats: {} as Record<string, string[]>, selected: null as any, loading: false });
  const toast = (t: string) => logic.setState({ toast: t });
  const ws = useWorkspace(logic, toast);

  let vaultName = "le Vault";
  async function loadVault() {
    try {
      const v: any = await $fetch("/api/vault");
      vaultName = v.name || vaultName;
      const rows = [...v.keys.map((name: string) => ({ name, level: "account", project: "" })),
        // « projet--space » : les clés d'un seul Space. Le coffre peut avoir remplacé « ~ » par « - » dans son nom.
        ...Object.entries<string[]>(v.projects || {}).flatMap(([scope, keys]) => {
          const [project, part] = scope.split("--") as [string, string?];
          const space = part ? [...(logic.state.added?.[project] ?? []), ...(logic.state.pNew?.find((p: any) => p.id === project)?.spaces ?? [])].find((k: string) => k.replace("~", "-") === part.replace("~", "-")) ?? part : "";
          return keys.map((name) => ({ name, level: space ? "space" : "project", project, space }));
        })];
      const login = (r: any) => {
        const l = (v.logins || []).find((x: any) => x.key === r.name && x.project === r.project);
        return l ? { ...r, type: "login", label: l.label, url: l.url, user: l.username } : r;
      };
      logic.setState({ vsec: rows.map((r: any, i) => ({ id: i + 1, space: "", ...login(r), crit: 0 })) });
    } catch (e: any) { logic.setState({ vsec: [] }); toast(`Vault injoignable : ${e.data?.message ?? e.message}`); }
  }
  async function loadModels() {
    live.loading = true;
    try { Object.assign(live, await $fetch("/api/models", { query: { q: logic.state.storeQ || "", kinds: live.kinds.join(","), open: live.licences.length === 1 ? live.licences[0] : "all", view: live.view } })); }
    catch (e: any) { toast(e.data?.message ?? e.message); }
    live.loading = false;
  }
  async function save(entries: [string, string][], login?: { label: string; url: string; username: string }) {
    try {
      const s = logic.state;
      const project = s.vLvl === "project" || s.vLvl === "space" ? s.vProj || s.project : undefined;
      const space = s.vLvl === "space" ? s.vSp : undefined;
      if (s.vLvl === "space" && !space) return toast("Choisis le Space.");
      for (const [key, value] of entries) await $fetch("/api/vault", { method: "POST", body: { key, value, project, space, login } });
      logic.setState({ vm: "" });
      await loadVault();
      toast(`${entries.length > 1 ? `${entries.length} secrets enregistrés` : `${login?.label ?? entries[0]![0]} enregistré`} dans ${vaultName}.`);
    } catch (e: any) { toast(e.data?.message ?? "Nom attendu en majuscules, par exemple GITHUB_TOKEN"); }
  }

  // Un identifiant par appel : chacun garde son adresse, pour ne se remplir que sur son site.
  async function importLogins(logins: Login[], account = false) {
    if (!logins.length) return toast("Aucun identifiant complet dans ce fichier.");
    const s = logic.state;
    const project = !account && (s.vLvl === "project" || s.vLvl === "space") ? s.vProj || s.project : undefined;
    const space = !account && s.vLvl === "space" ? s.vSp : undefined;
    let done = 0;
    for (const { key, value, label, url, username } of logins) {
      try { await $fetch("/api/vault", { method: "POST", body: { key, value, project, space, login: { label, url, username } } }); done++; }
      catch { /* un identifiant refusé n'arrête pas les autres */ }
    }
    logic.setState({ vm: "" });
    await loadVault();
    toast(`${done} identifiant${done > 1 ? "s" : ""} sur ${logins.length} enregistré${done > 1 ? "s" : ""} dans ${vaultName}. Supprime maintenant le fichier exporté.`);
  }

  let timer: any;
  watch(() => [logic.state.storeQ, live.kinds.join(), live.licences.join(), live.view], () => { clearTimeout(timer); timer = setTimeout(loadModels, 300); });
  async function loadStore() {
    live.connections = await $fetch<any[]>("/api/tools").catch(() => []);
    try { live.skills = await $fetch<any[]>("/api/skills"); } catch (e: any) { toast(e.data?.message ?? "Skills injoignables"); }
  }
  async function addTool(tool: string) {
    try { toast((await $fetch<any>("/api/tools/connect", { method: "POST", body: { tool, method: "none", url: "", value: "" } })).message); await loadStore(); }
    catch (e: any) { toast(e.data?.message ?? e.message); }
  }
  async function addSkill(id: string) {
    try { await $fetch("/api/skills", { method: "POST", body: { id } }); await loadStore(); toast("Skill enregistré dans Mes skills."); }
    catch (e: any) { toast(e.data?.message ?? e.message); }
  }
  async function assignLevel(level: string, id: string) {
    const found = live.owned.find((x) => x.id === id);
    if (found) toast("Essai du modèle…");
    try {
      const { via, active, ...model } = found ?? {};
      toast((await $fetch<any>("/api/models/assign", { method: "POST", body: { level, model: found ? model : null } })).message);
    } catch (e: any) { toast(e.data?.message ?? e.message); }
    await loadModels();
  }
  // Agents installés, Spaces ajoutés, noms et fiches : gardés par le serveur (importer.ts ; en équipe, sync.ts).
  // Ce qu'une ancienne version avait gardé dans le navigateur est repris.
  const local = !(window as any).__acromPorte;
  if (local) logic.setState({ inst: { ...logic.state.inst, ...JSON.parse(localStorage.getItem("acrom.inst") || "{}") } });
  if (local) logic.setState(JSON.parse(localStorage.getItem("acrom.spaces") || "{}"));
  // Deux personnes ne doivent pas tirer le même identifiant de projet.
  if (!local) logic.setState({ pSeq: 1_000_000 + Math.floor(Math.random() * 900_000_000) });
  keepTalks(logic);
  useSync(logic);
  loadStore();
  loadVault();
  loadModels();

  const field = (id: string) => document.getElementById(id) as HTMLInputElement | HTMLTextAreaElement | null;
  const toggle = (list: string[], v: string) => (list.includes(v) ? list.filter((x) => x !== v) : [...list, v]);
  const box = (label: string, on: boolean, pick: () => void) => ({ label, on, pick, tick: on ? "✓" : "", bg: on ? "#A79EFA" : "transparent", bd: on ? "#A79EFA" : "rgba(123,110,246,0.45)" });
  /** Liste déroulante à choix multiples. */
  const filter = (id: string, title: string, entries: [string, string][], selected: string[], set: (v: string[]) => void) => ({
    open: live.filter === id,
    toggle: () => (live.filter = live.filter === id ? "" : id),
    label: !selected.length ? `${title} : tout` : selected.length === 1 ? entries.find((e) => e[0] === selected[0])![1] : `${title} : ${selected.length}`,
    options: [box("Tout", !selected.length, () => set([])), ...entries.map(([v, label]) => box(label, selected.includes(v), () => set(toggle(selected, v))))],
  });
  const subTab = (on: boolean, label: string, pick: () => void) => ({ label, pick, on: on ? "true" : "false", line: on ? "#FFFFFF" : "transparent", fg: on ? "#E8E6F5" : "#A9A6C6" });
  const MINE: Record<string, string> = { agents: "Mes agents", skills: "Mes skills", models: "Mes modèles", tools: "Mes outils" };
  const tile = (logo: string) => h("img", { src: logo, alt: "", style: "width:28px;height:28px;background:#fff;border-radius:7px;padding:3px;box-sizing:border-box" });

  const card = (c: any) => ({ hasIc: false, noIc: true, ic: "", ind: [], hasInd: false, ring: "none", menuOpen: false, menu: [], bg: "#7B6EF6", fg: "#0B0A12", ...c,
    ini: String(c.name).charAt(0).toUpperCase(), hasBadges: !!c.badges, hasBtn: !!c.label });
  function sheetFor(f: any, m: any) {
    const usd = (v: number | null) => (v === null ? "non communiqué" : v === 0 ? "gratuit" : `${v.toFixed(2)} $ par million de tokens`);
    return { title: m.name, logo: f.logo, sub: `${f.publisher} · ${KINDS[f.kind]} · ${m.open ? "Open source" : "Propriétaire"}`,
      listTitle: m.rows ? "Ce qu'il sait faire" : "Classements publiés (Design Arena)",
      rows: [...(m.rows ?? []), ["Accès", m.via || (m.active ? "Ajouté" : "pas encore ajouté")], ["Contexte", m.context ? `${Math.round(m.context / 1000)} k tokens` : "non communiqué"], ["Prix en entrée", usd(m.priceIn)], ["Prix en sortie", usd(m.priceOut)]].filter(([k]) => !m.rows || k === "Accès"),
      bench: m.bench ?? [], text: m.desc ?? "" };
  }
  /** L'adresse du modèle : sa page Hugging Face, sinon sa page OpenRouter. */
  function source(f: any) {
    const hf = f.models.find((m: any) => m.hf)?.hf;
    if (hf) return { link: `https://huggingface.co/${hf}`, linkLabel: "Hugging Face" };
    const routed = f.models.find((m: any) => m.source === "OpenRouter")?.id;
    return routed ? { link: `https://openrouter.ai/${routed}`, linkLabel: "OpenRouter" } : { link: "", linkLabel: "" };
  }
  /** La commande équivalente, déduite de l'adresse GitHub du skill. */
  function command(url: string | undefined, name: string) {
    const repo = /^https:\/\/github\.com\/([^/]+\/[^/]+)\//.exec(url ?? "")?.[1];
    return repo ? `npx skills add ${repo} --skill ${name}` : "";
  }
  function patch(vals: any) {
    const out = { ...vals };
    out.devOpen = () => { live.devices = true; };
    out.pwOpen = () => { live.passwords = true; };
    // Proposé une fois, dans le projet et après sa visite : tous ses Spaces peuvent avoir besoin d'un site.
    const s = logic.state;
    if (s.reel && s.page === "project" && s.tour?.[`projet:${s.project}`] && !localStorage.getItem("ades.mdp")) { localStorage.setItem("ades.mdp", "1"); live.passwords = true; }
    out.vAdd = () => {
      if (logic.state.vkind === "login") {
        const [url, user, pass] = ["vl-url", "vl-user", "vl-pass"].map(field);
        const address = url?.value.trim() ?? "", u = user?.value.trim() ?? "", secret = pass?.value ?? "", label = siteOf(address);
        if (!label || !u || !secret) return toast("Il faut l’identifiant, le mot de passe et le lien");
        const key = loginKey(label, u, logic.state.vsec ?? []);
        for (const box of [url, user, pass]) if (box) box.value = "";
        return save([[key, secret]], { label, url: address, username: u });
      }
      const name = field("vk-name"), value = field("vk-val");
      const n = String(name?.value ?? "").trim().toUpperCase().replace(/[\s-]+/g, "_"), v = value?.value ?? "";
      if (!n || !v) return toast("Donne un nom et colle la valeur du secret");
      name!.value = ""; value!.value = "";
      save([[n, v]]);
    };
    out.vImport = () => {
      const box = field("imp-in");
      const logins = parsePasswords(String(box?.value ?? ""));
      if (logins) {
        box!.value = "";
        return void importLogins(logins);
      }
      const entries = String(box?.value ?? "").split(/\r?\n/).flatMap((l) => {
        const m = /^\s*(?:[-*+>]\s+)?(?:export\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*[=:]\s*(.+?)\s*$/.exec(l);
        return m ? [[m[1]!.toUpperCase(), m[2]!.replace(/^(["'])(.*)\1$/, "$2")] as [string, string]] : [];
      });
      if (!entries.length) return toast("Aucun secret trouvé. Format attendu : NOM=valeur");
      box!.value = "";
      save(entries);
    };
    // On ne supprime ni ne modifie rien dans Infisical depuis la démo.
    out.vCards = vals.vCards.map((b: any) => ({ ...b, imp: out.pwOpen, rows: b.rows.map((r: any) => ({ ...r, remove: () => toast(`${r.name} : la suppression se fait dans ${vaultName}.`), edit: () => toast("Premier niveau seulement pour l'instant : tout le compte.") })) }));

    const tab = logic.state.storeTab || "agents";
    // « Ajouter mon skill » et « Ajouter mon modèle » partent d'une adresse.
    if (tab === "skills" || tab === "models") out.stPub = () => (live.url = tab === "skills" ? "skill" : "model");
    out.stFilterOpen = !!live.filter;
    out.stFilterClose = () => (live.filter = "");

    if (tab !== "models") {
      const view = live.sub[tab] || "catalog";
      const selected = live.cats[tab] || [];
      const names: string[] = vals.stCats.slice(1).map((c: any) => c.label);
      out.stSubTabs = [["catalog", "Catalogue"], ["mine", MINE[tab]!]].map(([id, label]) => subTab(view === id, label!, () => (live.sub[tab] = id!)));
      out.stFilters = [filter(tab, "Catégories", names.map((n) => [n, n]), selected, (v) => (live.cats[tab] = v))];
      const keep = (cat: string) => !selected.length || selected.includes(cat);
      if (tab === "skills") {
        const needle = String(logic.state.storeQ || "").toLowerCase();
        out.stSorts = [];
        out.stHasSort = false;
        const cats = [...new Set(live.skills.map((s) => s.category))].sort();
        out.stFilters = [filter(tab, "Catégories", cats.map((n) => [n, n]), selected, (v) => (live.cats[tab] = v))];
        out.storeCards = live.skills.filter((s) => (view === "catalog" || s.mine) && keep(s.category) && `${s.name} ${s.description}`.toLowerCase().includes(needle)).map((s) => {
          const open = () => (live.sheet = { title: s.name, sub: s.stars ? `${s.author} · ★ ${Math.round(s.stars / 1000)} k · mis à jour le ${s.updated}` : `${s.author} le ${s.updated}`, text: s.content, url: s.url,
            savedAs: `Fichiers › Skills › ${s.id}.md`, command: command(s.url, s.name), install: s.mine ? undefined : () => { live.sheet = null; addSkill(s.id); } });
          return card({ name: s.name, sub: `${s.author} · ${s.category}`, does: s.description.length > 140 ? `${s.description.slice(0, 140)}…` : s.description, meta: "SKILL.md", link: s.url ?? "", linkLabel: "GitHub", stop: (e: Event) => e.stopPropagation(), badges: s.mine ? "Dans mes skills" : "", open,
            label: s.mine ? "" : "Installer", toggle: (e?: Event) => { e?.stopPropagation?.(); open(); } });
        });
      } else {
        const typeOk = (c: any) => tab !== "tools" || !live.types.length || live.types.includes(String(c.sub).split(" · ")[1]!);
        if (tab === "tools") {
          out.stSub = "Un outil permet d'agir : serveur MCP, API, commande, navigateur ou script Python exécuté par un agent SIX. Un skill, lui, explique comment faire.";
          out.stFilters = [filter("toolTypes", "Types", ["MCP", "API", "Commande", "Navigateur", "Script Python"].map((n) => [n, n]), live.types, (v) => (live.types = v)), ...out.stFilters];
        }
        out.storeCards = vals.storeCards.filter((c: any) => (view === "catalog" || (tab === "tools" ? live.connections.some((x) => x.tool === c.name) : c.mine)) && keep(c.cat) && typeOk(c)).map((c: any) => {
          if (tab === "tools") {
            const link = live.connections.find((x) => x.tool === c.name);
            const [category, kind] = String(c.sub).split(" · ");
            const free = kind === "Navigateur" || kind === "Script Python"; // aucun accès à fournir
            const done = link ? (link.method === "none" ? "Dans mes outils" : `Connecté · ${({ mcp: "MCP", api: "clé API", token: "jeton" } as any)[link.method]}`) : "";
            return { ...c, sub: category, hasBtn: !link, menuOpen: false, menu: [], label: free ? "Ajouter" : "Connecter", bg: "#7B6EF6", fg: "#0B0A12", ring: "none",
              badges: [kind, done].filter(Boolean).join(" · "), hasBadges: true,
              toggle: (e?: Event) => { e?.stopPropagation?.(); if (free) return addTool(c.name); live.toolKind = kind!; live.tool = c.name; } };
          }
          const installed = !!logic.state.inst?.[c.id] || c.bg === "#1C1A2E";
          return { ...c, hasBtn: !installed, menuOpen: false, menu: [], badges: installed ? "Installé" : c.badges, hasBadges: installed || c.hasBadges };
        });
      }
      out.stNone = !out.storeCards.length;
      // Un nouvel agent ne reçoit que les skills déjà ajoutés.
      out.fmSkills = live.skills.filter((s) => s.mine).map((s) => {
        const on = !!live.mySk[s.id];
        return { label: s.name, bg: on ? "rgba(123,110,246,0.2)" : "transparent", fg: on ? "#D9D5FF" : "#C7C4DE", bd: on ? "rgba(123,110,246,0.55)" : "rgba(123,110,246,0.2)", pick: () => (live.mySk[s.id] = !on) };
      });
    } else {
      out.stSubTabs = ([["catalog", "Catalogue"], ["mine", MINE.models!]] as const).map(([id, label]) => subTab(live.view === id, label, () => (live.view = id)));
      out.stSorts = [];
      out.stHasSort = false;
      out.stFilters = [filter("kinds", "Types", Object.entries(KINDS), live.kinds, (v) => (live.kinds = v))];
      if (live.view === "catalog") out.stFilters.push(filter("licences", "Licence", [["proprietary", "Propriétaire"], ["open", "Open source"]], live.licences, (v) => (live.licences = v)));
      out.storeCards = live.families.map((f) => {
        const mine = !!f.via || f.models.some((m: any) => m.active);
        const owns = (m: any) => !!(m.via || m.active);
        const n = (live.view === "mine" ? f.models.filter(owns) : f.models).length, allOpen = f.models.every((m: any) => m.open);
        const used = Object.entries(live.levels).filter(([, c]: any) => f.models.some((m: any) => m.id === c.id)).map(([k]) => (k === "four" ? "FOURTH" : k.toUpperCase()));
        const toggle = (e?: Event) => { e?.stopPropagation?.(); if (mine) live.menu = live.menu === f.key ? "" : f.key; else live.selected = f; };
        const rest = f.models.filter((m: any) => !owns(m));
        const menu = f.models.map((m: any) => ({ label: owns(m) ? m.name : `${m.name} · à ajouter`, pick: (e?: Event) => { e?.stopPropagation?.(); live.menu = ""; live.sheet = sheetFor(f, m); } }));
        if (mine && rest.length) menu.unshift({ label: `+ Ajouter les ${rest.length} autres versions`, pick: (e?: Event) => { e?.stopPropagation?.(); live.menu = ""; live.selected = { ...f, models: rest }; } });
        return { name: f.family, ini: f.logo ? tile(f.logo) : f.family.charAt(0).toUpperCase(), hasIc: false, noIc: true, ic: "", sub: `${f.publisher} · ${KINDS[f.kind]}`,
          does: f.models[0]?.desc ?? "",
          ...source(f), stop: (e: Event) => e.stopPropagation(),
          meta: f.via || (mine ? "Ajouté" : allOpen ? "À installer ou via une API" : "Clé API ou agrégateur"),
          badges: [allOpen ? "Open source · local" : f.models.some((m: any) => m.open) ? "Propriétaire et ouvert" : "Propriétaire · en ligne", used.length ? `Utilisé par ${used.join(", ")}` : ""].filter(Boolean).join(" · "), hasBadges: true, ind: [], hasInd: false, ring: "none",
          hasBtn: true, label: mine ? `${n} ${n > 1 ? "versions" : "version"} ▾` : "Ajouter", bg: mine ? "#1C1A2E" : "#7B6EF6", fg: mine ? "#D9D5FF" : "#0B0A12",
          menuOpen: live.menu === f.key, menu, open: toggle, toggle };
      });
      out.stHasLevels = true;
      out.stLevels = ["one", "two", "three", "four", "five"].map((level, i) => ({ name: ["ONE", "TWO", "THREE", "FOURTH", "FIVE"][i], value: live.levels[level]?.id ?? "",
        options: [{ value: "", label: level === "five" ? "Règle simple, sans modèle" : "Automatique" }, ...live.owned.map((m) => ({ value: m.id, label: m.name }))],
        pick: (e: any) => assignLevel(level, e.target.value) }));
      out.stNone = !live.loading && !live.families.length;
    }
    // « Mes… » encore vide : rien à chercher, on renvoie au catalogue.
    const mineView = (tab === "models" ? live.view : live.sub[tab]) === "mine";
    if (mineView && !logic.state.storeQ) out.stEmpty = "Rien ici pour le moment. Regarde le Catalogue.";
    const viewOf = (k: string) => (k === "models" ? live.view : live.sub[k]) || "catalog";
    out.stSide = logic.stSideOf(out.storeTabs, tab, viewOf, (k: string, id: string) => {
      out.storeTabs.find((t: any) => t.key === k).pick();
      if (k === "models") live.view = id as typeof live.view;
      else live.sub[k] = id;
    });
    return ws.patch(out);
  }
  return { live, patch, loadModels, loadVault, loadStore, importLogins, ws };
}

/** Les conversations avec ONE restent dans ce navigateur : on peut les rouvrir. */
function keepTalks(logic: any) {
  try { logic.setState({ talks: JSON.parse(localStorage.getItem("acrom.talks") || "[]") }); } catch { /* liste illisible : on repart de zéro */ }
  watch(() => JSON.stringify(logic.state.draft?.msgs?.map((m: any) => ({ me: m.me, text: m.text })) ?? []), () => {
    const draft = logic.state.draft, first = draft?.msgs?.find((m: any) => m.me && m.text);
    if (!first) return;
    draft.id ??= Date.now();
    const talk = { id: draft.id, title: first.text.slice(0, 60), msgs: draft.msgs.map((m: any) => ({ ...m, pics: undefined, hasPics: false })) };
    logic.setState({ talks: [talk, ...(logic.state.talks ?? []).filter((t: any) => t.id !== talk.id)].slice(0, 30) });
    try { localStorage.setItem("acrom.talks", JSON.stringify(logic.state.talks)); } catch { /* stockage plein */ }
  });
}
