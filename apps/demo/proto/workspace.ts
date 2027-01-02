import { named } from "./lang";
import { apps, type App } from "./home";
import { currentModel } from "./models";
import { isDesign } from "./types";
// Vrais fichiers et vraies conversations d'un Space, branchés sur la maquette.
import { reactive, watch } from "vue";

export const extOf = (p: string) => (p.includes(".") ? p.split(".").pop()!.toLowerCase() : "");
const parent = (p: string) => p.slice(0, Math.max(0, p.lastIndexOf("/")));
const base = (p: string) => p.slice(p.lastIndexOf("/") + 1);
const PICTURE = /\.(png|jpe?g|gif|webp|svg)$/i;
// L'icône d'un calque, dans le même dessin de page que les fichiers de l'explorateur.
const LAYERS: Record<string, [string, string]> = {
  frame: ["Planche", "M8.500 10v13M15.500 10v13M5.500 13h13M5.500 20h13"], text: ["Texte", "M7 14v-2h10v2M12 12v10M10 22h4"], image: ["Image", "M6 21l4-5 3 3 2-2 3 4zM15 12.500h.5"],
  rect: ["Rectangle", "M6.500 12h11v9h-11z"], ellipse: ["Ellipse", "M12 11.500a5 5 0 1 0 .1 0z"], line: ["Trait", "M7 21l10-9"], path: ["Tracé", "M6 21c3-11 8 1 12-9"],
};
export const layerIcon = (type: string) => { const [t, d] = LAYERS[type] ?? LAYERS.rect!; return { t, c: type === "frame" ? "#7B6EF6" : "#4B4578", d }; };
export const isCanvas = (p: string) => p.endsWith(".acrom") || p.endsWith(".canvas.json");

