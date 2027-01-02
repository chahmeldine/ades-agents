// Les yeux et la main du mode pilote : ce qui est affiché, en mots, et les gestes de l'agent sur la page.
// Aucun mot de passe ne sort d'ici : un champ secret n'est pas décrit, donc pas visable.
export type Item = { n: number; kind: string; label: string; value: string };
export type Act = { do: "click" | "double" | "type" | "key" | "drag" | "scroll"; n?: number; text?: string; key?: string; dx?: number; dy?: number };

const TARGETS = "button, a[href], input, textarea, select, summary, .bit, [role=button], [role=menuitem], [role=option], [role=tab], [role=treeitem], [contenteditable=true]";
const KINDS: Record<string, string> = { A: "lien", TEXTAREA: "champ", SELECT: "liste", SUMMARY: "bouton" };
/** Ce qui ressemble à une clé ou à un jeton d'accès, où qu'il soit affiché. */
export const masked = (t: string) => t.replace(/\b(?:sk|pk|rk|ghp|gho|ghs|github_pat|glpat|xox[abp]|AKIA|AIza|eyJ|hf|vcp)[-_A-Za-z0-9.]{12,}/g, "•••").replace(/((?:mot de passe|password|passwd|secret|token|api[_ ]?key)\s*[:=]\s*)\S+/gi, "$1•••");
const clean = (t: string, n: number) => masked(t).replace(/\s+/g, " ").trim().slice(0, n);

/** Un texte long garde ses lignes : l'agent doit pouvoir le reprendre sans l'abîmer. */
const lines = (t: string, n: number) => masked(t).replace(/[ \t]+/g, " ").trim().slice(0, n);

const kindOf = (e: HTMLElement) => e instanceof HTMLInputElement ? (e.type === "checkbox" || e.type === "radio" ? "case" : e.type === "range" ? "curseur" : "champ") : e.isContentEditable ? "document" : KINDS[e.tagName] ?? (e.classList.contains("bit") ? "élément" : "bouton");
const nameOf = (e: HTMLElement) => e.getAttribute("aria-label") || (e as HTMLInputElement).labels?.[0]?.innerText || e.title || (e as HTMLInputElement).placeholder || e.innerText || "";
function valueOf(e: HTMLElement) {
  if (e instanceof HTMLInputElement && (e.type === "checkbox" || e.type === "radio")) return e.checked ? "cochée" : "décochée";
  if (e instanceof HTMLSelectElement) return `${e.selectedOptions[0]?.text ?? ""} (choix : ${[...e.options].map((o) => o.text).join(", ").slice(0, 500)})`;
  if (e instanceof HTMLInputElement || e instanceof HTMLTextAreaElement) return e.value;
  if (e.isContentEditable) return e.innerText;
  const on = ["aria-pressed", "aria-selected", "aria-expanded"].some((a) => e.getAttribute(a) === "true") || e.classList.contains("on");
  return on ? "actif" : "";
}
const secret = (e: Element) => e instanceof HTMLInputElement && (e.type === "password" || e.type === "file" || e.type === "hidden" || /password|one-time/.test(e.autocomplete));

/** Les éléments que l'on voit vraiment : ni hors de l'écran, ni derrière une fenêtre. */
function shown(e: HTMLElement) {
  const r = e.getBoundingClientRect(), x = r.left + r.width / 2, y = r.top + r.height / 2;
  if (r.width < 3 || r.height < 3 || x < 0 || y < 0 || x > innerWidth || y > innerHeight) return false;
  const top = document.elementFromPoint(x, y);
  return !!top && (e.contains(top) || top.contains(e) || !!top.closest(".pilote"));
}

/** `skip` : les zones que l'agent n'a pas à voir. `mute` : écran de secrets, on ne lit que les noms des boutons. */
export function look(skip: string, mute: boolean) {
  const targets = new Map<number, HTMLElement>(), screen: Item[] = [];
  for (const e of document.querySelectorAll<HTMLElement>(TARGETS)) {
    if (screen.length >= 220) break;
    if (secret(e) || e.closest(`.pilote${skip ? `, ${skip}` : ""}`) || (e as HTMLButtonElement).disabled || !shown(e)) continue;
    const n = screen.length + 1, label = clean(nameOf(e), 90);
    targets.set(n, e);
    screen.push({ n, kind: kindOf(e), label: label || "(sans nom)", value: mute ? "" : e.isContentEditable || e instanceof HTMLTextAreaElement ? lines(valueOf(e), 1800) : clean(valueOf(e), 600) });
  }
  return { targets, screen, page: mute ? "" : text(skip) };
}
/** Le texte affiché, hors boutons, champs et terminal. */
function text(skip: string) {
  const main = document.querySelector("main") ?? document.body, out: string[] = [];
  const walk = document.createTreeWalker(main, NodeFilter.SHOW_TEXT);
  let size = 0;
  while (size < 3500 && walk.nextNode()) {
    const e = walk.currentNode.parentElement!, t = walk.currentNode.nodeValue!.trim();
    if (!t || e.closest(`.pilote, .term, script, style, button, select, textarea, [contenteditable=true]${skip ? `, ${skip}` : ""}`) || !shown(e)) continue;
    out.push(t); size += t.length + 1;
  }
  return masked(out.join("\n")).slice(0, 3500);
}

