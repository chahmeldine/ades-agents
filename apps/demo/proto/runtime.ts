// Affiche design/Acrom.dc.html tel quel : même balisage, mêmes styles, même logique de maquette.
// Seules constructions de la maquette : <sc-for>, <sc-if> et {{ chemin }}.
import { LOCALE } from "./lang";
import { parseDocument } from "htmlparser2";
import { h, reactive } from "vue";
import source from "../../../design/Acrom.dc.html?raw";

const doc: any = parseDocument(source, { lowerCaseTags: true, lowerCaseAttributeNames: false, recognizeSelfClosing: true });
const find = (n: any, test: (n: any) => boolean): any => (test(n) ? n : (n.children ?? []).reduce((f: any, c: any) => f ?? find(c, test), null));
const xdc = find(doc, (n) => n.name === "x-dc");
const helmet = find(xdc, (n) => n.name === "helmet");
const textOf = (n: any): string => n.data ?? (n.children ?? []).map(textOf).join("");
export const css = textOf(find(helmet, (n) => n.name === "style"));
const logic = textOf(find(doc, (n) => n.attribs && "data-dc-script" in n.attribs));

const get = (scope: any, path: string) => path.trim().split(".").reduce((v, k) => v?.[k], scope);
const HOLE = /\{\{([^}]*)\}\}/g;
const value = (raw: string, scope: any) => {
  const whole = /^\{\{([^}]*)\}\}$/.exec(raw);
  return whole ? get(scope, whole[1]!) : raw.replace(HOLE, (_, p) => String(get(scope, p) ?? ""));
};
// React nomme onChange ce que le DOM appelle input.
const EVENTS: Record<string, string> = { onChange: "onInput", onKeyDown: "onKeydown", onMouseDown: "onMousedown", onMouseMove: "onMousemove", onMouseUp: "onMouseup" };

// <acrom-…> : emplacement d'un vrai outil à l'intérieur d'un widget de la maquette.
export const slots: Record<string, () => any> = {};
function node(n: any, scope: any): any {
  if (n.type === "text") return n.data.trim() || /^ +$/.test(n.data) ? value(n.data.replace(/\\'/g, "'"), scope) : null;
  if (n.type !== "tag" || n === helmet) return null;
  const a = n.attribs;
  if (n.name === "sc-if") return get(scope, a.value.slice(2, -2)) ? children(n, scope) : null;
  if (n.name === "sc-for") return (get(scope, a.list.slice(2, -2)) ?? []).map((item: any) => children(n, { ...scope, [a.as]: item }));
  if (n.name.startsWith("acrom-")) return slots[n.name]?.() ?? null;
  const props: Record<string, any> = {};
  for (const [k, raw] of Object.entries(a as Record<string, string>)) {
    if (k.startsWith("hint-")) continue;
    props[EVENTS[k] ?? k] = value(raw, scope);
  }
  return h(n.name, props, children(n, scope));
}
const children = (n: any, scope: any): any[] => n.children.map((c: any) => node(c, scope));
export const render = (vals: Record<string, any>) => children(xdc, vals);

class DCLogic {
  props: Record<string, unknown> = {};
  state: any = {};
  setState(patch: any) { Object.assign(this.state, typeof patch === "function" ? patch(this.state) : patch); }
}
export function createLogic() {
  const Component = new Function("DCLogic", `${logic.replaceAll("'fr-FR'", `'${LOCALE}'`)}\nreturn Component;`)(DCLogic);
  const c = new Component();
  c.state = reactive(c.state);
  return c as DCLogic & { renderVals(): Record<string, any>; componentDidMount?(): void };
}
