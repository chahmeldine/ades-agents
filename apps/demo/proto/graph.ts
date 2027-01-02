// Le graphe des notes, dans la forme qu'attend force-graph, qui les place et les dessine.
export interface Dot { id: string; path: string; title: string; file?: { space: string; path: string }; links: number; r: number; x?: number; y?: number; vx?: number; vy?: number }
export interface Edge { source: Dot; target: Dot }
type Raw = { nodes: { path: string; title: string }[]; files?: { path: string; title: string; file: { space: string; path: string } }[]; edges: { from: string; to: string }[] };

/** Construit le graphe ; une note déjà placée garde sa place, pour qu'une modification ne fasse pas tout sauter. */
export function build(raw: Raw, before: Dot[] = []): { nodes: Dot[]; links: Edge[] } {
  const known = new Map(before.map((d) => [d.path, d]));
  const nodes: Dot[] = [...raw.nodes, ...(raw.files ?? [])].map((n) => {
    const old = known.get(n.path);
    return { id: n.path, path: n.path, title: n.title, ...("file" in n ? { file: n.file as Dot["file"] } : {}), links: 0, r: 5, ...(old?.x === undefined ? {} : { x: old.x, y: old.y }) };
  });
  const at = new Map(nodes.map((d) => [d.path, d])), links: Edge[] = [], seen = new Set<string>();
  for (const { from, to } of raw.edges) {
    const a = at.get(from), b = at.get(to), id = [from, to].sort().join("\n");
    if (!a || !b || a === b || seen.has(id)) continue; // deux notes qui se citent : un seul trait
    seen.add(id); a.links++; b.links++; links.push({ source: a, target: b });
  }
  for (const d of nodes) d.r = d.file ? (/\.(png|jpe?g|gif|webp|svg)$/i.test(d.path) ? 11 : 3.5) : 5 + Math.min(11, Math.sqrt(d.links) * 2.6);
  return { nodes, links };
}
