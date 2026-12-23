// Règles recommandées Nuxt 3 (Vue + TypeScript). Lancé par `npm run lint` et par la CI.
import { createConfigForNuxt } from '@nuxt/eslint-config/flat'

export default createConfigForNuxt({
  dirs: { src: ['src'] },
}).append({
  ignores: ['.nuxt/**', '.output/**', 'dist/**', 'assets/design/**'],
})
