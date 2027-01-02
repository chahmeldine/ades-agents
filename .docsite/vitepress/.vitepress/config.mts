import { defineConfig } from 'vitepress'
import fs from 'node:fs'
import { fileURLToPath } from 'node:url'

// site.json est écrit par scripts/prepare.mjs depuis docs.config.json
const site = JSON.parse(fs.readFileSync(fileURLToPath(new URL('../site.json', import.meta.url)), 'utf8'))
const brand = site.brand
const color = (c: string) => `color-mix(in srgb, ${c} 100%, transparent)`
const vars = (c: string) =>
  `--vp-c-brand-1:${color(c)};--vp-c-brand-2:${color(c)};--vp-c-brand-3:${color(c)};--vp-c-brand-soft:color-mix(in srgb, ${c} 14%, transparent);`

const head: any[] = []
if (brand.icon) head.push(['link', { rel: 'icon', href: brand.icon }])
if (brand.fontsUrl) head.push(['link', { rel: 'stylesheet', href: brand.fontsUrl }])
if (brand.color) head.push(['style', {}, `:root{${vars(brand.colorLight || brand.color)}}.dark{${vars(brand.color)}}`])
if (brand.background) head.push(['style', {}, `.dark{--vp-c-bg:${brand.background};--vp-c-bg-alt:${brand.surface || brand.background};--vp-c-bg-elv:${brand.surface || brand.background};}`])

export default defineConfig({
  title: site.name,
  description: site.description,
  base: site.base,
  lang: site.lang,
  srcDir: 'docs',
  cleanUrls: true,
  head,
  appearance: brand.appearance === 'light' ? true : 'dark',
  markdown: {
    config(md) {
      const fence = md.renderer.rules.fence!
      md.renderer.rules.fence = (tokens, idx, options, env, self) => {
        const t = tokens[idx]
        if (t.info.trim() === 'mermaid') return `<Mermaid code="${encodeURIComponent(t.content)}" />`
        return fence(tokens, idx, options, env, self)
      }
    },
  },
  ignoreDeadLinks: true, // l'API est une page statique servie hors du routeur
  themeConfig: {
    logo: brand.logo || brand.icon || undefined,
    nav: site.nav,
    sidebar: site.sidebar,
    search: { provider: 'local' },
    outline: { level: [2, 3] },
    brand,
  } as any,
})
