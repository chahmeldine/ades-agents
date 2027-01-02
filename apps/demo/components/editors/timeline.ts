// Ce que partagent le montage vidéo et le montage son : des opérations pures sur les morceaux d'une piste,
// et la lecture du fichier « nom.montage.json », le même pour la personne, les agents et le rendu.
export type Sound = { id?: number; file: string; at: number; from: number; to: number; volume?: number; fadeIn?: number; fadeOut?: number; reverse?: boolean };
export type SoundTrack = { id?: number; name: string; volume?: number; pan?: number; mute?: boolean; solo?: boolean; clips: Sound[] };
export type Look = { brightness?: number; contrast?: number; saturation?: number; warmth?: number; blur?: number };
export type Shot = Look & {
  id?: number; file: string; from?: number; to?: number; seconds?: number; speed?: number; volume?: number; mute?: boolean; fade?: number; fadeIn?: number; fadeOut?: number; text?: string;
  zoom?: number; x?: number; y?: number; rotate?: number; flip?: boolean; gap?: number; transition?: { type: string; seconds: number };
};
export type Layer = { id?: number; text?: string; file?: string; at: number; seconds: number; x: number; y: number; size: number; color?: string; box?: boolean; font?: string; fade?: number };
export type Label = { id?: number; at: number; text: string };
export type Spec = { size?: string; clips: Shot[]; tracks: SoundTrack[]; layers: Layer[]; labels?: Label[]; out?: string };

export const PICTURE = /\.(png|jpe?g|webp|gif)$/i, VIDEO = /\.(mp4|webm|mov|m4v)$/i, SOUND = /\.(mp3|wav|ogg|m4a|flac|aac)$/i;
const EPS = 0.0005;
let serial = 0;
export const uid = () => ++serial;
export const clamp = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v));
const round = (v: number) => Math.round(v * 1000) / 1000;

// ——— Pistes de son : chaque morceau a sa place (at) et montre [from, to] de son fichier.
export const span = (c: Sound) => c.to - c.from;
export const end = (c: Sound) => c.at + span(c);
export const lasting = (tracks: SoundTrack[]) => Math.max(0, ...tracks.flatMap((t) => t.clips.map(end)));

/** Coupe en deux le morceau qui passe par t. Un morceau à l'envers se lit depuis la fin. */
export function split(list: Sound[], t: number): Sound[] {
  return list.flatMap((c) => {
    const x = t - c.at, n = span(c);
    if (x <= EPS || x >= n - EPS) return [c];
    const left = c.reverse ? { ...c, from: c.to - x } : { ...c, to: c.from + x };
    const right = c.reverse ? { ...c, to: c.to - x } : { ...c, from: c.from + x };
    return [{ ...left, fadeIn: Math.min(c.fadeIn ?? 0, x), fadeOut: 0 }, { ...right, id: uid(), at: t, fadeIn: 0, fadeOut: Math.min(c.fadeOut ?? 0, n - x) }];
  });
}
const within = (c: Sound, a: number, b: number) => c.at >= a - EPS && end(c) <= b + EPS;
const both = (list: Sound[], a: number, b: number) => split(split(list, a), b);
/** Enlève [a, b] ; « close » rapproche la suite, sinon un silence reste. */
export const removeRange = (list: Sound[], a: number, b: number, close: boolean) => both(list, a, b).filter((c) => !within(c, a, b)).map((c) => (close && c.at >= b - EPS ? { ...c, at: c.at - (b - a) } : c));
export const keepRange = (list: Sound[], a: number, b: number) => both(list, a, b).filter((c) => within(c, a, b));
export const copyRange = (list: Sound[], a: number, b: number) => keepRange(list, a, b).map((c) => ({ ...c, id: uid(), at: c.at - a }));
export const changeRange = (list: Sound[], a: number, b: number, f: (c: Sound) => Sound) => both(list, a, b).map((c) => (within(c, a, b) ? f(c) : c));
/** Ouvre un blanc de « length » à t, et y pose les morceaux copiés. */
export const insert = (list: Sound[], t: number, pieces: Sound[], length: number) => [...split(list, t).map((c) => (c.at >= t - EPS ? { ...c, at: c.at + length } : c)), ...pieces.map((c) => ({ ...c, id: uid(), at: c.at + t }))].sort((x, y) => x.at - y.at);
/** À l'envers : l'ordre des morceaux aussi se retourne. */
export const reverseRange = (list: Sound[], a: number, b: number) => changeRange(list, a, b, (c) => ({ ...c, at: a + b - end(c), reverse: !c.reverse, fadeIn: c.fadeOut, fadeOut: c.fadeIn }));
export const audible = (tracks: SoundTrack[]) => { const solo = tracks.some((t) => t.solo); return tracks.filter((t) => !t.mute && (!solo || t.solo)); };