export function useWorkspace(logic: any, toast: (t: string) => void) {
  const ws = reactive({
    asking: null as null | { text: string; question: string }, reveal: null as null | { path: string; line?: number; node?: string; at: number },
    project: "", space: "", spaceKey: "", entries: [] as any[], dir: "", root: "", menu: false, tabs: [] as string[], views: [""] as string[], view: 0, full: false, settle: null as null | (() => Promise<void>), open: "", version: 0,
    type: "", canvas: null as null | { path: string; selected: string; chosen?: string[]; layers: { id: string; type: string; depth: number; label: string; hidden?: boolean; src?: string }[]; pick: (id: string) => void; remove: (id: string) => void }, web: { px: 0, bd: "none", rad: "0", bg: "transparent" }, ready: false, expanded: {} as Record<string, boolean>, placing: [] as string[], meta: "", newSpace: null as null | (() => void), chatSpace: "", messages: [] as any[], busy: false, draft: "", attached: [] as string[], names: { project: "", spaces: [] as any[] },
  });
  const query = (extra: Record<string, string> = {}) => ({ project: ws.project, space: ws.space, ...extra });
  const raw = (path: string) => `/api/ui/raw?${new URLSearchParams(query({ path, v: String(ws.version) }))}`;
  const fail = (e: any) => toast(e.data?.message ?? e.message);
  const call = (url: string, opts: any = {}) => $fetch<any>(url, opts);

  async function refresh() {
    if (!ws.space) return;
    const key = ws.spaceKey;
    try { const entries = await call("/api/ui/files", { query: query() }); if (key === ws.spaceKey) ws.entries = entries; } catch (e) { fail(e); }
  }
  // Un double-clic sur un SVG ouvre le fichier lui-même ; un clic simple attend donc de savoir s'il est seul.
  let first = "", wait: any;
  function openFile(path: string, itself = false) {
    // Dans un Space graphique, les fichiers sont les calques : un clic sélectionne l'image, ou la pose sur le plan.
    if (isDesign(ws.type) && /\.(xd|figacrom)$/i.test(path) && ws.canvas) return void ws.placing.push(path);
    if (isDesign(ws.type) && PICTURE.test(path) && ws.canvas && !itself) {
      const show = () => { first = ""; const layer = ws.canvas?.layers.find((l) => l.src === path); if (layer) ws.canvas!.pick(layer.id); else if (ws.canvas) ws.placing.push(path); };
      clearTimeout(wait);
      if (!/\.svg$/i.test(path)) return show();
      if (first !== path) { first = path; wait = setTimeout(show, 300); return; }
      first = "";
    }
    if (ws.root && !path.startsWith(`${ws.root}/`)) ws.root = "";
    if (isCanvas(path)) { ws.dir = parent(path); for (let d = ws.dir; d; d = parent(d)) ws.expanded[d] = true; }
    if (!ws.tabs.includes(path)) ws.tabs.push(path);
    ws.open = path;
  }
  /** Ouvre un fichier dans le Space qui le tient. */
  const openIn = (space: string, path: string) => logic.setState({ page: "space", project: ws.project, space, spTab: "files", openAt: JSON.stringify({ path }) });
  function closeTab(path: string) {
    ws.tabs = ws.tabs.filter((t) => t !== path);
    if (ws.open === path) ws.open = ws.full ? "" : ws.tabs.at(-1) ?? "";
    ws.views = ws.views.map((v) => (v === path ? "" : v));
  }
  async function post(what: string, body: any) {
    try { return await call(`/api/ui/${what}`, { method: "POST", query: query(), body }); } catch (e) { fail(e); return null; } finally { await refresh(); }
  }
  /** Envoi par paquets ; « paths » garde l'arborescence d'un dossier importé. */
  async function upload(files: File[], folder = ws.dir, space = ws.space, show = true, unzip = false) {
    const added: string[] = [];
    let skipped = 0;
    const wanted = files.filter((f) => !/(^|\/)(node_modules|\.git|\.nuxt|\.output|dist|\.vercel|\.venv)\//.test((f as any).webkitRelativePath || ""));
    skipped += files.length - wanted.length;
    try {
      for (let i = 0; i < wanted.length; i += 40) {
        const batch = wanted.slice(i, i + 40), form = new FormData();
        form.append("paths", JSON.stringify(batch.map((f: any) => f.webkitRelativePath || f.name)));
        for (const f of batch) form.append("file", f, f.name);
        const r = await call("/api/ui/upload", { method: "POST", query: { project: ws.project, space, dir: folder, ...(unzip ? { unzip: 1 } : {}) }, body: form });
        added.push(...r.added); skipped += r.skipped ?? 0;
      }
    } catch (e) { fail(e); }
    await refresh();
    if (skipped) toast(`${added.length} fichiers importés, ${skipped} laissés de côté (secrets, dépendances ou trop gros)`);
    if (show && isDesign(ws.type) && space === ws.space) ws.placing.push(...added.filter((p) => PICTURE.test(p) || /\.(xd|figacrom)$/i.test(p)));
    return added;
  }
  const pickFiles = (done: (files: File[]) => void, folder = false) => {
    const input = document.createElement("input");
    input.type = "file"; input.multiple = true;
    if (folder) input.webkitdirectory = true;
    input.onchange = () => done([...(input.files ?? [])]);
    input.click();
  };
  const pickFolder = () => pickFiles((files) => upload(files).then((a) => { if (a.length) { toast(`${a.length} fichiers importés`); ws.expanded[a[0]!.split("/")[0]!] = true; } }), true);

  // ---- conversation
  let timer: any;
  // Une seule boucle, même si deux chargements se croisent.
  const again = (ms: number) => { clearTimeout(timer); timer = setTimeout(loadChat, ms); };
  async function loadChat() {
    clearTimeout(timer);
    const project = ws.project, space = ws.chatSpace;
    if (!project) return;
    try {
      const r = await call("/api/ui/chat", { query: { project, space } });
      if (project !== ws.project || space !== ws.chatSpace) return;
      const changed = r.messages.length !== ws.messages.length, finished = ws.busy && !r.busy;
      ws.messages = r.messages; ws.busy = r.busy;
      if (changed || finished) { await refresh(); await learned(project); }
      if (changed) { ws.version++; scrollChat(); }
      // TWO écrit aussi de lui-même : on revient voir, plus vite pendant qu'il travaille.
      again(r.busy ? 2000 : 15000);
    } catch (e) { fail(e); again(15000); }
  }
  /** Ce que TWO a noté dans la fiche apparaît dans le Brief ; ce que tu as écrit reste. */
  async function learned(project: string) {
    const info: Record<string, string> = await call("/api/ui/info", { query: { project, space: "" } }).catch(() => ({}));
    const brTxt = { ...logic.state.brTxt }, brAuto = { ...logic.state.brAuto };
    let n = 0;
    for (const [k, v] of Object.entries(info)) {
      const key = `${project}:${k}`;
      if (brTxt[key] === v || (brTxt[key] !== undefined && brTxt[key] !== brAuto[key])) continue;
      brTxt[key] = brAuto[key] = v; n++;
    }
    if (n) logic.setState({ brTxt, brAuto, brUpd: { ...logic.state.brUpd, [project]: "par TWO · à l'instant" } });
  }
  const scrollChat = () => setTimeout(() => {
    const box = document.querySelector(named('textarea[aria-label^="Message à T"]'))?.closest("aside");
    box?.querySelectorAll<HTMLElement>("div").forEach((d) => { if (d.scrollHeight > d.clientHeight && getComputedStyle(d).overflowY === "auto") d.scrollTop = d.scrollHeight; });
  }, 60);
  async function send() {
    const text = ws.draft.trim() || (ws.attached.length ? "Regarde les fichiers joints." : "");
    if (!text || ws.busy) return;
    const files = ws.attached;
    // « Déploie », « mets en ligne », « publie » à TWO : la mise en ligne est demandée par l'humain.
    if ((!ws.chatSpace || ws.chatSpace === "coding") && /d[ée]ploi|en ligne|publie|publier/i.test(text)) { ws.draft = ""; ws.asking = { text, question: "Je publie le projet : code sur GitHub, site sur Vercel, API sur Render. Les adresses iront dans Liens. On y va ?" }; return; }
    ws.draft = ""; ws.attached = []; ws.busy = true;
    try { await call("/api/ui/chat", { method: "POST", body: { project: ws.project, projectName: ws.names.project, space: ws.chatSpace, spaces: ws.names.spaces, text, files, folder: ws.chatSpace && ws.chatSpace === ws.space ? ws.root : "", ...currentModel() } }); }
    catch (e) { ws.draft = text; ws.attached = files; ws.busy = false; return fail(e); }
    await loadChat();
  }
  async function publish(text: string) {
    ws.draft = ""; ws.busy = true;
    const project = ws.project, asked = call("/api/ui/publish", { method: "POST", body: { project, projectName: ws.names.project, text, ...(ws.chatSpace ? { space: ws.chatSpace, spaceName: ws.names.spaces.find((s: any) => s.key === ws.chatSpace)?.name } : {}) } });
    setTimeout(loadChat, 600);
    try {
      const r = await asked;
      const mine = logic.state.lnkExtra?.[project] || [];
      const add = r.steps.filter((s: any) => s.ok && s.url && !mine.some((l: any) => l[1] === s.url.replace(/^https?:\/\//, ""))).map((s: any) => [s.name, s.url.replace(/^https?:\/\//, ""), s.kind]);
      if (add.length) logic.setState({ lnkExtra: { ...logic.state.lnkExtra, [project]: [...mine, ...add] } });
    } catch (e) { fail(e); }
    ws.busy = false;
    await loadChat();
  }
  // Ouvre le fichier demandé depuis l'Historique dès que le Space est chargé.
  watch(() => [ws.entries.length, logic.state.openAt], () => {
    if (!logic.state.openAt) return;
    const at = JSON.parse(logic.state.openAt);
    if (ws.entries.some((e: any) => e.path === at.path)) { ws.reveal = { ...at, at: Date.now() }; openFile(at.path); logic.setState({ openAt: "" }); }
  });
  // Pièces jointes de la discussion : choisies (plusieurs) ou collées ; les images ont leur aperçu.
  const PIC = /\.(png|jpe?g|gif|webp|svg)$/i;
  const shot = (path: string) => `/api/ui/raw?${new URLSearchParams({ project: ws.project, space: ws.chatSpace || "projet", path })}`;
  const addFiles = async (files: File[]) => { if (files.length) ws.attached.push(...(await upload(files, "", ws.chatSpace || "projet", false, true))); };
  const attach = () => pickFiles(addFiles);
  const attachFolder = () => pickFiles(async (files) => {
    const added = await upload(files, "imports", ws.chatSpace || "projet", false);
    ws.attached.push(...new Set(added.map((p) => p.split("/").slice(0, 2).join("/"))));
  }, true);
  if (typeof document !== "undefined") document.addEventListener("paste", (e) => {
    const t = e.target as HTMLElement | null;
    if (!t?.matches?.(named('textarea[aria-label^="Message à T"]'))) return;
    const files = [...(e.clipboardData?.files ?? [])];
    if (!files.length) return;
    e.preventDefault();
    const stamp = Date.now();
    addFiles(files.map((f, k) => new File([f], f.name && f.name !== "image.png" ? f.name : `collage-${stamp}-${k + 1}.${(f.type.split("/")[1] || "png").replace("jpeg", "jpg")}`, { type: f.type })));
  });

  // Space sans widgets : chaque onglet garde son fichier ; « » est le graphe ou l'accueil. Un fichier s'ouvre dans l'onglet où l'on est.
  watch(() => ws.open, (path) => { ws.views[ws.view] = path; }, { flush: "sync" });
  const goView = (i: number) => { ws.view = i; ws.open = ws.views[i] ?? ""; };
  const dropView = (i: number) => { const at = ws.view > i || (ws.view === i && i === ws.views.length - 1) ? ws.view - 1 : ws.view; ws.views.splice(i, 1); goView(at); };

  // Space à widgets : l'accueil est un onglet à part, et chaque projet ouvert a le sien, avec son dossier et son fichier.
  const tab = reactive({ key: "", id: "", home: false, dir: "" }), kept = new Map<string, { open: string; root: string; tabs: string[] }>();
  let openTab: (t: { id: string; name: string; dir?: string }) => void = () => {};
  const keyOf = (id: string) => `${ws.spaceKey}|${id}`;
  function openApp(a: App, path = a.main) {
    for (let d = parent(path); d; d = parent(d)) ws.expanded[d] = true;
    const id = `app:${a.dir}`, was = kept.get(keyOf(id));
    kept.set(keyOf(id), { root: a.dir, tabs: [], ...was, open: was?.open && path === a.main ? was.open : path });
    openTab({ id, name: a.name, dir: a.dir });
  }
  const showTab = () => {
    const m = tab.home ? null : kept.get(tab.key);
    ws.root = m?.root ?? ""; ws.dir = m?.root ?? ""; ws.tabs = m?.tabs ?? []; ws.open = m?.open ?? "";
  };
  watch(() => tab.key, (key) => { if (key) showTab(); }, { flush: "sync" });
  watch(() => [ws.open, ws.root], () => {
    if (!tab.key || tab.key !== keyOf(tab.id)) return;
    if (!tab.home) return void kept.set(tab.key, { open: ws.open, root: ws.root, tabs: [...ws.tabs] });
    if (!ws.open) return;
    // Un fichier choisi depuis l'accueil s'ouvre dans l'onglet de son projet.
    const path = ws.open, own = ws.type === "Coding" ? apps(ws.entries, ws.names.spaces.find((s: any) => s.key === ws.space)?.name ?? "").filter((a) => !a.dir || path.startsWith(`${a.dir}/`)).sort((a, b) => b.dir.length - a.dir.length)[0] : undefined;
    openApp(own ?? { dir: "", name: ws.type === "Coding" ? "Développement" : "Fichiers", kind: "", files: 0, main: "" }, path);
  });

  // Suit la page affichée par la maquette.
  watch(() => [logic.state.page, logic.state.project, logic.state.space], ([page, project, space]) => {
    const inSpace = page === "space" && space !== "mail";
    const key = inSpace ? `${project}:${space}` : "";
    const chatSpace = page === "space" ? space : "";
    if (ws.project !== project || ws.chatSpace !== chatSpace) { ws.messages = []; ws.busy = false; ws.draft = ""; ws.attached = []; }
    ws.project = project; ws.chatSpace = chatSpace;
    if (ws.spaceKey !== key) { ws.spaceKey = key; ws.space = inSpace ? space : ""; ws.entries = []; ws.dir = ""; ws.root = ""; ws.menu = false; ws.tabs = []; ws.views = [""]; ws.view = 0; ws.open = ""; ws.ready = false; ws.meta = ""; ws.expanded = {}; ws.placing = []; ws.type = ""; ws.canvas = null; }
    if (page === "space" || page === "project") loadChat();
  }, { immediate: true });

  // Le dossier du Space est créé (ou renommé) avec son SPACE.md, puis lu.
  let ensureTimer: any;
  watch(() => ws.meta, (meta) => {
    clearTimeout(ensureTimer);
    if (!meta) return;
    ensureTimer = setTimeout(async () => {
      const m = JSON.parse(meta);
      if (m.space !== ws.space || m.project !== ws.project) return;
      try {
        const r = await call("/api/ui/space", { method: "POST", body: m });
        const id = `${m.project}|${m.space}`;
        if (r.specs && !logic.state.spSpec?.[id]) logic.setState({ spSpec: { ...logic.state.spSpec, [id]: r.specs } });
        await refresh(); ws.ready = true;
      } catch (e) { fail(e); }
    }, ws.ready ? 800 : 0);
  });

  /** Remplace les données factices de l'explorateur et du chat. */
  function patch(out: any) {
    const specs = logic.state.spSpec ?? {};
    // Noms et Specs des Spaces du projet, envoyés aux agents avec chaque message.
    // Renommer un projet ne renomme pas son dossier.
    ws.names.project = logic.state.pEdit?.[logic.state.project]?.folder || out.projName || out.pName || logic.state.project;
    const keys: string[] = out.acromSpaces?.map((s: any) => s.key) ?? [];
    ws.names.spaces = (out.acromSpaces ?? []).map((s: any) => {
      const f = specs[`${ws.project}|${s.key}`] ?? {};
      return { key: s.key, name: s.name, type: s.type, agent: s.agent, need: f.need ?? "", specs: [f.obj && `Objectif : ${f.obj}`, f.out && `Ce qui est attendu : ${f.out}`, f.rules && `Règles : ${f.rules}`, f.need && `Nécessaire : ${f.need}`].filter(Boolean).join("\n") };
    });
    if (ws.chatSpace && !keys.includes(ws.chatSpace)) ws.names.spaces.push({ key: ws.chatSpace, name: out.spTitle, type: out.spType, specs: "" });

    if (ws.space) {
      const here = ws.names.spaces.find((s: any) => s.key === ws.space);
      if (here) {
        const type = here.type, meta = JSON.stringify({ project: ws.project, projectName: ws.names.project, space: ws.space, spaceName: here.name, type, specs: here.specs, fields: specs[`${ws.project}|${ws.space}`] ?? null,
          brief: out.acromBrief?.blurb, spaces: ws.names.spaces.map((s: any) => ({ name: s.name, type: s.type })), agents: [...ws.names.spaces.map((s: any) => ({ name: s.agent || `THREE-${s.name}`, space: s.name, role: "Chef du Space : confie le travail à ses FOURTH et le vérifie." })), ...(out.acromBrief?.agents ?? []).map((a: any) => ({ ...a, space: ws.names.spaces.find((s: any) => s.key === a.space)?.name ?? a.space }))] });
        if (ws.type !== type || ws.meta !== meta) queueMicrotask(() => { ws.type = type; ws.meta = meta; });
      }
    }
    // Code et graphisme : arborescence dépliable. Documents : un dossier à la fois (comme un Drive).
    // SPACE.md reste dans le dossier mais n'apparaît pas : les consignes se lisent dans les réglages du Space.
    const design = isDesign(ws.type), tree = ws.type === "Coding" || ws.type === "Knowledge" || ws.type === "Office" || design;
    const level = (folder: string) => ws.entries.filter((e) => e.path !== "SPACE.md" && parent(e.path) === folder).sort((a, b) => Number(b.folder) - Number(a.folder) || a.path.localeCompare(b.path));
    const walk = (folder: string, depth: number): any[] => level(folder).flatMap((e) => [{ ...e, depth }, ...(tree && e.folder && ws.expanded[e.path] ? walk(e.path, depth + 1) : [])]);
    out.exRows = walk(tree ? ws.root : ws.dir, 0).map((e) => {
      const canvas = design ? ws.canvas : null;
      const layer = canvas?.layers.find((l) => l.src === e.path);
      const name = base(e.path), on = ws.open === e.path || (!!layer && canvas!.selected === layer.id), editing = logic.state.rn === e.path;
      return { ico: logic.icoFichier(name), name: tree && e.folder && !editing ? `${ws.expanded[e.path] ? "▾" : "▸"} ${name}` : name, key: e.path, pad: `${8 + e.depth * 14}px`, tag: e.folder ? "" : extOf(name), dTag: e.folder ? "none" : "inline-block", dIco: e.folder ? "inline-block" : "none", view: !editing, editing, bg: on ? "rgba(123,110,246,0.2)" : "transparent", fg: on ? "#FFFFFF" : "#E8E6F5",
        pick: () => {
          if (!e.folder) { if (tree && !design) ws.dir = parent(e.path); return openFile(e.path); }
          if (!tree) return void (ws.dir = e.path);
          ws.expanded[e.path] = !ws.expanded[e.path]; ws.dir = ws.expanded[e.path] ? e.path : parent(e.path);
          // Graphisme : ouvrir un dossier, c'est ouvrir son espace de travail.
          const board = design && ws.expanded[e.path] && ws.entries.find((x) => parent(x.path) === e.path && isCanvas(x.path));
          if (board) openFile(board.path);
        },
        ren: () => logic.setState({ rn: e.path }), cancel: () => logic.setState({ rn: "" }),
        del: async () => { if (layer) canvas!.remove(layer.id); if (await post("trash", { path: e.path })) { ws.tabs.filter((t) => t === e.path || t.startsWith(`${e.path}/`)).forEach(closeTab); toast(`« ${name} » mis à la corbeille`); } },
        save: async () => {
          const value = (document.getElementById("rn-in") as HTMLInputElement | null)?.value.trim() ?? "";
          if (!value || value.includes("/")) return toast("Choisis un nom sans « / »");
          const to = parent(e.path) ? `${parent(e.path)}/${value}` : value;
          logic.setState({ rn: "" });
          if (to !== e.path && (await post("move", { from: e.path, to }))) {
            // Renommer un dossier déplace aussi les fichiers ouverts dedans.
            const moved = (t: string) => (t === e.path ? to : t.startsWith(`${e.path}/`) ? to + t.slice(e.path.length) : t);
            ws.tabs = ws.tabs.map(moved); ws.views = ws.views.map(moved); ws.open = moved(ws.open); ws.dir = moved(ws.dir);
            if (ws.expanded[e.path]) ws.expanded[to] = true;
          }
        } };
    });
    // Les formes et textes du canevas ouvert apparaissent sous lui : pas de second explorateur.
    const board = design && ws.canvas;
    if (board) {
      const at = out.exRows.findIndex((r: any) => r.key === board.path);
      if (at >= 0) out.exRows.splice(at + 1, 0, ...board.layers.filter((l) => !l.src).map((l) => ({ ico: layerIcon(l.type), name: l.hidden ? `${l.label} (masqué)` : l.label, key: l.id, pad: `${parseInt(out.exRows[at].pad) + 14 + l.depth * 14}px`, tag: l.type === "text" ? "T" : l.type === "frame" ? "#" : "▭", dTag: "inline-block", dIco: "none", view: true, editing: false, bg: (board.chosen ?? [board.selected]).includes(l.id) ? "rgba(123,110,246,0.2)" : "transparent", fg: "#C7C4DE", pick: () => board.pick(l.id), ren: () => board.pick(l.id), del: () => board.remove(l.id), cancel: () => {}, save: () => {} })));
    }
    out.exEmpty = !out.exRows.length;
    out.canUp = !tree && !!ws.dir;
    out.exFolder = tree && ws.type !== "Knowledge";
    // En-têtes des widgets : le vrai fichier ouvert. Taille d'écran : celle choisie dans le menu de la maquette.
    out.ideFile = out.curName = ws.open ? ws.open.split("/").pop() : "aucun fichier";
    if (ws.full !== !!out.isPlein) queueMicrotask(() => (ws.full = !!out.isPlein));
    if (out.isPlein) {
      out.tabsList = ws.views.map((v, i) => ({ name: v ? base(v).replace(/\.md$/i, "") : out.isKnow ? "Graphe" : "Accueil", on: i === ws.view, bg: i === ws.view ? "#0B0A12" : "transparent", fg: i === ws.view ? "#FFFFFF" : "#A9A6C6",
        canClose: ws.views.length > 1, noClose: ws.views.length < 2, pick: () => goView(i), close: () => dropView(i) }));
      out.addTab = () => { ws.views.push(""); goView(ws.views.length - 1); };
    }
    if (out.openTab) openTab = out.openTab;
    const now = ws.space && out.tabNow, key = now ? keyOf(now.id) : "";
    // En entrant dans le Space, on arrive toujours sur son accueil ; les projets ouverts gardent leurs onglets.
    if (now && !now.home && !tab.key.startsWith(keyOf(""))) queueMicrotask(() => { if (!tab.key.startsWith(keyOf(""))) out.tabsList[0].pick(); });
    else if (tab.key !== key) queueMicrotask(() => { if (!now) tab.dir = ""; if (now) Object.assign(tab, { id: now.id, home: now.home, dir: now.dir }); tab.key = key; });
    // L'accueil du Space : le graphe pour Knowledge, la synthèse ailleurs. La messagerie est déjà son propre accueil.
    out.hasHome = ws.type !== "Communication";
    out.grName = out.isKnow ? "Graphe" : "Accueil"; out.grIcon = out.isKnow ? "M6 8.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5zM18 11.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5zM9 20.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5zM8.400 6.600l7.200 1.800M6.600 8.400l1.800 7.200M16.300 10.800l-5.500 5.500" : "M4 11l8-7 8 7v9h-5v-6H9v6H4z";
    out.grOn = String(!ws.open); out.grBg = ws.open ? "transparent" : "rgba(123,110,246,0.2)";
    out.grOpen = () => (now ? out.tabsList[0].pick() : (ws.open = ""));
    if (now) { out.grOn = String(!!now.home); out.grBg = now.home ? "rgba(123,110,246,0.2)" : "transparent"; }
    // La barre des outils nomme le fichier réellement ouvert.
    if (!logic.elemActif()) out.ideNom = out.lecNom = out.curName;
    const web = { px: Number(/(\d+)px\)/.exec(out.webW)?.[1] ?? 0), bd: out.webBd, rad: out.webRad, bg: out.webBg };
    if (JSON.stringify(web) !== JSON.stringify(ws.web)) queueMicrotask(() => (ws.web = web));
    out.exPickDir = pickFolder;
    out.exUp = () => (ws.dir = parent(ws.dir));
    // Projet › Space › dossier ouvert.
    const segs = (tree ? ws.root : ws.dir).split("/").filter(Boolean);
    const openAt = (path: string) => { ws.root = path; ws.dir = path; ws.menu = false; const board = design && ws.entries.find((x) => parent(x.path) === path && isCanvas(x.path)); if (board) openFile(board.path); };
    out.exCrumbs = [{ label: ws.names.project, go: () => logic.setState({ page: "project", sub: "overview", file: "" }), sep: false, fg: "#A9A6C6" },
      { label: out.spTitle, go: () => openAt(""), sep: true, fg: segs.length ? "#A9A6C6" : "#FFFFFF" },
      ...segs.map((seg, k) => ({ label: seg, sep: true, fg: k === segs.length - 1 ? "#FFFFFF" : "#A9A6C6", go: () => openAt(segs.slice(0, k + 1).join("/")) }))];
    // « Ouvrir » : la racine du Space, ou l'un de ses dossiers.
    const here = (p: string) => (tree ? ws.root : ws.dir) === p;
    out.exMenu = ws.menu;
    out.exMenuTog = () => (ws.menu = !ws.menu);
    out.exOpenRows = [{ label: "Racine du Space", n: String(ws.entries.filter((x) => !x.folder && x.path !== "SPACE.md" && !x.path.includes("/")).length), path: "" },
      ...ws.entries.filter((x) => x.folder && !x.path.includes("/")).map((x) => ({ label: x.path, n: String(ws.entries.filter((y) => !y.folder && y.path.startsWith(`${x.path}/`)).length), path: x.path }))]
      .map((r) => ({ ...r, bg: here(r.path) ? "rgba(123,110,246,0.2)" : "transparent", fg: here(r.path) ? "#FFFFFF" : "#C7C4DE", pick: () => openAt(r.path) }));
    out.exOpenLabel = segs.length ? segs[segs.length - 1] : "Racine";
    out.specSpace = () => logic.setState({ spTab: "spec" });
    out.specProject = () => logic.setState({ page: "project", sub: "brief", file: "" });
    out.exPick = () => pickFiles((files) => upload(files).then((a) => a.length && toast(a.length > 1 ? `${a.length} fichiers importés` : `« ${base(a[0]!)} » importé`)));
    out.exNewDir = async () => {
      // Graphisme : un nouveau dossier est un nouvel espace de travail, avec son canevas, au premier niveau.
      const inDir = design ? "" : ws.dir;
      const r = await post("mkdir", { path: inDir ? `${inDir}/Nouveau dossier` : "Nouveau dossier" });
      if (!r) return;
      if (tree && inDir) ws.expanded[inDir] = true;
      if (design) {
        const made = await post("write", { path: `${r.path}/maquette.acrom`, content: JSON.stringify({ w: 1080, h: 1080, bg: "#ffffff", nodes: [] }), fresh: true });
        if (made) { ws.expanded[r.path] = true; openFile(made.path); }
      }
      logic.setState({ rn: r.path });
    };
    ws.newSpace = out.exNewDir;

    const who = ws.chatSpace ? "THREE" : "TWO";
    out.cvMsgs = [
      ...(ws.messages.length ? [] : [{ me: false, ag: true, text: ws.chatSpace ? "Joins un fichier ou dis-moi quoi faire dans ce Space." : "Dis-moi ce que tu veux : je confie le travail aux Spaces.", fg: "#A9A6C6", size: "15px" }]),
      ...ws.messages.flatMap((m) => {
        const clip = m.role === "Toi" ? /\n📎 (.+)$/.exec(m.text) : null, pics = clip ? clip[1]!.split(", ").filter((f: string) => PIC.test(f)) : [];
        const row = { me: m.role === "Toi", ag: m.role !== "Toi", text: pics.length ? m.text.slice(0, clip!.index) + (clip![1]!.split(", ").length > pics.length ? `\n📎 ${clip![1]!.split(", ").filter((f: string) => !PIC.test(f)).join(", ")}` : "") : m.text, pics: pics.map((f: string) => ({ src: shot(f), open: () => window.open(shot(f), "_blank") })), hasPics: !!pics.length, fg: m.kind === "event" ? "#9A97B5" : "#E8E6F5", size: m.kind === "event" ? "13px" : "15px" };
        // Chaque adresse donnée par un agent devient un bouton.
        const urls = m.role === "Toi" || m.kind === "event" ? [] : [...new Set<string>(m.text.match(/https:\/\/[^\s)]+/g) || [])];
        return urls.length ? [row, { linkRow: true, links: urls.map((u) => ({ label: u.replace(/^https:\/\//, "").replace(/\/$/, ""), open: () => window.open(u, "_blank", "noopener") })) }] : [row];
      }),
      ...(ws.asking ? [{ ask: true, text: ws.asking.question, yes: () => { const t = ws.asking!.text; ws.asking = null; publish(t); }, no: () => { ws.asking = null; toast("Publication annulée."); } }] : []),
      ...(ws.busy ? [{ me: false, ag: false, think: true, l2: who.startsWith("TWO-"), l3: !who.startsWith("TWO-"), text: `${who} réfléchit…` }] : []),
    ];
    out.cvCount = "1"; out.cvTitle = "Conversation"; out.cvRows = [];
    out.chVal = ws.draft;
    out.chSet = (e: any) => (ws.draft = e.target.value);
    out.chKey = (e: KeyboardEvent) => { if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); send(); } };
    out.chSend = send;
    out.chFiles = ws.attached.map((name, i) => ({ name: base(name), img: PIC.test(name) ? shot(name) : "", file: !PIC.test(name), remove: () => ws.attached.splice(i, 1) }));
    out.chHasFiles = !!ws.attached.length;
    if (logic.state.page === "space" || logic.state.page === "project") out.plusOptions = [{ label: "Joindre un fichier", court: "Fichier", d: "M7 3h7l5 5v13H7zM14 3v5h5", hint: "Image, PDF, Word, Excel, texte, zip…", pick: () => { logic.setState({ plusOpen: false }); attach(); } }, { label: "Joindre un dossier", court: "Dossier", d: "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z", hint: "Tous ses documents, d'un coup", pick: () => { logic.setState({ plusOpen: false }); attachFolder(); } }];
    return out;
  }
  return Object.assign(ws, { patch, isCanvas, refresh, openFile, openApp, tabDir: () => tab.dir, openIn, closeTab, raw, query, post, upload, pickFiles, pickFolder, toast });
}
