// Lire un script Sculta pour en faire des curseurs : chaque nombre écrit dans une forme devient une dimension réglable.
// On ne touche qu'aux nombres et aux matières ; le reste du script reste tel que la personne ou l'agent l'a écrit.
export type Size = { key: string; part: string; label: string; value: number; start: number; end: number; whole: boolean };
export type Matter = { part: string; color: [number, number, number]; metallic: number; roughness: number; alpha: number };
type Part = { name: string; start: number; end: number; code: string };

const SHAPES: Record<string, string[]> = {
  box: ["Largeur", "Profondeur", "Hauteur"], cyl: ["Rayon", "Hauteur"], cone: ["Rayon du bas", "Rayon du haut", "Hauteur"], sphere: ["Rayon"], icosphere: ["Rayon"], ellipsoid: ["Rayon en largeur", "Rayon en profondeur", "Rayon en hauteur"],
  capsule: ["Rayon", "Hauteur"], torus: ["Rayon de l'anneau", "Épaisseur"], pipe: ["Rayon extérieur", "Rayon intérieur", "Hauteur"], shell: ["Épaisseur de paroi"], bevel: ["", "Arrondi"], array: ["#Répétitions"], radial: ["#Répétitions"], gear: ["#Dents"],
};
const OPS: Record<string, string> = { cut: "creux", add: "ajout" };

