// Fusion à trois voies de l'état partagé : ce que j'ai changé depuis `base` s'applique, le reste vient de `theirs`.
// C'est ce qui permet à deux personnes de travailler dans la même équipe sans s'effacer.
const same = (a: any, b: any) => JSON.stringify(a) === JSON.stringify(b);
const isMap = (v: any) => !!v && typeof v === "object" && !Array.isArray(v);
const keyOf = (v: any) => (isMap(v) && v.id !== undefined ? `id:${v.id}` : JSON.stringify(v));

export function merge(base: any, mine: any, theirs: any): any {
  if (same(mine, base)) return theirs;
  if (same(theirs, base) || same(mine, theirs)) return mine;
  if (isMap(mine) && isMap(theirs)) {
    const b = isMap(base) ? base : {}, out: Record<string, any> = {};
    for (const k of new Set([...Object.keys(theirs), ...Object.keys(mine)])) {
      if (k === "__proto__") continue;
      const v = merge(b[k], mine[k], theirs[k]);
      if (v !== undefined) out[k] = v;
    }
    return out;
  }
  if (Array.isArray(mine) && Array.isArray(theirs)) {
    const index = (l: any) => new Map<string, any>((Array.isArray(l) ? l : []).map((v: any) => [keyOf(v), v]));
    const b = index(base), m = index(mine), t = index(theirs);
    const out = [];
    for (const k of new Set([...t.keys(), ...m.keys()])) {
      const v = merge(b.get(k), m.get(k), t.get(k));
      if (v !== undefined) out.push(v);
    }
    return out;
  }
  if (typeof mine === "number" && typeof theirs === "number") return Math.max(mine, theirs);
  return mine;
}
