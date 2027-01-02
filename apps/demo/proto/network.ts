// Le réseau des Spaces d'un projet : où va chaque cube, par où passent les liens, et la route de chaque mission. Aucun dessin ici.
export interface Spot { k: string; x: number; y: number; s: number; w: number; top: number }
export interface Mission { id: number; space: string; task: string; who: string; state: string; key: string; when: string; from: string[]; open: () => void }
export interface Point { x: number; y: number }

export interface Wire { a: string; b: string; real: boolean; both: boolean }

// Les cubes sont posés sur une grille vue de biais, la même que leurs faces : chaque lien suit une arête.
const LABEL = 36;
const columns = (W: number, n: number) => (W < 520 || n <= 5 ? 1 : 2);
const pace = (W: number, n: number) => Math.round(Math.max(70, Math.min(columns(W, n) === 1 ? 170 : 150, (W - 158) / (2 * columns(W, n)))));
/** Les places autour du centre, en pas de grille (colonne, demi-rangée) : les mieux réparties d'abord. */
function seats(cols: number, n: number) {
  const first = cols === 1 ? [[-1, -1], [1, 1], [1, -1], [-1, 1]] : [[-2, 0], [2, 0], [0, -2], [0, 2], [1, -3], [-1, 3], [-1, -3], [1, 3], [2, 2], [-2, -2], [-2, 2], [2, -2]];
  const more: number[][] = [];
  for (let row = -12; row <= 12; row++) for (let col = -cols; col <= cols; col++) if ((row + col) % 2 === 0 && (row || col) && !first.some(([c, r]) => c === col && r === row)) more.push([col, row]);
  more.sort((a, b) => Math.hypot(a[0]!, a[1]! / 2) - Math.hypot(b[0]!, b[1]! / 2) || a[1]! - b[1]!);
  const turn = ([c, r]: number[]) => (Math.atan2(r! / 2, c!) + Math.PI * 2.75) % (Math.PI * 2);
  return [...first, ...more].slice(0, n).sort((a, b) => turn(a) - turn(b));
}
/** La hauteur du cadre : juste ce que les cubes occupent. */
export function height(W: number, n: number) {
  const D = pace(W, n), far = Math.max(0, ...seats(columns(W, n), Math.max(0, n - 1)).map(([, r]) => Math.abs(r!)));
  return Math.round(far * D + 2 * size(D) * (far ? 1 : 1.25) + LABEL + 24);
}
const size = (D: number) => Math.round(Math.max(14, Math.min(46, D * 0.31, (D - LABEL - 4) / 2.25)));
/** Combien de lettres tient le nom d'un cube sans gêner son voisin. */
export const letters = (W: number, n: number) => { const D = pace(W, n); return Math.max(8, Math.min(20, Math.floor((2 * (D - size(D) * 1.25) - 18) / 6.7))); };

/** Knowledge au centre, les autres autour, chacun sur une case de la grille. */
export function layout(spaces: { k: string; title: string; type: string }[], middle: string, W: number, H: number): Spot[] {
  const n = spaces.length, D = pace(W, n), s = size(D), max = letters(W, n), y0 = H / 2 + LABEL / 2;
  const wide = (x: { title: string; type: string }) => Math.min(max, Math.max(x.title.length, x.type.length + 6)) * 6.7 + 18;
  const heart = spaces.find((x) => x.k === middle), rest = spaces.filter((x) => x !== heart), at = seats(columns(W, n), rest.length);
  return [...(heart ? [{ k: heart.k, x: W / 2, y: y0, s: Math.round(s * 1.25), w: wide(heart), top: LABEL }] : []),
    ...rest.map((x, i) => ({ k: x.k, x: W / 2 + at[i]![0]! * D, y: y0 + (at[i]![1]! * D) / 2, s, w: wide(x), top: LABEL }))];
}
/** Vrai si le cube ou le nom de l'un passe sur le cube ou le nom de l'autre. */
export function touch(a: Spot, b: Spot) {
  const boxes = (p: Spot) => [[p.x - p.s, p.y - p.s, p.x + p.s, p.y + p.s], [p.x - p.w / 2, p.y - p.s - p.top, p.x + p.w / 2, p.y - p.s]];
  return boxes(a).some((p) => boxes(b).some((q) => p[0]! < q[2]! && q[0]! < p[2]! && p[1]! < q[3]! && q[1]! < p[3]!));
}