// ——— Piste principale d'une vidéo : les plans se suivent ; « gap » est le vide (noir) laissé avant un plan.
export const length = (c: Shot) => (PICTURE.test(c.file) ? c.seconds ?? 3 : Math.max(0, (c.to ?? 0) - (c.from ?? 0)) / (c.speed || 1));
/** Durée réelle de la transition vers le plan i : jamais plus de la moitié d'un des deux plans. */
export const overlap = (clips: Shot[], i: number) => (i > 0 && clips[i]?.transition && !clips[i]!.gap ? Math.min(clips[i]!.transition!.seconds, length(clips[i]!) / 2, length(clips[i - 1]!) / 2) : 0);
export function starts(clips: Shot[]): number[] {
  const out: number[] = [];
  clips.forEach((_, i) => out.push((clips[i]!.gap ?? 0) + (i ? out[i - 1]! + length(clips[i - 1]!) - overlap(clips, i) : 0)));
  return out;
}
export const film = (clips: Shot[]) => (clips.length ? starts(clips).at(-1)! + length(clips.at(-1)!) : 0);
export function splitShot(clips: Shot[], i: number, t: number): Shot[] {
  const c = clips[i], x = t - (starts(clips)[i] ?? 0);
  if (!c || x < 0.05 || x > length(c) - 0.05) return clips;
  const [a, b] = PICTURE.test(c.file) ? [{ seconds: x }, { seconds: length(c) - x }] : [{ to: (c.from ?? 0) + x * (c.speed || 1) }, { from: (c.from ?? 0) + x * (c.speed || 1) }];
  return [...clips.slice(0, i), { ...c, ...a, fadeOut: 0 }, { ...c, ...b, id: uid(), fadeIn: 0, gap: undefined, transition: undefined }, ...clips.slice(i + 1)];
}
/**
 * Pose le plan i à « at ». Dans un vide, il reste où on le lâche ; il pousse les suivants s'il le faut.
 * Il passe devant ou derrière un voisin quand le pointeur y entre de « edge » (ou de sa moitié).
 */
