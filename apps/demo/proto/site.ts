// Le clavier d'un vrai navigateur, vu par le protocole DevTools.
import { KEYS } from "./pilot";

const CODES: Record<string, number> = { Enter: 13, Escape: 27, Tab: 9, Delete: 46, Backspace: 8, " ": 32, ArrowUp: 38, ArrowDown: 40, ArrowLeft: 37, ArrowRight: 39, Home: 36, End: 35, PageUp: 33, PageDown: 34 };
export type Stroke = { op: "key"; key: string; code: string; vk: number; text: string; mods: number };
const typed = (key: string, mods: number) => (mods & 7 ? "" : key === "Enter" ? "\r" : key.length === 1 ? key : "");
export const mods = (e: { altKey: boolean; ctrlKey: boolean; metaKey: boolean; shiftKey: boolean }) => (e.altKey ? 1 : 0) | (e.ctrlKey ? 2 : 0) | (e.metaKey ? 4 : 0) | (e.shiftKey ? 8 : 0);

/** Une touche de la personne. Alt Gr écrit un signe (@, #, €) : ce n'est pas un raccourci. */
export function stroke(e: KeyboardEvent): Stroke {
  const m = e.getModifierState("AltGraph") ? 0 : mods(e);
  return { op: "key", key: e.key, code: e.code, vk: e.keyCode || CODES[e.key] || 0, text: typed(e.key, m), mods: m };
}
/** Une touche de l'agent, écrite « ctrl+a » ou « enter ». */
export function combo(text: string): Stroke {
  const parts = text.toLowerCase().split("+").map((p) => p.trim()), last = parts.pop() || "+", key = KEYS[last] ?? ({ pageup: "PageUp", pagedown: "PageDown" } as Record<string, string>)[last] ?? last;
  const m = mods({ altKey: parts.includes("alt"), ctrlKey: parts.includes("ctrl"), metaKey: parts.includes("cmd"), shiftKey: parts.includes("shift") || parts.includes("maj") });
  return { op: "key", key, code: /^[a-z]$/.test(key) ? `Key${key.toUpperCase()}` : key === " " ? "Space" : key, vk: CODES[key] ?? key.toUpperCase().charCodeAt(0), text: typed(key, m), mods: m };
}
/** Ce que la personne a tapé dans la barre : une adresse, un fichier du Space, ou une recherche. */
export function target(typed: string, files: string[]): string {
  const a = typed.trim();
  if (!a || files.includes(a) || /^https?:\/\//i.test(a)) return a;
  if (/^(localhost|127\.0\.0\.1)(:|\/|$)/.test(a)) return `http://${a}`;
  if (/^[\w-]+(\.[\w-]+)+(:\d+)?([/?#]|$)/.test(a) && !/\.(html?|svg|css|js|json|md)$/i.test(a)) return `https://${a}`;
  return a;
}