/** Les liens du réseau : chaque Space tient au centre et à ses deux voisins ; « real » marque un vrai échange, de a vers b (ou dans les deux sens). */
export function wires(order: string[], middle: string, real: { from: string; to: string }[]): Wire[] {
  const out = new Map<string, Wire>(), ring = order.filter((k) => k !== middle);
  const add = (a: string, b: string, used: boolean) => {
    if (a === b || !order.includes(a) || !order.includes(b)) return;
    const back = out.get(`${b}|${a}`), same = out.get(`${a}|${b}`);
    if (back) { if (used && back.real) back.both = true; return; }
    if (!same) out.set(`${a}|${b}`, { a, b, real: used, both: false });
  };
  for (const l of real) add(l.from, l.to, true);
  ring.forEach((k, i) => { add(k, middle, false); add(k, ring[(i + 1) % ring.length]!, false); });
  return [...out.values()];
}

const mix = (a: Point, b: Point, t: number): Point => ({ x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t });
const gap = (a: Point, b: Point) => Math.hypot(a.x - b.x, a.y - b.y);
/** Un point tous les « every » pixels le long d'un tracé. */
export function walk(path: Point[], every = 5) {
  const out: Point[] = [];
  for (let i = 1; i < path.length; i++) { const n = Math.max(1, Math.round(gap(path[i - 1]!, path[i]!) / every)); for (let k = 0; k < n; k++) out.push(mix(path[i - 1]!, path[i]!, k / n)); }
  return path.length ? [...out, path[path.length - 1]!] : out;
}
/** Le point à la part u (0 à 1) d'un tracé, et sa direction en degrés. */
export function along(path: Point[], u: number): Point & { turn: number } {
  const all = path.slice(1).map((p, i) => gap(path[i]!, p)), total = all.reduce((a, b) => a + b, 0);
  let left = Math.max(0, Math.min(1, u)) * total, i = 0;
  while (i < all.length - 1 && left > all[i]!) left -= all[i++]!;
  const a = path[i]!, b = path[i + 1] ?? a;
  return { ...mix(a, b, all[i] ? left / all[i]! : 0), turn: (Math.atan2(b.y - a.y, b.x - a.x) * 180) / Math.PI };
}
/** Où poser la flèche : près du milieu, sur une partie droite. */
export function straight(path: Point[]) {
  const flat = (u: number) => Math.abs(along(path, u - 0.07).turn - along(path, u + 0.07).turn) < 1 && Math.abs(along(path, u - 0.07).turn - along(path, u).turn) < 1;
  return along(path, [0.5, 0.42, 0.58, 0.34, 0.66, 0.26, 0.74].find(flat) ?? 0.5);
}
/** Les coudes d'un tracé, arrondis. */
function soften(path: Point[], r = 16) {
  const out = [path[0]!];
  for (let i = 1; i < path.length - 1; i++) {
    const p = path[i]!, a = mix(p, path[i - 1]!, Math.min(0.5, r / (gap(p, path[i - 1]!) || 1))), b = mix(p, path[i + 1]!, Math.min(0.5, r / (gap(p, path[i + 1]!) || 1)));
    for (let t = 0; t <= 1; t += 0.2) out.push(mix(mix(a, p, t), mix(p, b, t), t));
  }
  return [...out, path[path.length - 1]!];
}
/** Le chemin de chaque lien : le long des arêtes, sans passer sur un autre cube ni sur un autre lien quand c'est possible. */
export function routes<T extends Wire>(list: T[], spots: Spot[], W = Infinity): (T & { path: Point[] })[] {
  const at = new Map(spots.map((p) => [p.k, p])), used: Point[] = [], out: (T & { path: Point[] })[] = [];
  for (const w of [...list].sort((x, y) => Number(y.real) - Number(x.real))) {
    const A = at.get(w.a), B = at.get(w.b);
    if (!A || !B) continue;
    const dx = B.x - A.x, dy = B.y - A.y, one = dx / 2 + dy, two = dx / 2 - dy, go = (p: Point, i: number, j: number) => ({ x: p.x + i + j, y: p.y + (i - j) / 2 });
    const shapes: [number, number][][] = Math.abs(one) < 1 || Math.abs(two) < 1 ? [[[one, two]]]
      : [[[one, 0], [0, two]], [[0, two], [one, 0]], [[one / 2, 0], [0, two], [one / 2, 0]], [[0, two / 2], [one, 0], [0, two / 2]]];
    let best = Infinity, path: Point[] = [];
    for (const shape of shapes) for (const shift of [0, -0.26, 0.26, -0.5, 0.5]) {
      const line = [{ x: A.x, y: A.y + shift * A.s }];
      for (const [i, j] of shape) line.push(go(line[line.length - 1]!, i, j));
      const steps = walk(line, 8);
      let cost = (shape.length - 1) * 12 + Math.abs(shift) * 10;
      for (const p of steps) {
        if (p.x < 10 || p.x > W - 10) cost += 40; // hors du cadre
        for (const c of spots) if (c !== A && c !== B) {
          if (Math.abs(p.x - c.x) < c.s + 4 && Math.abs(p.x - c.x) / 2 + Math.abs(p.y - c.y) < c.s + 5) cost += 60;
          else if (Math.abs(p.x - c.x) < c.w / 2 && p.y < c.y - c.s && p.y > c.y - c.s - c.top) cost += 25;
        }
        if (used.some((q) => Math.abs(p.x - q.x) < 6 && Math.abs(p.y - q.y) < 6)) cost += 9;
      }
      if (cost < best) { best = cost; path = line; }
    }
    // Le lien part d'une face du cube et s'arrête sur une face de l'autre.
    const full = soften(path), long = walk(full, 1).length, head = Math.min(0.35, (A.s * 0.62) / long), tail = 1 - Math.min(0.35, (B.s * 0.62) / long);
    const cut = [along(full, head), ...walk(full, 4).slice(1, -1).filter((_, i, l) => (i + 1) / (l.length + 1) > head && (i + 1) / (l.length + 1) < tail), along(full, tail)].map(({ x, y }) => ({ x, y }));
    used.push(...walk(cut, 6));
    out.push({ ...w, path: cut });
  }
  return out;
}

