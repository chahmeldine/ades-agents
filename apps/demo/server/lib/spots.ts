// Où une tâche a agi : le fichier, et la ligne (code, texte) ou l'élément (maquette) touché.
export interface Spot { path: string; line?: number; node?: string }
const SPOTS = new WeakMap<Set<string>, Map<string, Spot>>();
export function mark(written: Set<string>, spot: Spot) {
  let m = SPOTS.get(written);
  if (!m) SPOTS.set(written, (m = new Map()));
  if (!m.has(spot.path) || spot.line || spot.node) m.set(spot.path, { ...m.get(spot.path), ...spot });
}
export const spotsOf = (written: Set<string>) => [...written].map((p) => SPOTS.get(written)?.get(p) ?? { path: p });
/** Première ligne qui diffère entre deux versions d'un texte. */
export function firstChange(before: string, after: string) {
  const a = before.split("\n"), b = after.split("\n");
  let i = 0;
  while (i < a.length && i < b.length && a[i] === b[i]) i++;
  return i + 1;
}
/** Premier élément ajouté ou modifié entre deux versions d'un canevas. */
export function firstNode(before: { nodes?: any[] }, after: { nodes?: any[] }) {
  const old = new Map((before.nodes ?? []).map((n) => [n.id, JSON.stringify(n)]));
  return (after.nodes ?? []).find((n) => old.get(n.id) !== JSON.stringify(n))?.id as string | undefined;
}
