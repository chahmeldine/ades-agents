/**
 * style-dictionary.config.js
 * Un seul fichier de tokens -> deux sorties (Nuxt + Flutter).
 * Lancer : npx style-dictionary build --config ./style-dictionary.config.js
 */

export default {
  source: ['app-manifest/design-tokens.json'],
  platforms: {
    // ── WEB (Nuxt) ────────────────────────────────────────────────
    web: {
      transformGroup: 'css',
      buildPath: 'apps/web/assets/design/',
      files: [
        {
          destination: 'tokens.css',
          format: 'css/variables',
          options: { outputReferences: true } // garde --primary: var(--blue-500)
        },
        {
          destination: 'tailwind.tokens.js',
          format: 'javascript/module-flat'
        }
      ]
    },

    // ── MOBILE (Flutter) ──────────────────────────────────────────
    flutter: {
      transformGroup: 'flutter',
      buildPath: 'mobile/lib/theme/',
      files: [
        {
          destination: 'app_tokens.dart',
          format: 'flutter/class.dart',
          options: { className: 'AppTokens' }
        }
      ]
    }
  }
};
