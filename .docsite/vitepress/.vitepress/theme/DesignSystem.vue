<script setup>
// Dessine le design system du projet depuis ses design tokens (format W3C DTCG). Chaque bloc ne s'affiche que si les tokens existent.
import { useData, withBase } from 'vitepress'
import tokens from './tokens.json'

const { theme, site } = useData()
const brand = theme.value.brand || {}
const name = site.value.title

const get = (path) => path.split('.').reduce((o, k) => o?.[k], tokens)
const resolve = (v, depth = 0) => {
  const m = typeof v === 'string' && v.match(/^\{(.+)\}$/)
  if (!m || depth > 10) return v
  const t = get(m[1])
  return t ? resolve(t.$value, depth + 1) : v
}
const flat = (o, prefix = '') =>
  Object.entries(o || {}).flatMap(([k, t]) => {
    if (k.startsWith('$') || !t || typeof t !== 'object') return []
    const n = prefix ? `${prefix}.${k}` : k
    return '$value' in t ? [{ name: n, value: resolve(t.$value) }] : flat(t, n)
  })
const pick = (key) => {
  const p = flat(tokens.primitive?.[key])
  return p.length ? p : flat(tokens[key])
}

const semantic = flat(tokens.semantic?.color)
const colors = semantic.length ? semantic : pick('color')
const c = Object.fromEntries(semantic.map((x) => [x.name, x.value]))
const fonts = pick('fontFamily').map((f) => ({ ...f, family: Array.isArray(f.value) ? f.value.join(', ') : String(f.value) }))
const sizes = pick('fontSize').reverse()
const radii = pick('radius')
const spaces = pick('space')
const shadows = pick('shadow')
const heading = fonts.find((f) => /head|title|display/i.test(f.name))?.family || fonts[0]?.family
const body = fonts.find((f) => /body|text|sans/i.test(f.name))?.family || heading
</script>

<template>
  <div class="ds">
    <template v-if="brand.logo || brand.icon">
      <h2 id="logo">Logo</h2>
      <div class="logos">
        <figure v-if="brand.logo" class="on-dark"><img :src="withBase(brand.logo)" :alt="'Logo ' + name" /><figcaption>Logo, sur fond sombre</figcaption></figure>
        <figure v-if="brand.logo" class="on-light"><img :src="withBase(brand.logo)" :alt="'Logo ' + name" /><figcaption>Logo, sur fond clair</figcaption></figure>
        <figure v-if="brand.icon" class="on-dark"><img :src="withBase(brand.icon)" :alt="'Icône ' + name" class="mark" /><figcaption>Icône</figcaption></figure>
      </div>
    </template>

    <template v-if="colors.length">
      <h2 id="couleurs">Couleurs</h2>
      <div class="swatches">
        <div v-for="x in colors" :key="x.name" class="swatch">
          <div class="chip" :style="{ background: x.value }"></div>
          <strong>{{ x.name }}</strong><code>{{ x.value }}</code>
        </div>
      </div>
    </template>

    <template v-if="fonts.length">
      <h2 id="typographie">Typographie</h2>
      <div v-for="f in fonts" :key="f.name" class="font">
        <div class="label">{{ f.name }} · {{ f.family.split(',')[0] }}</div>
        <div class="sample" :style="{ fontFamily: f.family }">{{ name }} : voici à quoi ressemble cette police</div>
        <div class="glyphs" :style="{ fontFamily: f.family }">Aa Bb Cc Dd Ee Ff Gg Hh · 0123456789 · éèàçù</div>
      </div>
    </template>

    <template v-if="sizes.length">
      <h3 id="tailles">Tailles</h3>
      <div class="scale">
        <div v-for="s in sizes" :key="s.name" class="row">
          <code>{{ s.name }} · {{ s.value }}</code>
          <span :style="{ fontSize: s.value, fontFamily: heading }">{{ name }}</span>
        </div>
      </div>
    </template>

    <template v-if="c.primary">
      <h2 id="composants">Composants</h2>
      <div class="stage" :style="{ background: c.background, color: c.textPrimary, fontFamily: body }">
        <div class="line">
          <span class="btn" :style="{ background: c.primary, color: c.onPrimary }">Bouton principal</span>
          <span v-if="c.primaryHover" class="btn" :style="{ background: c.primaryHover, color: c.onPrimary }">Au survol</span>
          <span class="btn" :style="{ border: '1px solid ' + (c.textPrimary || 'currentColor') }">Bouton secondaire</span>
        </div>
        <div class="line">
          <span class="badge" :style="{ background: c.surfaceRaised || c.surface, color: c.textSecondary }"><i :style="{ background: c.primary }"></i>BADGE</span>
          <span v-if="c.success" class="badge" :style="{ background: c.surfaceRaised || c.surface, color: c.success }">Succès</span>
          <span v-if="c.danger" class="badge" :style="{ background: c.surfaceRaised || c.surface, color: c.danger }">Erreur</span>
        </div>
        <div class="input" :style="{ background: c.surfaceRaised || c.surface, border: '1px solid ' + (c.border || 'currentColor'), color: c.textMuted }">Champ de saisie</div>
        <div v-if="c.surface" class="card" :style="{ background: c.surface, border: '1px solid ' + (c.border || 'transparent') }">
          <div class="title" :style="{ fontFamily: heading }">Une carte</div>
          <div :style="{ color: c.textMuted, fontSize: '13px' }">Avec son texte secondaire</div>
          <div class="track" :style="{ background: c.surfaceRaised || c.border }"><div :style="{ background: c.primary }"></div></div>
        </div>
      </div>
    </template>

    <template v-if="radii.length || shadows.length || spaces.length">
      <h2 id="forme">Arrondis, ombres, espacements</h2>
      <div v-if="radii.length" class="shapes">
        <div v-for="r in radii" :key="r.name" class="shape"><div class="box" :style="{ borderRadius: r.value, background: c.primary || 'var(--vp-c-brand-1)' }"></div><code>{{ r.name }} · {{ r.value }}</code></div>
      </div>
      <div v-if="shadows.length" class="shapes">
        <div v-for="s in shadows" :key="s.name" class="shape"><div class="box light" :style="{ boxShadow: s.value }"></div><code>ombre {{ s.name }}</code></div>
      </div>
      <div v-if="spaces.length" class="spaces">
        <div v-for="s in spaces" :key="s.name" class="row"><code>{{ s.name }} · {{ s.value }}</code><i :style="{ width: s.value, background: c.primary || 'var(--vp-c-brand-1)' }"></i></div>
      </div>
    </template>
  </div>