// Les places dans un cube, sous son icône, en parts de sa taille.
const SLOTS = [[0, 0.36], [-0.45, 0.14], [0.45, 0.14], [-0.45, 0.56], [0.45, 0.56], [0, 0.76]] as const;
export interface Dot extends Mission { other: string; slot: number }
/** Les missions montrées : ce qui n'est pas fini d'abord, une mission répétée une seule fois, pas plus que de places. « other » est l'autre Space où elle a lu. */
export function shown(missions: Mission[], known: string[], most = 24): Dot[] {
  const seen = new Set<string>(), full = new Map<string, number>(), out: Dot[] = [];
  const here = missions.filter((m) => known.includes(m.space));
  for (const m of [...here.filter((x) => x.key !== "done"), ...here.filter((x) => x.key === "done")]) {
    const name = `${m.space}|${m.task}`, other = m.from.find((k) => k !== m.space && known.includes(k)) ?? "", spot = other ? [m.space, other].sort().join("|") : m.space, slot = full.get(spot) ?? 0;
    if (out.length >= most || slot >= SLOTS.length || (m.key === "done" && seen.has(name))) continue;
    if (m.key === "done") seen.add(name);
    full.set(spot, slot + 1); out.push({ ...m, other, slot });
  }
  return out;
}
/** Une mission ne se déplace que si elle passe d'un Space à l'autre, et qu'elle n'attend personne. */
export const moves = (m: Dot) => !!m.other && (m.key === "doing" || m.key === "done");
/** Où est une mission à l'instant t (secondes) : dans son cube, ou sur le lien entre le Space lu et le sien (« path » va du Space lu au sien). */
export function place(m: Dot, t: number, home: Spot, path?: Point[]): Point {
  if (!m.other || !path?.length) { const [x, y] = SLOTS[m.slot % SLOTS.length]!; return { x: home.x + x * home.s, y: home.y + y * home.s }; }
  const { x, y } = along(path, moves(m) ? (m.slot * 0.381 + t / (m.key === "doing" ? 5 : 11)) % 1 : 0.5 + (m.slot % 2 ? -1 : 1) * Math.ceil(m.slot / 2) * 0.12);
  return { x, y };
}
