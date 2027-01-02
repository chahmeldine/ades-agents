// Ouvrir un fichier SVG pour le retoucher sur place, sans le réécrire (éditeur SVG de Grida, MIT).
// L'éditeur insère le fichier tel quel dans la page : rien n'y entre sans passer par `flaw`.
import type { SvgEditor } from "@grida/svg-editor";

export type El = { localName: string; namespaceURI: string | null; attributes: ArrayLike<{ name: string; value: string }>; children: ArrayLike<El>; textContent: string | null };
const SVG = "http://www.w3.org/2000/svg";
const ACTIVE = ["script", "foreignobject", "iframe", "object", "embed", "handler", "listener"];
const OUTSIDE = /url\(\s*["']?\s*(?!["']?\s*#)|@import|\\|expression\(/i, INLINE = /^data:image\/(png|jpe?g|gif|webp);/i;

/** Une feuille de style du SVG vaudrait pour toute la page : on n'accepte que des classes et des identifiants. */
export function looseStyle(css: string) {
  const plain = css.replace(/\/\*[\s\S]*?\*\//g, "").replace(/<!--|-->/g, "");
  if (OUTSIDE.test(plain) || plain.includes("@")) return true;
  return [...plain.matchAll(/([^{}]*)\{[^{}]*\}/g)].some((m) => m[1]!.split(",").some((s) => !/^[.#][\w-]+$/.test(s.trim()))) || /[{}]/.test(plain.replace(/[^{}]*\{[^{}]*\}/g, ""));
}
/** Ce qui empêche de retoucher ce SVG ici, ou rien. `body` est le fichier lu comme la page le lira. */
export function flaw(body: El): string {
  if (body.children.length !== 1 || body.children[0]!.localName.toLowerCase() !== "svg") return "Ce fichier n'est pas un SVG lisible.";
  const look = (e: El): string => {
    const tag = e.localName.toLowerCase();
    if (e.namespaceURI !== SVG || ACTIVE.includes(tag)) return "Ce SVG contient du code.";
    for (const { name, value } of Array.from(e.attributes)) {
      if (/^on/i.test(name) || (/^attributename$/i.test(name) && /^\s*(on|.*href)/i.test(value))) return "Ce SVG contient du code.";
      if (/(^|:)(href|src)$/i.test(name) && !/^\s*(#|$)/.test(value) && !(tag === "image" && INLINE.test(value.trim()))) return "Ce SVG va chercher quelque chose ailleurs.";
      if (!/^(xmlns|d$|points$)/i.test(name) && OUTSIDE.test(value)) return "Ce SVG va chercher quelque chose ailleurs.";
    }
    if (tag === "style" && looseStyle(e.textContent ?? "")) return "Ce SVG a des styles qui déborderaient sur l'écran.";
    for (const c of Array.from(e.children)) { const bad = look(c); if (bad) return bad; }
    return "";
  };
  return look(body.children[0]!);
}
/** Le même examen, dans le navigateur. Le texte est lu comme l'éditeur l'insérera, mais dans un document à part où rien ne s'exécute. */
export function inspect(text: string): string {
  const box = document.implementation.createHTMLDocument("").createElement("div");
  box.innerHTML = text;
  const bad = flaw(box as unknown as El);
  if (bad) return bad;
  // Une classe déjà prise par l'écran : le style du dessin s'y appliquerait.
  const names = [...box.querySelectorAll("style")].flatMap((s) => [...(s.textContent ?? "").matchAll(/([.#][\w-]+)\s*(?=[,{])/g)].map((m) => m[1]!));
  return names.some((n) => { try { return !!document.querySelector(n); } catch { return true; } }) ? "Ce SVG a des styles qui déborderaient sur l'écran." : "";
}

/** Les formes touchées par un réglage : celles d'un groupe, pas le groupe. */
export function leaves(e: SvgEditor, ids: readonly string[] = e.state.selection): string[] {
  const d = e.document;
  return ids.flatMap((id) => (["g", "svg", "a"].includes(d.tag_of(id)) ? leaves(e, d.element_children_of(id)) : ["defs", "style", "title", "desc", "metadata"].includes(d.tag_of(id)) ? [] : [id]));
}
/** Change une propriété de ces formes et rend le nombre de pas ajoutés à l'historique (un seul, sauf fichier très mélangé).
 *  Quand le fichier colore par classes, un simple attribut serait ignoré : on écrit alors dans le style de l'élément. */
export function apply(e: SvgEditor, name: string, value: string, ids: readonly string[] = leaves(e)): number {
  if (!ids.length) return 0;
  const d = e.document, keep = [...e.state.selection], ruled = (id: string) => d.get_attr(id, "class") !== null && d.get_style(id, name) === null;
  const classes = d.find_by_tag(d.root, "style").length > 0 && ids.some(ruled);
  const groups = new Map<string, string[]>();
  for (const id of ids) {
    const was = (d.get_attr(id, "style") ?? "").trim().replace(/;$/, ""), key = classes && d.get_style(id, name) === null ? `${was ? `${was};` : ""}${name}:${value}` : "";
    groups.set(key, [...(groups.get(key) ?? []), id]);
  }
  for (const [style, some] of groups) { e.commands.select(some); if (style) e.commands.set_property("style", style); else e.commands.set_property(name, value); }
  e.commands.select(keep);
  return groups.size;
}
/** Une couleur lue à l'écran (« rgb(1, 2, 3) ») en « #010203 ». Rien si ce n'est pas une couleur unie. */
export function toHex(c: string | null): string {
  if (/^#[0-9a-f]{6}$/i.test(c ?? "")) return c!.toLowerCase();
  const m = /^rgba?\((\d+)[, ]+(\d+)[, ]+(\d+)/.exec(c ?? "");
  return m ? `#${m.slice(1, 4).map((v) => Number(v).toString(16).padStart(2, "0")).join("")}` : "";
}
