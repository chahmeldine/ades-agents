# web (Nuxt 3)

Frontend. Les données passent par l'API de `backend/` (jamais d'accès base
direct depuis le front). Sécurité : voir `docs/SECURITY.md`.

## Structure (Clean Architecture, feature-based — `srcDir: src`)

```
src/
  app/bootstrap/       container.ts (câblage use cases ↔ adaptateurs) + plugin.ts (Nuxt)
  features/<feature>/
    domain/            entités, règles métier (aucun Vue, aucun HTTP)
    application/       use-cases/ + ports/ (interfaces)
    infrastructure/    adaptateurs (fetch, stockage) implémentant les ports
    presentation/      components/, composables/, pages/ (Vue)
    tests/
  pages/ layouts/ app.vue   imposés par Nuxt : restent minces, assemblent la présentation
  shared/              ui/ utils/ transversal, sans logique métier
assets/design/         tokens.css — GÉNÉRÉ par scripts/build-tokens.sh, ne pas éditer (racine de web/)
```

Guide complet et règles : `docs/CLEAN-ARCHITECTURE.md`. Gabarit : `features/status/`.

## Règles

- La présentation appelle des **use cases** (via `useNuxtApp().$container`), jamais un
  adaptateur concret ni `fetch` directement.
- `domain/` et `application/` n'importent ni Vue ni Nuxt ; testés avec de faux ports (Vitest).
- Les modèles de présentation ne sont pas ceux du serveur : DTO explicites, contrat
  dans `../../contracts/openapi.json`.
- Couleurs, rayons, espacements : tokens, jamais de valeur brute.
- Aucun secret dans `runtimeConfig.public` (envoyé au navigateur).
- `v-html` interdit sur du contenu non entièrement de confiance.

## Commandes

```bash
npm install
npm run dev
npm test             # Vitest (use cases, adaptateurs)
npm run check:arch   # frontières de couches
NUXT_PUBLIC_API_URL=https://api.exemple.com npm run build   # l'URL de l'API est lue au build (CSP)
node .output/server/index.mjs
```
