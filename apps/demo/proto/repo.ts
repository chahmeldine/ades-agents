// Où vit le code d'un Space : la machine, le dépôt relié et sa branche. Un seul état, lu par
// l'explorateur et par la conversation avec THREE : les deux disent toujours la même chose.
import { reactive } from "vue";
import { onlyHere } from "./docs";

export const NAMES: Record<string, string> = { github: "GitHub", gitlab: "GitLab" };
type Linked = { provider: string; repo: string; branch: string };
export const repo = reactive({
  key: "", ready: false, linked: null as Linked | null, tokens: {} as Record<string, boolean>,
  pending: 0, commits: 0, recent: [] as { id: string; text: string; by: string; at: number }[], branches: [] as string[], copy: "", busy: false, note: "",
});

/** La machine où sont les fichiers : celle de la personne, ou le serveur qui fait tourner ADÈS. */
export const machine = (url: string) => (onlyHere(url) ? "Sur cet ordinateur" : "Sur le serveur ADES SYSTEM");
/** Ce qui n'est pas encore dans le dépôt. */
export const waiting = (n: number) => (n ? `${n} fichier${n > 1 ? "s" : ""} modifié${n > 1 ? "s" : ""} ici, pas encore dans le dépôt` : "Tes changements restent ici jusqu'à « Envoyer ».");
/** La page du service où ouvrir une demande de fusion pour la branche courante. */
export const review = (l: Linked) => {
  const b = encodeURIComponent(l.branch);
  return l.provider === "gitlab" ? `https://gitlab.com/${l.repo}/-/merge_requests/new?merge_request%5Bsource_branch%5D=${b}` : `https://github.com/${l.repo}/compare/${b}?expand=1`;
};

const query = (ws: any) => ({ project: ws.project, space: ws.space });
const why = (e: any) => e.data?.message ?? e.message;
function take(r: any) {
  repo.linked = r?.linked ?? null;
  repo.tokens = r?.tokens ?? {};
  repo.pending = r?.pending ?? 0;
  repo.commits = r?.commits ?? 0;
  repo.recent = r?.recent ?? [];
}
const send = (ws: any, body: Record<string, string>) => $fetch<any>("/api/ui/git", { method: "POST", query: query(ws), headers: { "x-acrom": "git" }, body });

/** Relit le dépôt relié et les changements en attente, sans appeler le service distant. */
export async function loadRepo(ws: any) {
  const key = ws.spaceKey, fresh = key !== repo.key;
  if (fresh) Object.assign(repo, { key, ready: false, linked: null, pending: 0, commits: 0, recent: [], branches: [], copy: "", note: "" });
  const r = await $fetch<any>("/api/ui/git", { query: query(ws) }).catch(() => null);
  if (key !== repo.key) return;
  take(r);
  repo.ready = !!r && typeof r === "object" && "linked" in r;
  if (!fresh) return;
  const cloud = await $fetch<any>("/api/ui/cloud", { query: query(ws) }).catch(() => null);
  if (key === repo.key) repo.copy = cloud?.link?.folder ?? "";
  await loadBranches(ws);
}
async function loadBranches(ws: any) {
  const key = repo.key;
  if (!repo.linked) { repo.branches = []; return; }
  try { const r = await send(ws, { action: "branches" }); if (key === repo.key) repo.branches = r.branches ?? []; }
  catch (e) { if (key === repo.key) repo.note = why(e); }
}
/** Relier, changer de branche, récupérer ou envoyer. Rend le message d'erreur, ou « » si tout va bien. */
export async function act(ws: any, body: Record<string, string>): Promise<string> {
  const key = repo.key;
  repo.busy = true; repo.note = "";
  let error = "";
  try {
    const r = await send(ws, body);
    if (key !== repo.key) return "";
    if ("linked" in r) { take(r); await loadBranches(ws); } else repo.note = r.message;
  } catch (e) { error = why(e); if (key === repo.key) repo.note = error; }
  finally { repo.busy = false; }
  await ws.refresh?.();
  if (key === repo.key) await loadRepo(ws);
  return error;
}
