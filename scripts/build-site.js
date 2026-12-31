// Convertit les pages de la maquette (.dc.html) en site statique rendu par Vue.
// Usage : node scripts/build-site.js <dossier des .dc.html> site   (interface.png et vue.js sont déjà dans site/)
const fs = require('fs'), path = require('path')
const [src, out] = process.argv.slice(2)
const names = { 'Main.dc.html': 'index.html', 'EnginOps.dc.html': 'enginops.html', 'Glossaire.dc.html': 'glossaire.html' }
const inner = s => s.replace(/^\{\{\s*|\s*\}\}$/g, '')
for (const [from, to] of Object.entries(names)) {
  const page = fs.readFileSync(path.join(src, from), 'utf8')
  let tpl = page.slice(page.indexOf('<x-dc>') + 6, page.lastIndexOf('</x-dc>'))
  let head = ''
  tpl = tpl.replace(/<helmet>([\s\S]*?)<\/helmet>/, (_, h) => { head = h; return '' })
  tpl = tpl.replace(/<sc-for list="(\{\{[^}]*\}\})" as="(\w+)"[^>]*>/g, (_, l, a) => `<template v-for="${a} in ${inner(l)}">`)
    .replace(/<sc-if value="(\{\{[^}]*\}\})"[^>]*>/g, (_, v) => `<template v-if="${inner(v)}">`)
    .replace(/<\/sc-(for|if)>/g, '</template>')
  // Attributs : {{ x }} seul devient une liaison ; mêlé à du texte, un gabarit.
  tpl = tpl.replace(/<[a-zA-Z][^<>]*>/g, tag => tag.replace(/\s([\w:-]+)="([^"]*\{\{[^"]*)"/g, (all, name, value) => {
    if (name.startsWith('v-')) return all
    const only = value.match(/^\{\{\s*([^}]*?)\s*\}\}$/)
    if (/^on[A-Z]/.test(name)) return ` @${name.slice(2).toLowerCase()}="${only[1]}($event)"`
    if (only) return ` :${name}="${only[1]}"`
    return ` :${name}="\`${value.replace(/`/g, "'").replace(/\{\{\s*([^}]*?)\s*\}\}/g, '${$1}')}\`"`
  }))
  for (const [a, b] of Object.entries(names)) tpl = tpl.split(`href="${a}"`).join(`href="${b}"`)
  tpl = tpl.replace(/\/_blob\/9199107bbd93d2e05d410bb436cfb01a/g, 'interface.png')
  const logic = page.match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1]
  const title = page.match(/<title>(.*?)<\/title>/)[1]
  if (/<\/script/i.test(tpl)) throw new Error('script dans le gabarit')
  fs.writeFileSync(path.join(out, to), `<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="description" content="ADÈS, l'environnement agentique open source : un environnement d'agents, sur votre machine, sous vos ordres.">
<title>${title.replace("page d'accueil", 'environnement agentique open source')}</title>
<link rel="icon" href="data:,">
${head.trim()}
</head>
<body>
<div id="app"></div>
<script type="text/x-template" id="page">${tpl.trim()}</script>
<script src="vue.js"></script>
<script>
class DCLogic { constructor() { this.props = {} } setState(u) { Object.assign(this.state, typeof u === 'function' ? u(this.state) : u) } }
${logic.trim()}
const logic = new Component()
logic.state = Vue.reactive(logic.state || {})
Vue.createApp({
  template: document.getElementById('page').textContent,
  setup() {
    const vals = Vue.computed(() => logic.renderVals())
    Vue.onMounted(() => Vue.nextTick(() => logic.componentDidMount && logic.componentDidMount()))
    Vue.watchEffect(() => { document.documentElement.lang = logic.state.lang || 'fr' })
    return new Proxy({}, {
      get: (_, k) => vals.value[k], has: (_, k) => k in vals.value,
      ownKeys: () => Reflect.ownKeys(vals.value), getOwnPropertyDescriptor: (_, k) => k in vals.value ? { enumerable: true, configurable: true, get: () => vals.value[k] } : undefined,
    })
  },
}).mount('#app')
</script>
</body>
</html>
`)
}