</template>

<style scoped>
.ds h2 { margin-top: 48px; }
.ds figure { margin: 0; }
.logos { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 12px; margin-top: 16px; }
.logos figure { border-radius: 14px; padding: 32px 20px 12px; text-align: center; border: 1px solid var(--vp-c-divider); }
.logos img { height: 44px; margin: 0 auto 18px; object-fit: contain; max-width: 100%; }
.logos img.mark { height: 64px; margin-bottom: 8px; margin-top: -10px; }
.on-dark { background: #0b0b0b; color: #8a8a8f; }
.on-light { background: #f5f5f5; color: #555; }
.logos figcaption { font-size: 12px; }
.swatches { display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 12px; margin-top: 16px; }
.swatch { display: flex; flex-direction: column; gap: 4px; font-size: 13px; }
.chip { height: 84px; border-radius: 12px; border: 1px solid rgba(138, 136, 128, 0.35); }
.font { margin-top: 16px; padding: 18px; border-radius: 14px; border: 1px solid var(--vp-c-divider); }
.font .label { font-size: 12px; color: var(--vp-c-text-2); text-transform: uppercase; letter-spacing: 0.06em; }
.font .sample { font-size: 30px; line-height: 1.2; margin: 8px 0; }
.font .glyphs { font-size: 15px; color: var(--vp-c-text-2); }
.scale .row, .spaces .row { display: flex; align-items: center; gap: 16px; padding: 6px 0; border-bottom: 1px solid var(--vp-c-divider); }
.scale code, .spaces code { min-width: 130px; }
.scale span { line-height: 1.1; }
.spaces i { display: block; height: 14px; border-radius: 3px; }
.stage { margin-top: 16px; padding: 24px; border-radius: 16px; display: flex; flex-direction: column; gap: 18px; border: 1px solid var(--vp-c-divider); }
.line { display: flex; gap: 10px; flex-wrap: wrap; align-items: center; }
.btn { padding: 0.75rem 1.5rem; border-radius: 9999px; font-weight: 600; font-size: 14px; }
.badge { display: inline-flex; align-items: center; gap: 8px; padding: 6px 12px; border-radius: 9999px; font-size: 11px; letter-spacing: 0.06em; }
.badge i { width: 7px; height: 7px; border-radius: 9999px; }
.input { padding: 10px 14px; border-radius: 0.625rem; font-size: 14px; max-width: 360px; }
.card { padding: 1rem; border-radius: 1rem; max-width: 420px; }
.title { font-weight: 700; font-size: 18px; }
.track { height: 6px; border-radius: 9999px; margin-top: 10px; width: 160px; overflow: hidden; }
.track div { height: 100%; width: 62%; border-radius: 9999px; }
.shapes { display: flex; gap: 20px; flex-wrap: wrap; margin: 20px 0; }
.shape { display: flex; flex-direction: column; align-items: center; gap: 8px; font-size: 12px; }
.box { width: 84px; height: 64px; }
.box.light { background: var(--vp-c-bg-elv); border-radius: 12px; border: 1px solid var(--vp-c-divider); }
</style>
