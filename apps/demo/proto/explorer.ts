// L'explorateur de la maquette, branché sur les vrais fichiers des Spaces.
import { reactive, watch } from "vue";

const TEXT = /\.(md|txt|csv|json|ts|js|vue|tsx|jsx|css|html|py|rs|toml|yml|yaml|sh|sql|xml|svg)$/i;

export function useExplorer(logic: any) {
  const listed = reactive({} as Record<string, any[]>), seen = reactive({} as Record<string, any>);
  const tags = reactive({ list: [] as any[] }), clouds = reactive({} as Record<string, any>);
  const asked = new Set<string>();
  const fail = (e: any) => logic.setState({ toast: e.data?.message ?? e.message });
  const query = (project: string, space: string, extra: Record<string, string> = {}) => ({ project, space, ...extra });
  const url = (project: string, space: string, path: string) => `/api/ui/raw?${new URLSearchParams(query(project, space, { path }))}`;

  async function load(project: string, space: string) {
    try { listed[`${project}/${space}`] = await $fetch<any[]>("/api/ui/files", { query: query(project, space) }); } catch (e) { fail(e); }
  }
  async function send(what: string, project: string, space: string, body: any, extra: Record<string, string> = {}) {
    try { return await $fetch<any>(`/api/ui/${what}`, { method: "POST", query: query(project, space, extra), body }); } catch (e) { fail(e); return null; } finally { await load(project, space); }
  }

  async function status(project: string, space: string) {
    try { clouds[`cloud:${project}/${space}`] = await $fetch<any>("/api/ui/cloud", { query: query(project, space) }); } catch (e) { fail(e); }
  }
  async function cloudDo(project: string, space: string, action: string, folder: string) {
    try {
      const r = await $fetch<any>("/api/ui/cloud", { method: "POST", query: query(project, space), headers: { "x-acrom": "cloud" }, body: { action, folder } });
      logic.setState({ toast: action === "unlink" ? "Dossier détaché." : `Synchronisé : ${r.sent} envoyés, ${r.received} reçus${r.conflicts ? `, ${r.conflicts} gardés en double` : ""}.` });
    } catch (e) { fail(e); }
    await Promise.all([status(project, space), load(project, space)]);
  }

  logic.fxSource = {
    files(project: string, space: string) {
      const key = `${project}/${space}`;
      if (!asked.has(key)) { asked.add(key); queueMicrotask(() => load(project, space)); }
      return listed[key] ?? [];
    },
    url,
    // Le contenu à montrer, lu à la demande : une adresse, un texte ou les lignes d'un tableau.
    view(project: string, space: string, path: string, kind: string) {
      if (kind === "image" || kind === "pdf" || kind === "video" || kind === "audio") return url(project, space, path);
      const key = `${project}/${space}/${path}`;
      const size = listed[`${project}/${space}`]?.find((e) => e.path === path)?.size ?? 0;
      if (kind === "text" && size > 500_000) return "";
      if (!asked.has(key)) {
        asked.add(key);
        queueMicrotask(async () => {
          const q = query(project, space, { path });
          try {
            if (kind === "table") seen[key] = (await $fetch<any>("/api/ui/table", { query: q })).sheets[0]?.rows ?? [];
            else if (kind === "page") {
              const html = (await $fetch<any>("/api/ui/html", { query: q })).html.replace(/<\/(p|h\d|li|tr)>/g, "$&\n");
              // Seul le texte est montré : le HTML du document n'est jamais injecté dans la page.
              seen[key] = new DOMParser().parseFromString(html, "text/html").body.textContent?.slice(0, 20_000) ?? "";
            } else {
              const text = String(await $fetch<string>(url(project, space, path), { responseType: "text" }));
              seen[key] = text.includes("\u0000") ? "Ce fichier n'est pas du texte." : text.slice(0, 20_000);
            }
          } catch (e) { fail(e); }
        });
      }
      return seen[key] ?? (kind === "table" ? [] : "");
    },
    write(project: string, space: string, path: string, content: string) {
      const key = `${project}/${space}/${path}`;
      send("write", project, space, { path, content }).then((r) => { if (r) { seen[key] = content; logic.setState({ toast: "Enregistré." }); } });
    },
    // Donner le fichier à lire à ONE, comme une pièce jointe.
    async attach(project: string, space: string, path: string, name: string) {
      try {
        const bytes = new Uint8Array(await (await fetch(url(project, space, path))).arrayBuffer());
        if (bytes.length > 8_000_000) return void logic.setState({ toast: "Ce fichier est trop gros pour ONE (8 Mo maximum)." });
        let binary = "";
        for (let i = 0; i < bytes.length; i += 32_768) binary += String.fromCharCode(...bytes.subarray(i, i + 32_768));
        logic.pieces = { ...logic.pieces, [name]: Promise.resolve({ name, data: btoa(binary) }) };
        const draft = logic.state.draft ?? { msgs: [], items: [] };
        logic.setState({ draft: { ...draft, items: [...draft.items.filter((i: string) => i !== name), name] } });
      } catch (e) { fail(e); }
    },
    labels() {
      if (!asked.has("labels")) { asked.add("labels"); queueMicrotask(() => $fetch<any[]>("/api/ui/labels").then((r) => (tags.list = r)).catch(fail)); }
      return tags.list;
    },
    setLabels(project: string, space: string, path: string, labels: string[]) {
      $fetch<any[]>("/api/ui/labels", { method: "POST", body: { project, space, path, labels } }).then((r) => (tags.list = r)).catch(fail);
    },
    cloud(project: string, space: string) {
      const key = `cloud:${project}/${space}`;
      if (!asked.has(key)) { asked.add(key); queueMicrotask(() => status(project, space)); }
      return clouds[key] ?? null;
    },
    cloudDo: (project: string, space: string, action: string, folder = "") => cloudDo(project, space, action, folder),
    mkdir: (p: string, s: string, path: string) => send("mkdir", p, s, { path }),
    move: (p: string, s: string, from: string, to: string) => send("move", p, s, { from, to }),
    trash: (p: string, s: string, path: string) => send("trash", p, s, { path }),
    async upload(p: string, s: string, dir: string, files: File[]) {
      let added = 0;
      for (let i = 0; i < files.length; i += 40) {
        const batch = files.slice(i, i + 40), form = new FormData();
        form.append("paths", JSON.stringify(batch.map((f) => f.name)));
        for (const f of batch) form.append("file", f, f.name);
        added += (await send("upload", p, s, form, { dir }))?.added.length ?? 0;
      }
      logic.setState({ toast: added === files.length ? `${added} fichier${added > 1 ? "s" : ""} importé${added > 1 ? "s" : ""}.` : `${added} sur ${files.length} importés (secrets ou fichiers trop gros laissés de côté).` });
    },
    download(p: string, s: string, path: string, name: string) {
      const a = document.createElement("a");
      a.href = url(p, s, path); a.download = name; a.click();
    },
    open: (project: string, space: string, path: string) => logic.setState({ page: "space", project, space, spTab: "files", openAt: JSON.stringify({ path }), toast: "" }),
  };

  const synced = new Set<string>();
  watch(() => (logic.state.page === "files" ? (logic.state.fpath ?? []).slice(0, 2).join("/") : ""), async (where) => {
    const [project, space] = where.split("/");
    if (!project || !space || project.startsWith("@") || synced.has(where)) return;
    synced.add(where);
    await status(project, space);
    if (clouds[`cloud:${where}`]?.link) await cloudDo(project, space, "sync", "");
  });

  // En revenant sur la page, les dossiers sont relus : les agents ont pu y travailler.
  watch(() => `${logic.state.page}/${logic.state.sub}`, () => { asked.clear(); });
}
