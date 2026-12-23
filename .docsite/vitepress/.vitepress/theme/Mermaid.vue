<script setup>
import { onMounted, ref, watch } from 'vue'
import { useData } from 'vitepress'

const props = defineProps({ code: String })
const { isDark, theme } = useData()
const svg = ref('')
const error = ref('')

async function draw() {
  const { default: mermaid } = await import('mermaid')
  const brand = theme.value.brand || {}
  const accent = brand.color || '#3451b2'
  mermaid.initialize({
    startOnLoad: false,
    theme: 'base',
    themeVariables: isDark.value
      ? { darkMode: true, background: '#1b1b1f', primaryColor: '#202127', primaryTextColor: '#f0f0f0', primaryBorderColor: accent, lineColor: '#8a8a8f', secondaryColor: '#161618', tertiaryColor: '#161618', actorBkg: '#202127', actorBorder: accent, actorTextColor: '#f0f0f0', signalColor: '#c9c9cf', signalTextColor: '#f0f0f0', noteBkgColor: '#2a2a31', noteTextColor: '#f0f0f0', labelBoxBkgColor: '#202127', labelTextColor: '#f0f0f0', loopTextColor: '#f0f0f0', attributeBackgroundColorOdd: '#161618', attributeBackgroundColorEven: '#202127' }
      : { primaryColor: '#f6f6f7', primaryTextColor: '#1b1b1f', primaryBorderColor: brand.colorLight || accent, lineColor: '#8a8a8f', secondaryColor: '#f0f0f2', tertiaryColor: '#f0f0f2' },
  })
  try {
    const id = 'mmd-' + Math.random().toString(36).slice(2)
    svg.value = (await mermaid.render(id, decodeURIComponent(props.code))).svg
    error.value = ''
  } catch (e) {
    error.value = String(e?.message || e)
  }
}

onMounted(draw)
watch(isDark, draw)
</script>

<template>
  <div v-if="error" class="mermaid-error" data-mermaid-error>Unreadable diagram: {{ error }}</div>
  <div v-else class="mermaid-box" v-html="svg"></div>
</template>

<style scoped>
.mermaid-box { margin: 20px 0; padding: 16px; border: 1px solid var(--vp-c-divider); border-radius: 12px; overflow-x: auto; text-align: center; }
.mermaid-box :deep(svg) { max-width: 100%; height: auto; }
/* mermaid mesure ses textes hors de la page : sans ça, les styles de paragraphe de la doc les coupent */
.mermaid-box :deep(foreignObject p), .mermaid-box :deep(foreignObject div), .mermaid-box :deep(foreignObject span) { margin: 0 !important; line-height: 1.5 !important; }
.mermaid-error { color: #e5484d; font-size: 13px; }
</style>
