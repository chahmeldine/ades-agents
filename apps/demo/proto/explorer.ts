// L'explorateur de la maquette, branché sur les vrais fichiers des Spaces.
import { reactive, watch } from "vue";

const TEXT = /\.(md|txt|csv|json|ts|js|vue|tsx|jsx|css|html|py|rs|toml|yml|yaml|sh|sql|xml|svg)$/i;

export function useExplorer(logic: any) {
  const listed = reactive({} as Record<string, any[]>), texts = reactive({} as Record<string, string>);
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

  logic.fxSource = {
    files(project: string, space: string) {
      const key = `${project}/${space}`;
      if (!asked.has(key)) { asked.add(key); queueMicrotask(() => load(project, space)); }
      return listed[key] ?? [];
    },
    url,
    text(project: string, space: string, path: string) {
      const key = `${project}/${space}/${path}`;
      const size = listed[`${project}/${space}`]?.find((e) => e.path === path)?.size ?? 0;
      if (!TEXT.test(path) || size > 200_000) return "";
      if (!asked.has(key)) {
        asked.add(key);
        queueMicrotask(() => $fetch<string>(url(project, space, path), { responseType: "text" }).then((t) => (texts[key] = String(t).slice(0, 4000))).catch(fail));
      }
      return texts[key] ?? "";
    },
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

  // En revenant sur la page, les dossiers sont relus : les agents ont pu y travailler.
  watch(() => `${logic.state.page}/${logic.state.sub}`, () => { asked.clear(); });
}
