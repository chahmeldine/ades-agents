// L'éditeur réécrit le Markdown à sa façon : il échappe les liens [[…]] et les renvois {{…}}, et jette les commentaires.
// Les liens cassaient à la première retouche, et les repères de mise à jour automatique disparaissaient.
const MARKER = /^<!-- (auto:(?:start|end)) -->[ \t]*$/gm;
const HELD = /^⟦(auto:(?:start|end))⟧[ \t]*$/gm;
const LINK = /\\?\[\\?\[((?:\\.|[^\\[\]\n])+)\\?\]\\?\]/g;
const REF = /\{\{((?:\\.|[^\\{}\n])+)\}\}/g;
const plain = (s: string) => s.replace(/\\([\\`*_[\]#|.()+\-!<>~])/g, "$1");

/** Avant l'éditeur : les repères deviennent des lignes de texte (masquées à l'écran). */
export const toEditor = (markdown: string) => markdown.replace(MARKER, "\n⟦$1⟧\n");
/** Après l'éditeur : liens, renvois et repères retrouvent leur écriture. */
export const fromEditor = (markdown: string) =>
  markdown.replace(LINK, (_, body) => `[[${plain(body)}]]`).replace(REF, (_, body) => `{{${plain(body)}}}`).replace(HELD, "<!-- $1 -->");
