// L'interface est écrite en français. Sur un ordinateur réglé dans une autre langue, elle s'affiche en anglais,
// d'après `en.txt` : une ligne par texte, « français = anglais », « § » tient la place d'une partie variable.
// Ce que la personne ou les agents écrivent (pages, messages, noms de fichiers) n'est jamais traduit.
import source from "./en.txt?raw";

const flat = (s: string) => s.replace(/[’]/g, "'").replace(/\s+/g, " ").trim();
const escape = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

export function reader(text: string) {
  const exact = new Map<string, string>(), loose: [RegExp, string][] = [];
  for (const line of text.split(/\r?\n/)) {
    const at = line.indexOf(" = ");
    if (at < 1) continue;
    const from = flat(line.slice(0, at)), to = line.slice(at + 3).trim();
    if (from.includes("§")) loose.push([new RegExp(`^${from.split("§").map(escape).join("(.*?)")}$`, "s"), to]);
    else exact.set(from, to);
  }
  // Le texte fixe le plus long d'abord : « § fichiers · § » passe avant « § fichiers ».
  loose.sort((a, b) => b[0].source.length - a[0].source.length);
  const known = new Map<string, string | null>();
  const find = (s: string): string | null => {
    const hit = exact.get(s);
    if (hit !== undefined) return hit;
    if (known.has(s)) return known.get(s)!;
    let out: string | null = null;
    for (const [from, to] of loose) {
      const m = from.exec(s);
      if (!m) continue;
      let i = 0;
      out = to.replace(/§/g, () => { const part = m[++i] ?? ""; return exact.get(part.trim()) ?? (part.length < 40 && part !== s ? find(part) ?? part : part); });
      break;
    }
    if (known.size > 4000) known.clear();
    known.set(s, out);
    return out;
  };
  /** Le texte en anglais, avec ses espaces d'origine ; `null` s'il n'est pas connu. */
  return (s: string): string | null => {
    const core = flat(s);
    if (!core || core.length > 600) return null;
    const out = find(core);
    return out === null ? null : /^\s*/.exec(s)![0] + out + /\s*$/.exec(s)![0];
  };
}

export const translate = reader(source);
export const french = typeof navigator === "undefined" || /^fr\b/i.test(navigator.language || "fr");
export const LOCALE = french ? "fr-FR" : "en-GB";
/** Le texte dans la langue de l'interface. */
export const say = (s: string) => (french ? s : translate(s) ?? s);
/** Un sélecteur écrit avec un nom français trouve aussi l'élément une fois traduit. */
export const named = (sel: string) => sel.replace(/\[aria-label(\^?=)("[^"]*"|'[^']*')\]/g, (_, op, v) => `:is([aria-label${op}${v}], [data-fr${op}${v}])`);

const ATTRS = ["title", "placeholder", "aria-label", "alt"];
const OWN = ".monaco-editor, .ProseMirror, .term, [contenteditable=true], [data-brut], script, style, textarea, svg.page";
function text(n: Node) {
  const t = n.nodeValue;
  if (!t || !/\p{L}/u.test(t) || n.parentElement?.closest(OWN)) return;
  const out = translate(t);
  if (out !== null && out !== t) n.nodeValue = out;
}
function attr(e: Element, name: string) {
  const v = e.getAttribute(name);
  if (!v || e.closest("[data-brut]")) return;
  const out = translate(v);
  if (out === null || out === v) return;
  if (name === "aria-label") e.setAttribute("data-fr", v);
  e.setAttribute(name, out);
}
function all(root: Node) {
  if (root.nodeType === 3) return text(root);
  if (root.nodeType !== 1) return;
  const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) text(walk.currentNode);
  for (const e of [root as Element, ...(root as Element).querySelectorAll(ATTRS.map((a) => `[${a}]`).join(","))]) for (const a of ATTRS) attr(e, a);
}
/** Suit l'écran : chaque texte ajouté ou changé passe en anglais avant d'être peint. */
export function speak() {
  if (french || !document.body) return;
  document.documentElement.lang = "en";
  all(document.body);
  new MutationObserver((list) => {
    for (const m of list) {
      if (m.type === "characterData") text(m.target);
      else if (m.type === "attributes") attr(m.target as Element, m.attributeName!);
      else m.addedNodes.forEach(all);
    }
  }).observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ATTRS });
}