// Ce qui part, s'efface ou engage la personne : jamais sans son oui.
const FINAL = /(^|[^\p{L}])(approve|refuse|reject|allow|confirm|yes|restore|replace|overwrite|erase|clear|empty|trash|deploy|install|connect|link|unlink|share|invite|revoke|turn off|disable|cancel subscription|book|reserve|register|send|submit|publish|post|delete|remove|buy|pay|checkout|order|subscribe|sign in|sign up|log in|accept|réserver|résilier|inscrire|s'inscrire|envoyer|publier|d[ée]ployer|mettre en ligne|supprimer|effacer|vider|jeter|corbeille|retirer|restaurer|écraser|remplacer|valider|accepter|refuser|autoriser|confirmer|oui|fusionner|merge|commit|push|pousser|payer|acheter|commander|abonner|installer|connecter|relier|délier|désactiver|révoquer|partager|inviter)(?!\p{L})/iu;
export const engages = (label: string) => FINAL.test(label);

/** Un élément d'un vrai site, dans le widget Navigateur ; `x` et `y` sont sa place sur ton écran. */
export type Spot = { id: number; kind: string; label: string; value: string; x: number; y: number; sends: boolean; free: boolean };
export const PAGE = -1;   // la page entière, pour la faire défiler
/** Ce que le widget Navigateur offre au pilote. */
export type Site = { box: () => HTMLElement | undefined; look: () => Promise<{ url: string; title: string; text: string; more: boolean; items: Spot[] } | null>; act: (id: number, a: Act) => Promise<string>; key: (combo: string) => Promise<string>; show: (s: Spot) => Promise<{ x: number; y: number } | null> };

/** Les éléments du site, numérotés à la suite de ceux de l'écran. */
export function withSite(screen: Item[], spots: Spot[]) {
  const sites = new Map<number, Spot>();
  for (const s of spots) { const n = screen.length + 1; sites.set(n, s); screen.push({ n, kind: `site, ${s.kind}`, label: clean(s.label, 90) || "(sans nom)", value: clean(s.value, 1200) }); }
  return sites;
}
/** Ce que l'agent lit du site, sous le texte d'ADÈS. */
export const siteText = (p: { url: string; title: string; text: string }) => masked(`\n\n--- Site ouvert dans le widget Navigateur : ${p.title} (${p.url.includes("/apercu/") ? "page du Space" : p.url.slice(0, 300)}) ---\n${p.text}`);
/** Sur un site : chercher et naviguer se font seuls ; envoyer un formulaire ou s'engager attend la personne. */
export function siteNeedsYes(a: Act, s?: Spot): string {
  if (!s) return "";
  if (a.do === "click" || a.do === "double") return s.sends || engages(s.label) ? `cliquer sur « ${clean(s.label, 60) || s.kind} »` : "";
  if (a.do === "key" && /(^|\+)(enter|entrée)$/i.test(a.key ?? "") && !s.free) return "valider ce formulaire";
  return "";
}

/** Pourquoi ce geste attend l'accord de la personne ; vide s'il peut se faire. */
export function needsYes(a: Act, e?: HTMLElement): string {
  if (a.do === "click" || a.do === "double") {
    const button = e?.closest<HTMLElement>("button, a, [role=button], [role=menuitem]") ?? e;
    const label = button ? clean(`${button.getAttribute("aria-label") ?? ""} ${button.title} ${button.innerText}`, 200) : "";
    return engages(label) || (button as HTMLButtonElement)?.type === "submit" ? `cliquer sur « ${clean(nameOf(button!), 60)} »` : "";
  }
  if (a.do === "key" && /(^|\+)(enter|entrée)$/i.test(a.key ?? "")) {
    const on = document.activeElement as HTMLElement | null;
    if (on?.closest("[data-adresse]")) return "";
    if (on?.closest(".term")) return `lancer la commande « ${clean((on as HTMLInputElement).value ?? "", 120)} »`;
    if (on && !on.isContentEditable && on.tagName !== "BODY" && (on.closest("form") || on.closest(named("aside[aria-label^='Chat']")))) return "envoyer ce qui est écrit";
  }
  if (a.do === "key" && /(^|\+)(delete|suppr|backspace)$/i.test(a.key ?? "") && !(document.activeElement as HTMLElement)?.matches("input, textarea, [contenteditable=true]")) return "supprimer ce qui est sélectionné";
  return "";
}

const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
const middle = (e: HTMLElement) => { const r = e.getBoundingClientRect(); return { clientX: r.left + r.width / 2, clientY: r.top + r.height / 2 }; };
function press(e: HTMLElement, type: string, at: { clientX: number; clientY: number }, buttons = 1) {
  const init = { bubbles: true, cancelable: true, composed: true, button: 0, buttons, ...at };
  e.dispatchEvent(new PointerEvent(`pointer${type}`, { ...init, pointerId: 1, isPrimary: true, pointerType: "mouse" }));
  e.dispatchEvent(new MouseEvent(`mouse${type}`, init));
}
export const KEYS: Record<string, string> = { enter: "Enter", entrée: "Enter", escape: "Escape", échap: "Escape", esc: "Escape", tab: "Tab", delete: "Delete", suppr: "Delete", backspace: "Backspace", space: " ", espace: " ", up: "ArrowUp", haut: "ArrowUp", down: "ArrowDown", bas: "ArrowDown", left: "ArrowLeft", gauche: "ArrowLeft", right: "ArrowRight", droite: "ArrowRight", home: "Home", end: "End" };

/** Fait le geste ; rend ce qui s'est passé, en mots. */
export async function act(a: Act, e?: HTMLElement): Promise<string> {
  const name = e ? `« ${clean(nameOf(e), 60) || kindOf(e)} »` : "";
  if (a.do === "key") return key(a.key ?? "");
  if (!e?.isConnected) return `${a.do} : l'élément n'est plus à l'écran`;
  const at = middle(e);
  if (a.do === "scroll") {
    let box: HTMLElement | null = e;
    while (box && !(box.scrollHeight > box.clientHeight + 4 && /auto|scroll/.test(getComputedStyle(box).overflowY))) box = box.parentElement;
    if (!box) return "rien à faire défiler ici";
    const from = box.scrollTop; box.scrollTop += a.dy ?? 300;
    return box.scrollTop === from ? "déjà au bout" : "défilement fait";
  }
  if (a.do === "drag") {
    const hit = (document.elementFromPoint(at.clientX, at.clientY) as HTMLElement | null) ?? e, from = e.contains(hit) ? hit : e;
    press(from, "down", at);
    for (let i = 1; i <= 8; i++) { const p = { clientX: at.clientX + ((a.dx ?? 0) * i) / 8, clientY: at.clientY + ((a.dy ?? 0) * i) / 8 }; press((document.elementFromPoint(p.clientX, p.clientY) as HTMLElement) ?? from, "move", p); await wait(25); }
    const end = { clientX: at.clientX + (a.dx ?? 0), clientY: at.clientY + (a.dy ?? 0) };
    press((document.elementFromPoint(end.clientX, end.clientY) as HTMLElement) ?? from, "up", end, 0);
    return `${name} glissé`;
  }
  if (a.do === "type") return write(e, a.text ?? "", name);
  press(e, "down", at);
  e.focus?.({ preventScroll: true });
  press(e, "up", at, 0);
  e.click();
  if (a.do === "double") { e.click(); e.dispatchEvent(new MouseEvent("dblclick", { bubbles: true, cancelable: true, ...at })); }
  return `clic sur ${name}`;
}
function write(e: HTMLElement, value: string, name: string) {
  e.focus();
  if (e instanceof HTMLSelectElement) {
    const same = (o: HTMLOptionElement) => o.text.trim().toLowerCase() === value.trim().toLowerCase() || o.value === value;
    const o = [...e.options].find(same) ?? [...e.options].find((x) => x.text.toLowerCase().includes(value.trim().toLowerCase()));
    if (!o) return `${name} : « ${value} » n'est pas dans la liste`;
    e.value = o.value;
  } else if (e instanceof HTMLInputElement || e instanceof HTMLTextAreaElement) {
    if (e instanceof HTMLInputElement && (e.type === "checkbox" || e.type === "radio")) { e.click(); return `${name} changé`; }
    Object.getOwnPropertyDescriptor(Object.getPrototypeOf(e), "value")!.set!.call(e, value);
  } else if (e.isContentEditable) {
    const range = document.createRange(); range.selectNodeContents(e); range.collapse(false);
    const s = getSelection()!; s.removeAllRanges(); s.addRange(range);
    return document.execCommand("insertText", false, value) ? `texte ajouté dans ${name}` : `${name} n'a pas pris le texte`;
  } else return `${name} ne se remplit pas`;
  e.dispatchEvent(new Event("input", { bubbles: true }));
  e.dispatchEvent(new Event("change", { bubbles: true }));
  return `${name} rempli`;
}
function key(combo: string) {
  const parts = combo.toLowerCase().split("+").map((p) => p.trim()), last = parts.pop() || "+";
  const k = KEYS[last] ?? last, e = (document.activeElement as HTMLElement | null) ?? document.body;
  const init = { key: k, code: k.length === 1 && /[a-z]/.test(k) ? `Key${k.toUpperCase()}` : k === " " ? "Space" : k, bubbles: true, cancelable: true, ctrlKey: parts.includes("ctrl") || parts.includes("cmd"), shiftKey: parts.includes("shift") || parts.includes("maj"), altKey: parts.includes("alt") };
  const free = e.dispatchEvent(new KeyboardEvent("keydown", init));
  if (free && k === "Enter" && e instanceof HTMLInputElement) e.form?.requestSubmit();
  e.dispatchEvent(new KeyboardEvent("keyup", init));
  return `touche ${combo}`;
}
