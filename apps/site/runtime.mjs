// Exécute une page Claude Design (.dc.html) avec Vue : <sc-for>, <sc-if>, {{ chemin }} et la classe Component.
import { createSSRApp, h, reactive } from "vue";

export class DCLogic {
  constructor() { this.state = {}; }
  setState(patch) { Object.assign(this.state, typeof patch === "function" ? patch(this.state) : patch); }
}
const get = (scope, path) => path.trim().split(".").reduce((v, k) => v?.[k], scope);
const value = (raw, scope) => {
  const whole = /^\{\{([^}]*)\}\}$/.exec(raw);
  return whole ? get(scope, whole[1]) : raw.replace(/\{\{([^}]*)\}\}/g, (_, p) => String(get(scope, p) ?? ""));
};
// React nomme onChange ce que le DOM appelle input, et n'a pas la même casse pour les autres.
const EVENTS = { onChange: "onInput", onKeyDown: "onKeydown", onMouseMove: "onMousemove", onMouseLeave: "onMouseleave", onMouseEnter: "onMouseenter" };
const many = (list, scope) => list.flatMap((n) => one(n, scope));
// Un nœud : du texte, ou [balise, attributs, enfants].
function one(n, scope) {
  if (typeof n === "string") return [value(n, scope)];
  const [tag, attrs, kids] = n;
  if (tag === "sc-if") return get(scope, attrs.value.slice(2, -2)) ? many(kids, scope) : [];
  if (tag === "sc-for") return (get(scope, attrs.list.slice(2, -2)) ?? []).flatMap((item) => many(kids, { ...scope, [attrs.as]: item }));
  const props = {};
  for (const [k, raw] of Object.entries(attrs)) props[EVENTS[k] ?? k] = value(raw, scope);
  return [h(tag, props, many(kids, scope))];
}
export function createPage(tree, Component) {
  const c = new Component();
  c.state = reactive(c.state);
  return createSSRApp({
    render: () => many(tree, c.renderVals()),
    watch: { lang: (l) => { document.documentElement.lang = l; } },
    computed: { lang: () => c.state.lang },
    mounted() { c.componentDidMount?.(); },
    unmounted() { c.componentWillUnmount?.(); },
  });
}
