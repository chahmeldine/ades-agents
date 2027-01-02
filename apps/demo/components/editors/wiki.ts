// L'éditeur réécrit le Markdown à sa façon : il échappe les liens [[…]] et les renvois {{…}}, et jette les commentaires.
// Les liens cassaient à la première retouche, et les repères de mise à jour automatique disparaissaient.
const MARKER = /^<!-- (auto:(?:start|end)) -->[ \t]*$/gm;
const HELD = /^⟦(auto:(?:start|end))⟧[ \t]*$/gm;
const LINK = /\\?\[\\?\[((?:\\.|[^\\[\]\n])+)\\?\]\\?\]/g;
const REF = /\{\{((?:\\.|[^\\{}\n])+)\}\}/g;
// Deux cases à cocher qui se suivent : pas de ligne vide entre elles.
const TASKS = /^([ \t]*[-*] \[[ x]\] .*)\n\n(?=[ \t]*[-*] \[[ x]\] )/gm;
const plain = (s: string) => s.replace(/\\([\\`*_[\]#|.()+\-!<>~])/g, "$1");

export interface Ref { from: number; to: number; space: string; path: string; fact: string }
/** Les renvois `{{fichier#valeur}}` d'un texte, avec leur place. */
export const refsIn = (text: string): Ref[] =>
  [...text.matchAll(/\{\{[ \t]*(?:([\w~-]+):)?([^{}#\n]+?)[ \t]*#[ \t]*([\w.-]+)[ \t]*\}\}/g)].map((m) => ({ from: m.index!, to: m.index! + m[0].length, space: m[1] ?? "", path: m[2]!, fact: m[3]! }));
export const refKey = (r: Pick<Ref, "space" | "path" | "fact">) => `${r.space}:${r.path}#${r.fact}`;

export interface Cited { from: number; to: number; space: string; path: string }
/** Les fichiers d'autres Spaces montrés dans un texte, `{{space:fichier}}`, avec leur place. */
export const filesIn = (text: string): Cited[] =>
  [...text.matchAll(/\{\{[ \t]*([\w~-]+):([^{}#\n]+?\.\w{1,8})[ \t]*\}\}/g)].map((m) => ({ from: m.index!, to: m.index! + m[0].length, space: m[1]!, path: m[2]!.trim() }));
/** La cible d'un lien `[[space:fichier]]`, ou rien si c'est une page. */
export const fileOf = (title: string) => { const m = /^([\w~-]+):(.+\.\w{1,8})$/.exec(title.trim()); return m ? { space: m[1]!, path: m[2]!.trim() } : null; };
/** Un paragraphe fait seulement de fichiers les montre en grand ; au milieu d'une phrase, ils restent petits. */
export const onlyFiles = (text: string) => !!text.trim() && !filesIn(text).reduceRight((s, f) => s.slice(0, f.from) + s.slice(f.to), text).trim();
export const isPicture = (path: string) => /\.(png|jpe?g|gif|webp|svg)$/i.test(path);
/** Ce qui se regarde sans quitter la page ; le reste s'ouvre dans son Space. */
export const peekOf = (path: string) => (isPicture(path) ? "image" : /\.(mp4|webm|mov|m4v)$/i.test(path) ? "video" : /\.(mp3|wav|ogg|m4a|flac|aac)$/i.test(path) ? "audio" : "");

export interface Step { name: string; path?: string; pages: { name: string; path: string }[] }
/** Le chemin d'une page : l'accueil, ses dossiers, puis elle-même. Chaque dossier donne ses pages, et la page ses voisines. */
export function trail(open: string, files: string[]): Step[] {
  if (!/\.md$/i.test(open)) return [];
  const notes = files.filter((f) => /\.md$/i.test(f) && f !== "SPACE.md").sort((a, b) => a.localeCompare(b, "fr"));
  const bare = (p: string) => p.replace(/\.md$/i, ""), up = open.split("/").slice(0, -1), home = "Accueil.md";
  const below = (dir: string) => notes.filter((n) => n.startsWith(`${dir}/`)).map((n) => ({ name: bare(n.slice(dir.length + 1)).replaceAll("/", " / "), path: n }));
  const beside = notes.filter((n) => n.split("/").slice(0, -1).join("/") === up.join("/")).map((n) => ({ name: bare(n.split("/").pop()!), path: n }));
  return [
    ...(open !== home && notes.includes(home) ? [{ name: "Accueil", path: home, pages: [] }] : []),
    ...up.map((name, i) => ({ name, pages: below(up.slice(0, i + 1).join("/")) })),
    { name: bare(open.split("/").pop()!), path: open, pages: beside },
  ];
}

/** Le chemin d'un fichier de bureau ou de code : le Space, ses dossiers, puis le fichier. Chaque étage donne ce qu'il contient. */
export function fileTrail(open: string, files: string[], space: string): Step[] {
  if (!open) return [];
  const up = open.split("/").slice(0, -1), sorted = files.filter((f) => f !== "SPACE.md" && !/(^|\/)\./.test(f)).sort((a, b) => a.localeCompare(b, "fr"));
  const inside = (dir: string) => sorted.filter((f) => !dir || f.startsWith(`${dir}/`)).map((f) => ({ name: f.slice(dir ? dir.length + 1 : 0).replaceAll("/", " / "), path: f }));
  const beside = sorted.filter((f) => f.split("/").slice(0, -1).join("/") === up.join("/")).map((f) => ({ name: f.split("/").pop()!, path: f }));
  return [{ name: space, pages: inside("") }, ...up.map((name, i) => ({ name, pages: inside(up.slice(0, i + 1).join("/")) })), { name: open.split("/").pop()!, path: open, pages: beside }];
}

/** Avant l'éditeur : les repères deviennent des lignes de texte (masquées à l'écran). */
export const toEditor = (markdown: string) => markdown.replace(MARKER, "\n⟦$1⟧\n");
/** Après l'éditeur : liens, renvois et repères retrouvent leur écriture. */
export const fromEditor = (markdown: string) =>
  markdown.replace(LINK, (_, body) => `[[${plain(body)}]]`).replace(REF, (_, body) => `{{${plain(body)}}}`).replace(HELD, "<!-- $1 -->").replace(TASKS, "$1\n");
