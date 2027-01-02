// La documentation publiée : son adresse, et si elle est en retard sur les notes.
export interface Online { url?: string; ts?: string; token?: string; acromTs?: string }
// Ces deux pages s'écrivent toutes seules à chaque action : elles ne disent pas que la personne a changé quelque chose.
const AUTO = ["Historique.md", "Changelog.md"];
/** Une note a changé depuis la dernière mise en ligne. */
export function behind(site: Online, entries: { path: string; folder?: boolean; at: number }[]) {
  const dates = [site.url && site.ts, site.token && site.acromTs].filter(Boolean).map((t) => Date.parse(t as string));
  if (!dates.length) return false;
  const last = Math.min(...dates);
  return entries.some((e) => !e.folder && /\.md$/i.test(e.path) && e.path !== "SPACE.md" && !AUTO.includes(e.path) && e.at > last);
}
/** L'adresse ne marche que sur cet ordinateur : rien à donner à quelqu'un d'autre. */
export const onlyHere = (url: string) => /^https?:\/\/(localhost|127\.|\[::1\]|tauri\.localhost)/i.test(url);
