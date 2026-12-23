// Outils des agents pour le canevas. Une grande maquette ne tient pas dans le contexte d'un modèle :
// il la lit par planches et la modifie par opérations, le serveur réécrit le fichier.
import { copyFileSync, existsSync, mkdirSync, readFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { z } from "zod";
import { inside, save } from "./files";
import type { ToolDef } from "./types";
import { firstNode, mark } from "./spots";

type Node = { id: string; type: string; x: number; y: number; w: number; h: number; name?: string; [k: string]: any };
type Doc = { w: number; h: number; bg: string; boards: boolean; nodes: Node[]; [k: string]: any };

const holds = (f: Node, n: Node) => n.type !== "frame" && n.x + n.w / 2 >= f.x && n.x + n.w / 2 <= f.x + f.w && n.y + n.h / 2 >= f.y && n.y + n.h / 2 <= f.y + f.h;
/** Même règle que le canevas : un élément appartient à la dernière planche qui contient son centre. */
function boardsOf(doc: Doc) {
  const frames = doc.nodes.filter((n) => n.type === "frame"), content = new Map<Node, Node[]>(frames.map((f) => [f, []]));
  for (const n of doc.nodes) { const f = [...frames].reverse().find((x) => holds(x, n)); if (f) content.get(f)!.push(n); }
  return content;
}
const brief = (n: Node) => ({ id: n.id, type: n.type, name: n.name, x: Math.round(n.x), y: Math.round(n.y), w: Math.round(n.w), h: Math.round(n.h), ...(n.text ? { text: n.text.slice(0, 80) } : {}), ...(n.fill ? { fill: n.fill } : {}), ...(n.fontSize ? { fontSize: n.fontSize } : {}) });
const patch = z.object({ type: z.string().optional(), name: z.string().optional(), x: z.number().optional(), y: z.number().optional(), w: z.number().optional(), h: z.number().optional(), text: z.string().optional(), fill: z.string().optional(), fontSize: z.number().optional(), radius: z.number().optional(), src: z.string().optional(), stroke: z.string().optional(), strokeWidth: z.number().optional() });

export function canvasTools(dir: string, written?: Set<string>, onWrite?: (path: string) => void): ToolDef[] {
  const load = (path: string): Doc => {
    if (!/\.acrom$/i.test(path)) throw new Error("Ce n'est pas un canevas .acrom");
    const full = inside(dir, path);
    return existsSync(full) ? JSON.parse(readFileSync(full, "utf8")) : { w: 1080, h: 1080, bg: "#ffffff", boards: true, nodes: [] };
  };
  const store = (path: string, doc: Doc) => {
    const full = inside(dir, path), backup = join(dirname(full), ".originaux", basename(full));
    // L'état d'avant la première retouche d'un agent reste récupérable.
    if (existsSync(full) && !existsSync(backup)) { mkdirSync(dirname(backup), { recursive: true }); copyFileSync(full, backup); }
    const before = existsSync(full) ? JSON.parse(readFileSync(full, "utf8")) : {};
    save(dir, path, JSON.stringify(doc, null, 1));
    written?.add(path); if (written) mark(written, { path, node: firstNode(before, doc) }); onWrite?.(path);
  };
  const read: ToolDef[] = [
    { name: "read_canvas", description: "Résumé d'un canevas .acrom : ses planches (id, nom, position, taille, nombre d'éléments). À préférer à read_file.", schema: { path: z.string() },
      run: async (a) => {
        const doc = load(a.path), boards = boardsOf(doc);
        const used = new Set([...boards.values()].flat());
        return JSON.stringify({ planches: [...boards].map(([f, c]) => ({ ...brief(f), elements: c.length })), horsPlanche: doc.nodes.filter((n) => n.type !== "frame" && !used.has(n)).slice(0, 60).map(brief) }).slice(0, 38000);
      } },
    { name: "read_board", description: "Les éléments d'une planche.", schema: { path: z.string(), board: z.string() },
      run: async (a) => {
        const found = [...boardsOf(load(a.path))].find(([f]) => f.id === a.board);
        return found ? JSON.stringify({ planche: brief(found[0]), elements: found[1].map(brief) }).slice(0, 38000) : "Planche inconnue.";
      } },
  ];
  if (!written) return read;
  return [...read,
    { name: "arrange_boards", description: "Range des planches par groupes titrés (par exemple Ordinateur et Mobile), avec leur contenu. Les groupes sont placés l'un sous l'autre.", schema: { path: z.string(), groups: z.array(z.object({ title: z.string(), boards: z.array(z.string()) })), perRow: z.number().optional() },
      run: async (a) => {
        const doc = load(a.path), boards = boardsOf(doc), byId = new Map([...boards.keys()].map((f) => [f.id, f]));
        const perRow = Math.max(1, Math.min(40, a.perRow ?? 10)), gap = 120;
        // Les anciens titres de section sont remplacés.
        doc.nodes = doc.nodes.filter((n) => !n.id.startsWith("section-"));
        let y = 0, moved = 0;
        for (const [i, g] of (a.groups as { title: string; boards: string[] }[]).entries()) {
          const list = g.boards.map((id) => byId.get(id)).filter((f): f is Node => !!f);
          if (!list.length) continue;
          doc.nodes.push({ id: `section-${i}`, type: "text", x: 0, y, w: 900, h: 110, text: g.title, fontSize: 84, fill: "#7B6EF6" });
          y += 180;
          let x = 0, row = 0, count = 0;
          for (const f of list) {
            if (count === perRow) { x = 0; y += row + gap; row = 0; count = 0; }
            const dx = x - f.x, dy = y - f.y;
            for (const n of [f, ...boards.get(f)!]) { n.x += dx; n.y += dy; }
            x += f.w + gap; row = Math.max(row, f.h); count++; moved++;
          }
          y += row + 3 * gap;
        }
        if (!moved) return "Aucune planche reconnue : vérifie les identifiants avec read_canvas.";
        store(a.path, doc);
        return `${moved} planches rangées.`;
      } },
    { name: "edit_canvas", description: "Modifie un canevas : changer des éléments (déplacer une planche déplace son contenu), en ajouter (type frame, rect, ellipse, text, line, image) ou en retirer. Crée le fichier s'il n'existe pas.", schema: { path: z.string(), change: z.array(patch.extend({ id: z.string() })).optional(), add: z.array(patch).optional(), remove: z.array(z.string()).optional() },
      run: async (a) => {
        const doc = load(a.path), boards = boardsOf(doc);
        let changed = 0;
        for (const { id, type, ...set } of a.change ?? []) {
          const n = doc.nodes.find((x) => x.id === id);
          if (!n) continue;
          if (n.type === "frame") for (const c of boards.get(n) ?? []) { c.x += (set.x ?? n.x) - n.x; c.y += (set.y ?? n.y) - n.y; }
          Object.assign(n, set); changed++;
        }
        const gone = new Set<string>(a.remove ?? []);
        doc.nodes = doc.nodes.filter((n) => !gone.has(n.id));
        for (const [i, n] of (a.add ?? []).entries()) doc.nodes.push({ type: "rect", x: 0, y: 0, w: 200, h: 120, ...n, id: `a${Date.now().toString(36)}${i}` });
        store(a.path, doc);
        return `${changed} modifiés, ${a.add?.length ?? 0} ajoutés, ${gone.size} retirés.`;
      } },
  ];
}