/** Chaque instruction « nom = … », avec ses lignes de suite, sans tenir compte des commentaires ni des textes. */
export function parts(script: string): Part[] {
  const bare = script.replace(/"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|#[^\n]*/g, (m) => (m[0] === "#" ? " ".repeat(m.length) : m[0] + "_".repeat(Math.max(0, m.length - 2)) + m[0]));
  const out: Part[] = [];
  let depth = 0, line = 0;
  for (let i = 0; i <= bare.length; i++) {
    const c = bare[i];
    if (c === "(" || c === "[") depth++;
    else if (c === ")" || c === "]") depth--;
    else if (c === "\n" || c === undefined) {
      const text = bare.slice(line, i), start = /^([A-Za-z_]\w*)\s*=(?!=)/.exec(text);
      if (start) out.push({ name: start[1]!, start: line, end: i, code: "" });
      else if (out.length && /^\s*\||^\s+\S/.test(text)) out.at(-1)!.end = i;
      else if (out.length && depth > 0) out.at(-1)!.end = i;
      if (depth <= 0) { line = i + 1; depth = 0; }
    }
  }
  return out.map((p) => ({ ...p, code: bare.slice(p.start, p.end) }));
}
const title = (s: string) => { const t = s.replace(/^_+/, "").replace(/_/g, " "); return t[0]!.toUpperCase() + t.slice(1); };

/** Les dimensions réglables, dans l'ordre du script. */
export function sizes(script: string): Size[] {
  const out: Size[] = [];
  for (const p of parts(script)) {
    const alone = /^\w+\s*=\s*(-?\d+(?:\.\d+)?)\s*$/.exec(p.code);
    if (alone) {
      const start = p.start + p.code.lastIndexOf(alone[1]!), said = /#\s*(.+)$/.exec(script.slice(p.start, script.indexOf("\n", p.start) + 1 || undefined).trim());
      out.push({ key: p.name, part: "", label: said?.[1]?.trim() || title(p.name), value: +alone[1]!, start, end: start + alone[1]!.length, whole: !alone[1]!.includes(".") && /nombre|dents|count|nb|faces/i.test(p.name) });
      continue;
    }
    const seen: Record<string, number> = {};
    for (const call of p.code.matchAll(/([A-Za-z_]\w*)\(/g)) {
      const names = SHAPES[call[1]!];
      if (!names) continue;
      const inside = [...p.code.slice(0, call.index).matchAll(/\b(cut|add)\(/g)].at(-1), held = inside && open(p.code, inside.index! + inside[0].length) > call.index! ? OPS[inside[1]!] : "";
      const nth = (seen[call[1]! + held] = (seen[call[1]! + held] ?? 0) + 1);
      let at = call.index! + call[0].length;
      const stop = open(p.code, at) - 1;
      for (const n of names) {
        const next = comma(p.code, at, stop), arg = p.code.slice(at, next), num = /^(\s*)(\d+(?:\.\d+)?)\s*$/.exec(arg);
        if (arg.includes("=") && !arg.includes("(")) break;
        if (num && n) {
          const start = p.start + at + num[1]!.length, extra = [held, nth > 1 ? String(nth) : ""].filter(Boolean).join(" ");
          out.push({ key: `${p.name}.${call[1]}${held}${nth}.${n}`, part: title(p.name), label: n.replace("#", "") + (extra ? ` (${extra})` : ""), value: +num[2]!, start, end: start + num[2]!.length, whole: n[0] === "#" });
        }
        if (next >= stop) break;
        at = next + 1;
      }
    }
  }
  return out;
}
/** Position juste après la parenthèse qui ferme celle ouverte avant « at ». */
function open(code: string, at: number) { let d = 1, i = at; for (; i < code.length && d; i++) d += code[i] === "(" || code[i] === "[" ? 1 : code[i] === ")" || code[i] === "]" ? -1 : 0; return i; }
function comma(code: string, at: number, stop: number) { let d = 0; for (let i = at; i < stop; i++) { const c = code[i]; if (c === "(" || c === "[") d++; else if (c === ")" || c === "]") d--; else if (c === "," && !d) return i; } return stop; }

export const resized = (script: string, s: Size, v: number) => script.slice(0, s.start) + String(s.whole ? Math.max(1, Math.round(v)) : Math.round(v * 1000) / 1000) + script.slice(s.end);

const number = (code: string, name: string, or: number) => { const m = new RegExp(`\\b${name}\\s*=\\s*([\\d.]+)`).exec(code); return m ? +m[1]! : or; };
/** Les pièces visibles et leur matière ; celles qui commencent par « _ » ne servent qu'à fabriquer les autres. */
export function matters(script: string): Matter[] {
  return parts(script).filter((p) => p.name[0] !== "_" && /\b[a-z]\w*\(/.test(p.code)).map((p) => {
    const at = p.code.lastIndexOf("mat("), code = at < 0 ? "" : p.code.slice(at, open(p.code, at + 4)), rgb = /color\s*=\s*\(([^)]*)\)/.exec(code)?.[1]?.split(",").map(Number) ?? [];
    return { part: p.name, color: [rgb[0] ?? 0.7, rgb[1] ?? 0.7, rgb[2] ?? 0.72], metallic: number(code, "metallic", 0), roughness: number(code, "roughness", 0.5), alpha: number(code, "alpha", rgb[3] ?? 1) };
  });
}
/** Change la matière d'une pièce (ou de toutes), en gardant son nom et le reste du script. */
export function painted(script: string, part: string, change: Partial<Matter>): string {
  let out = script;
  const now = new Map(matters(script).map((m) => [m.part, m]));
  for (const p of parts(script).reverse()) {
    const was = now.get(p.name);
    if (!was || (part && p.name !== part)) continue;
    const m = { ...was, ...change }, r = (v: number) => Math.round(v * 1000) / 1000;
    const set = `color=(${m.color.map(r).join(", ")}), metallic=${r(m.metallic)}, roughness=${r(m.roughness)}${m.alpha < 1 ? `, alpha=${r(m.alpha)}` : ""}`;
    const at = p.code.lastIndexOf("mat(");
    if (at < 0) { const end = p.start + p.code.trimEnd().length; out = `${out.slice(0, end)} | mat("${p.name}", ${set})${out.slice(end)}`; continue; }
    const from = p.start + at + 4, to = p.start + open(p.code, at + 4) - 1, args: string[] = [];
    for (let i = from; i <= to; ) { const next = p.start + comma(p.code, i - p.start, to - p.start); args.push(out.slice(i, next).trim()); i = next + 1; }
    out = `${out.slice(0, from)}${[...args.filter((a) => a && !/^(color|metallic|roughness|alpha)\s*=/.test(a)), set].join(", ")}${out.slice(to)}`;
  }
  return out;
}

/** Fermé, donc imprimable : chaque arête est partagée par deux faces, une dans chaque sens. */
export function watertight(triangles: Float32Array): boolean {
  const ids = new Map<string, number>(), edges = new Map<string, number>();
  const id = (i: number) => { const k = `${Math.round(triangles[i]! * 1e5)},${Math.round(triangles[i + 1]! * 1e5)},${Math.round(triangles[i + 2]! * 1e5)}`; let n = ids.get(k); if (n === undefined) ids.set(k, (n = ids.size)); return n; };
  for (let i = 0; i < triangles.length; i += 9) {
    const t = [id(i), id(i + 3), id(i + 6)];
    if (t[0] === t[1] || t[1] === t[2] || t[2] === t[0]) continue;
    for (let k = 0; k < 3; k++) { const a = t[k]!, b = t[(k + 1) % 3]!, key = a < b ? `${a}-${b}` : `${b}-${a}`; edges.set(key, (edges.get(key) ?? 0) + (a < b ? 1 : -1)); }
  }
  return edges.size > 0 && [...edges.values()].every((n) => n === 0);
}

/** Les modèles de départ : des scripts complets, à régler avec les curseurs. */
export const STARTERS: [string, string][] = [
  ["Bride", `units("mm")
largeur = 60 # Largeur de la plaque
profondeur = 36 # Profondeur de la plaque
epaisseur = 8 # Épaisseur de la plaque
rayon_moyeu = 11 # Rayon du moyeu
hauteur_moyeu = 8 # Hauteur du moyeu
alesage = 5.5 # Rayon du trou central
vis = 2.5 # Rayon des trous de vis
_plaque = box(largeur, profondeur, epaisseur, z0=0) | bevel(vertical, 4, segs=8)
_moyeu = cyl(rayon_moyeu, epaisseur + hauteur_moyeu, segs=96, z0=0)
_trous = [cyl(vis, 100, segs=48, at=(x, y, 0)) for (x, y) in [(largeur/2 - 8, profondeur/2 - 8), (8 - largeur/2, profondeur/2 - 8), (largeur/2 - 8, 8 - profondeur/2), (8 - largeur/2, 8 - profondeur/2)]]
bride = union([_plaque, _moyeu]) | cut(cyl(alesage, 100, segs=96)) | cut(_trous) | mat("alu", color=(0.48, 0.43, 0.96), metallic=0.6, roughness=0.35)
`],
  ["Boîte à couvercle", `units("mm")
largeur = 80 # Largeur
profondeur = 50 # Profondeur
hauteur = 35 # Hauteur
paroi = 2 # Épaisseur des parois
boite = box(largeur, profondeur, hauteur, z0=0) | cut(box(largeur - 2*paroi, profondeur - 2*paroi, hauteur, z0=paroi)) | mat("boite", color=(0.35, 0.32, 0.6), roughness=0.6)
couvercle = union([box(largeur, profondeur, paroi, z0=hauteur + 12), box(largeur - 2*paroi - 0.4, profondeur - 2*paroi - 0.4, 2*paroi, z0=hauteur + 12 - 1.5*paroi)]) | mat("couvercle", color=(0.66, 0.62, 0.98), roughness=0.6)
`],
  ["Vase", `units("mm")
pied = 25 # Rayon du pied
ventre = 42 # Rayon du ventre
col = 20 # Rayon du col
hauteur = 120 # Hauteur
paroi = 3 # Épaisseur de la paroi
vase = revolve([(0, 0), (pied, 0), (ventre, hauteur*0.4), (col, hauteur*0.85), (col + 5, hauteur), (col + 5 - paroi, hauteur), (col - paroi, hauteur*0.85), (ventre - paroi, hauteur*0.4), (pied - paroi, paroi), (0, paroi)], segs=96) | smooth(40) | mat("ceramique", color=(0.85, 0.83, 1), roughness=0.35)
`],
  ["Engrenage", `units("mm")
nombre_dents = 24 # Nombre de dents
module = 2 # Taille des dents
epaisseur = 8 # Épaisseur
trou = 6 # Diamètre du trou
engrenage = gear(nombre_dents, m=module, h=epaisseur, bore=trou) | mat("acier", color=(0.75, 0.75, 0.8), metallic=1, roughness=0.3)
`],
  ["Table", `units("cm")
largeur = 120 # Largeur
profondeur = 70 # Profondeur
hauteur = 74 # Hauteur
plateau_ep = 3 # Épaisseur du plateau
pied = 5 # Largeur des pieds
plateau = box(largeur, profondeur, plateau_ep, z0=hauteur - plateau_ep) | mat("bois", color=(0.72, 0.5, 0.3), roughness=0.6)
pieds = union([box(pied, pied, hauteur - plateau_ep, z0=0, at=(x, y, 0)) for (x, y) in [(largeur/2 - pied, profondeur/2 - pied), (pied - largeur/2, profondeur/2 - pied), (largeur/2 - pied, pied - profondeur/2), (pied - largeur/2, pied - profondeur/2)]]) | mat("metal noir", color=(0.1, 0.1, 0.12), metallic=0.8, roughness=0.4)
`],
];
