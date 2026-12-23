import DefaultTheme from 'vitepress/theme'
import Mermaid from './Mermaid.vue'
import DesignSystem from './DesignSystem.vue'
import './custom.css'

export default {
  extends: DefaultTheme,
  enhanceApp({ app }) {
    app.component('Mermaid', Mermaid)
    app.component('DesignSystem', DesignSystem)
  },
}