export function place(clips: Shot[], i: number, at: number, pointer = at, edge = Infinity, snap = 0, marks: number[] = []): Shot[] {
  const a = starts(clips), c = clips[i]!, n = length(c);
  const others = clips.map((x, k) => ({ x, k, at: a[k]!, n: length(x) })).filter((o) => o.k !== i);
  const before = others.filter((o) => { const near = Math.min(o.n / 2, edge); return o.k < i ? pointer >= o.at + o.n - near && at >= o.at + o.n / 2 : pointer > o.at + near; }).length;
  // En avançant, le plan referme la place qu'il quitte ; ce qui est au-delà de sa nouvelle place ne bouge pas.
  for (const o of others.slice(i, before)) o.at -= n;
  const out: Shot[] = [];
  let stop = 0;
  [...others.slice(0, before), { x: c, k: i, at, n }, ...others.slice(before)].forEach((o, k, all) => {
    let want = o.at;
    if (o.k === i) {
      const next = all[k + 1]?.at, spots = [stop, ...(next === undefined ? [] : [next - n]), ...marks.flatMap((m) => [m, m - n])];
      if (before < i && next !== undefined) want = Math.min(want, next);
      want = spots.find((s) => Math.abs(s - want) < snap) ?? want;
    }
    const gap = want - stop;
    out.push({ ...o.x, gap: gap > 0.02 ? round(gap) : undefined });
    stop += (out[k]!.gap ?? 0) - overlap(out, k) + o.n;
  });
  return out;
}
/** Un titre posé sur un plan le suit quand les plans bougent, raccourcit avec ce qu'il couvre et part avec lui. */
export function follow(layers: Layer[], before: Shot[], after: Shot[]): Layer[] {
  const a = starts(before), b = starts(after);
  return layers.flatMap((l) => {
    const i = before.findLastIndex((_, k) => l.at >= a[k]! - EPS);
    if (i < 0 || l.at >= a[i]! + length(before[i]!) - EPS) return [l];
    const j = after.findIndex((c) => c.id === before[i]!.id);
    if (j < 0) return [];
    const at = b[j]! + Math.min(l.at - a[i]!, Math.max(0, length(after[j]!) - 0.1)), stop = l.at + l.seconds;
    // Le plan où le titre finissait, ou à défaut le dernier plan gardé avant lui, donne sa nouvelle fin.
    let m = before.findLastIndex((_, k) => stop > a[k]! + EPS), kept = true, seconds = l.seconds;
    if (stop <= a[m]! + length(before[m]!) + EPS) {
      const spot = () => after.findIndex((c) => c.id === before[m]!.id);
      while (m > i && spot() < 0) { m--; kept = false; }
      const k = spot(), tail = length(after[k]!);
      if (k >= j) seconds = Math.max(0.2, Math.min(seconds, b[k]! + (kept ? Math.min(stop - a[m]!, tail) : tail) - at));
    }
    return [{ ...l, at, seconds }];
  });
}

// ——— Couleurs : une seule matrice, la même à l'écran (feColorMatrix) et au rendu (studio.rs).
export function colours(l: Look) {
  const s = l.saturation ?? 1, w = (l.warmth ?? 0) * 0.2, c = l.contrast ?? 1, k = (l.brightness ?? 1) * c, o = 0.5 - 0.5 * c;
  const row = (i: number, tint: number) => [0.213, 0.715, 0.072].map((g, j) => (g * (1 - s) + (i === j ? s : 0)) * tint * k);
  return [[...row(0, 1 + w), 0, o], [...row(1, 1), 0, o], [...row(2, 1 - w), 0, o], [0, 0, 0, 1, 0]].flat().map(round).join(" ");
}
export const LOOKS: [string, Look][] = [
  ["Original", {}], ["Éclatant", { saturation: 1.45, contrast: 1.1 }], ["Doux", { saturation: 0.85, contrast: 0.88, brightness: 1.08 }], ["Chaud", { warmth: 0.8, saturation: 1.1 }],
  ["Froid", { warmth: -0.8 }], ["Cinéma", { contrast: 1.25, saturation: 0.8, warmth: 0.3, brightness: 0.95 }], ["Rétro", { saturation: 0.6, warmth: 0.9, contrast: 0.9 }], ["Noir et blanc", { saturation: 0, contrast: 1.1 }],
];
export const MOVES: [string, string][] = [["", "Aucune"], ["fade", "Fondu"], ["wipeleft", "Balayage"], ["slideleft", "Glissement"], ["circleopen", "Cercle"]];

