// L'accueil d'un Space : ce qu'il contient, compté depuis ses vrais fichiers. Aucun dessin ici.
import { LOCALE } from "./lang";
export interface Entry { path: string; folder?: boolean; size?: number; at: number }
/** Une sorte de contenu : son nom (un, plusieurs), son icône et ses fichiers. */
export interface Pile { id: string; one: string; many: string; icon: string; files: Entry[] }

export const ICONS = {
  image: "M4 5h16v14H4zM4 16l5-5 4 4 3-3 4 4M15.5 9.5h.01", logo: "M12 3l8 4.500v9L12 21l-8-4.500v-9zM12 8.500a3.500 3.500 0 1 0 0 7 3.500 3.500 0 0 0 0-7z", plan: "M4 4h16v16H4zM4 9h16M9 9v11",
  layers: "M12 3l9 5-9 5-9-5zM3 13l9 5 9-5", cube: "M12 3l8 4.500v9L12 21l-8-4.500v-9zM12 12l8-4.500M12 12v9M12 12L4 7.500", print: "M7 8V3h10v5M5 8h14v9h-3v4H8v-4H5zM8 14h8",
  film: "M4 5h16v14H4zM8 5v14M16 5v14M4 12h16", sound: "M4 10v4M8 7v10M12 4v16M16 8v8M20 10v4", doc: "M6 3h8l4 4v14H6zM9 12h6M9 16h6", table: "M4 5h16v14H4zM4 10h16M4 15h16M10 5v14",
  slides: "M4 4h16v11H4zM12 15v5M8 20h8", web: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18", flow: "M4 4h6v6H4zM14 14h6v6h-6zM10 7h7v7", code: "M8 7l-5 5 5 5M16 7l5 5-5 5", file: "M6 3h8l4 4v14H6zM14 3v4h4",
  app: "M4 5h16v14H4zM4 9h16M7 7h.01M10 7h.01", commit: "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM3 12h5M16 12h5", branch: "M6 4v16M6 15c8 0 11-2 11-7M17 8a2 2 0 1 0 0-4 2 2 0 0 0 0 4z", folder: "M3 6h6l2 2h10v11H3z",
};
type Rule = [id: string, one: string, many: string, icon: string, test: (path: string) => boolean];
const ends = (...x: string[]) => (p: string) => x.includes(p.slice(p.lastIndexOf(".") + 1).toLowerCase());
const called = (word: string) => (p: string) => new RegExp(`(^|[/_ .-])${word}`, "i").test(p);
const PICTURE = ends("png", "jpg", "jpeg", "webp", "gif", "svg", "heic", "tiff");
const R: Record<string, Rule> = {
  flow: ["flow", "workflow", "workflows", ICONS.flow, (p) => p.endsWith(".flow.json")],
  montage: ["montage", "montage", "montages", ICONS.film, (p) => p.endsWith(".montage.json")],
  mix: ["montage", "montage", "montages", ICONS.layers, (p) => p.endsWith(".montage.json")],
  plan: ["plan", "plan de travail", "plans de travail", ICONS.plan, (p) => p.endsWith(".acrom") || p.endsWith(".canvas.json")],
  logo: ["logo", "logo", "logos", ICONS.logo, (p) => (PICTURE(p) || ends("psd")(p)) && called("logo")(p)],
  icon: ["icone", "icône", "icônes", ICONS.layers, (p) => PICTURE(p) && /(^|\/)(icon|ic[oô]ne)s?\//i.test(p)],
  layered: ["calques", "image à calques", "images à calques", ICONS.layers, ends("psd")],
  image: ["image", "image", "images", ICONS.image, PICTURE],
  video: ["video", "vidéo", "vidéos", ICONS.film, ends("mp4", "webm", "mov", "m4v", "mkv", "avi")],
  sound: ["son", "son", "sons", ICONS.sound, ends("mp3", "wav", "ogg", "m4a", "flac", "aac")],
  script: ["modele", "modèle modifiable", "modèles modifiables", ICONS.cube, ends("sculta")],
  mesh: ["objet", "objet 3D", "objets 3D", ICONS.cube, ends("glb", "gltf", "obj", "fbx", "blend")],
  print: ["impression", "fichier à imprimer", "fichiers à imprimer", ICONS.print, ends("stl", "3mf")],
  word: ["document", "document", "documents", ICONS.doc, ends("docx", "doc", "odt", "md", "txt")],
  table: ["tableur", "tableur", "tableurs", ICONS.table, ends("xlsx", "xls", "csv", "ods")],
  pdf: ["pdf", "PDF", "PDF", ICONS.doc, ends("pdf")],
  slides: ["presentation", "présentation", "présentations", ICONS.slides, ends("pptx", "ppt")],
  page: ["page", "page web", "pages web", ICONS.web, ends("html", "htm")],
  rest: ["autre", "autre fichier", "autres fichiers", ICONS.file, () => true],
};
const ORDER: Record<string, Rule[]> = {
  Design: [R.plan!, R.logo!, R.icon!, R.image!, R.layered!], Image: [R.logo!, R.image!, R.layered!, R.video!, R.montage!], "3D": [R.script!, R.mesh!, R.print!, R.image!, R.video!],
  Movie: [R.montage!, R.video!, R.sound!, R.image!], Audio: [R.mix!, R.sound!], Office: [R.word!, R.table!, R.pdf!, R.slides!, R.image!], Custom: [R.page!, R.table!, R.word!, R.pdf!, R.image!],
};
const HIDDEN = /(^|\/)(SPACE\.md|\.[^/]+)$/;
export const visible = (list: Entry[]) => list.filter((e) => !e.folder && !HIDDEN.test(e.path));
/** Le contenu d'un Space, rangé par sorte ; une sorte vide n'apparaît pas, le plus récent d'abord. */
export function piles(type: string, entries: Entry[]): Pile[] {
  const rules = [R.flow!, ...(ORDER[type] ?? ORDER.Office!), R.rest!], out = new Map<Rule, Pile>(rules.map((r) => [r, { id: r[0], one: r[1], many: r[2], icon: r[3], files: [] }]));
  for (const e of visible(entries)) out.get(rules.find((r) => r[4](e.path))!)!.files.push(e);
  const list = [...rules.slice(1, -1), rules[0]!, rules[rules.length - 1]!].map((r) => out.get(r)!).filter((p) => p.files.length);
  for (const p of list) p.files.sort((a, b) => b.at - a.at);
  return list;
}

export interface Folder { name: string; path: string; files: number; at: number }
/** Les dossiers rangés directement dans « dir », avec le nombre de fichiers qu'ils contiennent en tout. */
export function folders(entries: Entry[], dir = ""): Folder[] {
  const out = new Map<string, Folder>(), base = dir ? `${dir}/` : "";
  for (const e of visible(entries)) {
    if (!e.path.startsWith(base)) continue;
    const rest = e.path.slice(base.length), cut = rest.indexOf("/");
    if (cut < 0) continue;
    const name = rest.slice(0, cut), f = out.get(name) ?? { name, path: base + name, files: 0, at: 0 };
    f.files++; f.at = Math.max(f.at, e.at); out.set(name, f);
  }
  return [...out.values()].sort((a, b) => a.name.localeCompare(b.name, "fr"));
}
/** Les fichiers posés directement dans « dir ». */
export const within = (entries: Entry[], dir = "") => visible(entries).filter((e) => e.path.slice(0, Math.max(0, e.path.lastIndexOf("/"))) === dir);

export interface App { name: string; dir: string; kind: string; files: number; main: string }
const MANIFEST: [string, string][] = [["nuxt.config.ts", "Nuxt"], ["nuxt.config.js", "Nuxt"], ["next.config.js", "Next.js"], ["next.config.mjs", "Next.js"], ["next.config.ts", "Next.js"], ["pubspec.yaml", "Flutter"], ["Cargo.toml", "Rust"], ["pyproject.toml", "Python"], ["requirements.txt", "Python"], ["go.mod", "Go"], ["composer.json", "PHP"], ["pom.xml", "Java"], ["package.json", "JavaScript"], ["index.html", "Site web"]];
/** Les applications d'un Space de code : chaque dossier qui porte sa propre fiche (package.json, pubspec.yaml…), ou un site posé hors d'une application. */
export function apps(entries: Entry[], space: string): App[] {
  const files = visible(entries), dirs = new Map<string, { kind: string; main: string }>();
  for (const [file, kind] of MANIFEST) for (const e of files) {
    const cut = e.path.lastIndexOf("/"), dir = e.path.slice(0, Math.max(0, cut));
    if (e.path.slice(cut + 1) !== file || dirs.has(dir)) continue;
    if (file === "index.html" && [...dirs.keys()].some((d) => !d || dir.startsWith(`${d}/`))) continue;
    dirs.set(dir, { kind, main: e.path });
  }
  const all = [...dirs.keys()], under = (dir: string, path: string) => !dir || path.startsWith(`${dir}/`);
  // Un dossier qui ne fait que réunir d'autres applications n'en est pas une.
  const real = all.filter((d) => !(dirs.get(d)!.kind === "JavaScript" && all.some((x) => x !== d && under(d, x)) && !files.some((e) => under(d, e.path) && !all.some((x) => x !== d && under(d, x) && under(x, e.path)) && /(^|\/)(src|app|pages|lib)\//.test(e.path.slice(d ? d.length + 1 : 0)))));
  return real.map((dir) => {
    const mine = files.filter((e) => under(dir, e.path) && !all.some((x) => x !== dir && under(dir, x) && under(x, e.path)));
    const page = mine.find((e) => /(^|\/)(index\.html|app\.vue|main\.dart|main\.rs|main\.py|index\.(tsx?|jsx?|vue))$/.test(e.path));
    return { name: dir ? dir.slice(dir.lastIndexOf("/") + 1) : space, dir, kind: dirs.get(dir)!.kind, files: mine.length, main: page?.path ?? dirs.get(dir)!.main };
  }).sort((a, b) => a.dir.localeCompare(b.dir));
}

const DAY = 86400000;
/** « aujourd'hui », « hier », « il y a 4 jours », puis la date. */
export function ago(at: number, now = Date.now()) {
  const start = (t: number) => new Date(t).setHours(0, 0, 0, 0), days = Math.round((start(now) - start(at)) / DAY);
  return days <= 0 ? "aujourd'hui" : days === 1 ? "hier" : days < 7 ? `il y a ${days} jours` : new Date(at).toLocaleDateString(LOCALE, { day: "numeric", month: "short", ...(new Date(at).getFullYear() === new Date(now).getFullYear() ? {} : { year: "numeric" }) });
}
/** Le nom d'un fichier sans ce qui ne parle qu'à la machine. */
export const label = (path: string) => path.slice(path.lastIndexOf("/") + 1).replace(/\.(montage|flow|canvas)\.json$|\.[^.]+$/i, "");
