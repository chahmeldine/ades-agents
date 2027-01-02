// Ce qui s'ouvre en tapant dans une note : « / » propose les blocs (Notion), « [[ » propose les pages (Obsidian), « {{ » les fichiers des autres Spaces.
export interface Asked { kind: "bloc" | "page" | "fichier"; query: string; length: number }
export interface Page { path: string; title: string }
const fold = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().trim();

/** Ce que demande le texte situé juste avant le curseur ; `length` : ce qui sera remplacé. */
export function asked(before: string): Asked | null {
  const page = /\[\[([^[\]|\n]{0,80})$/.exec(before);
  if (page) return { kind: "page", query: page[1]!, length: page[0].length };
  const file = /\{\{([^{}#|\n]{0,80})$/.exec(before);
  if (file) return { kind: "fichier", query: file[1]!, length: file[0].length };
  const bloc = /(?:^|\s)\/([\p{L}\p{M}\d]{0,20})$/u.exec(before);
  return bloc ? { kind: "bloc", query: bloc[1]!, length: bloc[1]!.length + 1 } : null;
}

/** Les entrées qui correspondent, celles qui commencent par la recherche d'abord. */
export function matching<T>(list: readonly T[], query: string, words: (t: T) => string[]): T[] {
  const q = fold(query);
  const rank = (t: T) => { const w = words(t).map(fold); return w.some((x) => x.startsWith(q)) ? 0 : w.some((x) => x.includes(q)) ? 1 : 2; };
  return list.map((t) => [rank(t), t] as const).filter(([r]) => r < 2).sort((a, b) => a[0] - b[0]).map(([, t]) => t);
}

/** L'écriture d'un lien vers une page ; le titre n'est répété que s'il diffère du nom du fichier. */
export function linkTo(page: Page): string {
  const name = page.path.replace(/\.md$/i, ""), title = page.title.replace(/[[\]|\n]/g, " ").trim();
  return !title || title === name ? `[[${name}]]` : `[[${name}|${title}]]`;
}

export const BLOCKS: readonly { name: string; words: string[]; run: (c: any) => any }[] = [
  { name: "Texte", words: ["paragraphe"], run: (c) => c.setParagraph() },
  { name: "Titre", words: ["titre 1", "h1"], run: (c) => c.setHeading({ level: 1 }) },
  { name: "Sous-titre", words: ["titre 2", "h2"], run: (c) => c.setHeading({ level: 2 }) },
  { name: "Petit titre", words: ["titre 3", "h3"], run: (c) => c.setHeading({ level: 3 }) },
  { name: "Liste", words: ["puces"], run: (c) => c.toggleBulletList() },
  { name: "Liste numérotée", words: ["numeros"], run: (c) => c.toggleOrderedList() },
  { name: "Cases à cocher", words: ["taches", "todo"], run: (c) => c.toggleTaskList() },
  { name: "Tableau", words: ["table"], run: (c) => c.insertTable({ rows: 3, cols: 3, withHeaderRow: true }) },
  { name: "Citation", words: [], run: (c) => c.toggleBlockquote() },
  { name: "Code", words: [], run: (c) => c.toggleCodeBlock() },
  { name: "Séparateur", words: ["ligne", "trait"], run: (c) => c.setHorizontalRule() },
  { name: "Lien vers une page", words: ["page"], run: (c) => c.insertContent("[[") },
  { name: "Image ou fichier d'un Space", words: ["image", "svg", "logo", "photo", "fichier"], run: (c) => c.insertContent("{{") },
];