// ——— Le fichier.
/** Un montage de sons, ou une vidéo ? Un montage vide suit le type du Space. */
export const isSound = (spec: any, type: string) => { const c = spec?.clips ?? []; return c.length ? c.every((x: any) => SOUND.test(x.file)) : spec?.tracks?.length ? !spec.size && !spec.layers?.length : type === "Audio"; };
/** Le fichier tel qu'il est écrit devient l'état de l'écran. « seconds » donne la durée de chaque média. */
export function open(raw: any, seconds: (file: string) => number, sound: boolean): Spec {
  const tracks: SoundTrack[] = (raw.tracks ?? []).map((t: any, i: number) => ({ ...t, id: uid(), name: t.name || `Piste ${i + 1}`, clips: (t.clips ?? []).map((c: any) => ({ ...c, id: uid(), at: c.at ?? 0, from: c.from ?? 0, to: c.to || seconds(c.file) })) }));
  const layers: Layer[] = (raw.layers ?? []).map((l: any) => ({ x: 0.5, y: 0.85, size: l.file ? 0.3 : 0.07, at: 0, seconds: 3, ...l, id: uid() }));
  let clips: Shot[] = (raw.clips ?? []).map((c: any) => ({ ...c, id: uid(), ...(PICTURE.test(c.file) ? { seconds: c.seconds ?? 3 } : { from: c.from ?? 0, to: c.to || seconds(c.file) }) }));
  let total = film(clips);
  if (sound && clips.length) {
    const at = starts(clips);
    tracks.unshift({ id: uid(), name: "Piste 1", clips: clips.map((c, i) => ({ id: uid(), file: c.file, at: at[i]!, from: c.from!, to: c.to!, volume: c.volume, fadeIn: c.fadeIn ?? c.fade, fadeOut: c.fadeOut ?? c.fade })) });
    total = lasting(tracks);
    clips = [];
  }
  // Les titres écrits sur un plan deviennent des titres de la timeline.
  clips = clips.map((c, i) => { const { text, ...rest } = c; if (text) layers.push({ id: uid(), text, at: starts(clips)[i]!, seconds: length(c), x: 0.5, y: 0.87, size: 0.056, color: "#ffffff", box: true }); return rest; });
  const music = raw.music?.file, whole = music ? seconds(music) : 0;
  if (music && whole > 0 && total > 0) {
    const loop: Sound[] = [];
    for (let at = 0; at < total - EPS && loop.length < 200; at += whole) loop.push({ id: uid(), file: music, at, from: 0, to: Math.min(whole, total - at), volume: raw.music.volume ?? 0.35 });
    tracks.push({ id: uid(), name: "Musique", clips: loop });
  }
  const { music: _, ...rest } = raw;
  return { ...rest, ...(sound ? {} : { size: raw.size ?? "1280x720" }), clips, tracks, layers, labels: (raw.labels ?? []).map((l: any) => ({ ...l, id: uid() })) };
}
/** L'état de l'écran redevient un fichier court : ni numéros internes, ni réglages laissés par défaut. */
export function close(spec: Spec): string {
  const rest: Record<string, any> = { volume: 1, speed: 1, zoom: 1, brightness: 1, contrast: 1, saturation: 1 };
  return JSON.stringify(spec, function (key, v) {
    if (key === "id" || v === null || v === "" || v === false) return undefined;
    if (typeof v === "number") return (v === 0 && !["at", "from", "x", "y", "saturation", "volume", "brightness", "contrast"].includes(key)) || rest[key] === v ? undefined : round(v);
    if (Array.isArray(v) && !v.length && ["layers", "labels", "tracks"].includes(key)) return undefined;
    return v;
  }, 2);
}
export const clock = (s: number, digits = 2) => { const t = Math.max(0, s), h = Math.floor(t / 3600), m = Math.floor(t / 60) % 60, p = (n: number) => String(n).padStart(2, "0"); return `${h ? `${p(h)}:` : ""}${p(m)}:${(t % 60).toFixed(digits).padStart(digits ? 3 + digits : 2, "0")}`; };
/** L'écart entre deux repères de la règle, pour qu'ils restent lisibles à ce zoom. */
export const step = (px: number) => [0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1, 2, 5, 10, 15, 30, 60, 120, 300, 600].find((s) => s * px >= 70) ?? 1200;
