# Sécurité applicative (front + back)

Socle activé par défaut dans le template. Chaque point est vérifié par un test ou
une inspection réelle (voir « Vérifier »). Les secrets d'infrastructure
(Infisical, Terraform, gitleaks) sont décrits ailleurs : `AGENTS.md` et
`docs/secrets-migration.md`.

## Backend (`apps/backend/`, Fastify)

| Risque | Mesure | Où |
|---|---|---|
| Config erronée / secret dans un message d'erreur | Variables validées au démarrage ; l'erreur liste les noms, jamais les valeurs | `src/app/config/env.ts` |
| Clickjacking, sniffing, divulgation de version | `@fastify/helmet` : CSP `default-src 'none'`, `nosniff`, HSTS, pas de `x-powered-by` | `src/app/http/plugins/security.ts` |
| Appels navigateur d'origines tierces | CORS fermé par défaut, liste blanche `CORS_ORIGINS` | idem |
| Force brute, abus | Limite de débit par IP (`RATE_LIMIT_MAX`/`RATE_LIMIT_WINDOW`), `/health` exempté | idem |
| Entrées malformées | Validation Zod de chaque route ; 400 avec chemins fautifs | `features/*/presentation/http/*.schemas.ts`, `src/app/http/plugins/errors.ts` |
| Corps géant | `BODY_LIMIT_BYTES` (1 Mo), 413 au-delà | `src/app/http/createHttpApp.ts` |
| Fuite d'informations internes | 5xx → message générique, détail et stack dans les logs seulement | `src/app/http/plugins/errors.ts` |
| Identifiants dans les logs | `authorization`, `cookie`, `set-cookie` expurgés | `src/app/http/createHttpApp.ts` |
| Doc API exposée | `/docs` et `/openapi.json` fermés en production (`DOCS_ENABLED=true` pour ouvrir) | `src/app/config/env.ts` |
| IP client erronée derrière un proxy | `TRUST_PROXY=true` sur Render/Railway/Cloudflare | `src/app/http/createHttpApp.ts` |

## Frontend (`apps/web/`, Nuxt 3)

| Risque | Mesure | Où |
|---|---|---|
| XSS | CSP avec nonce par requête (`nuxt-security`), `script-src-attr 'none'`, `object-src 'none'` ; pas de `v-html` sur du contenu utilisateur | `nuxt.config.ts` |
| Clickjacking, sniffing, referrer | `X-Frame-Options`, `X-Content-Type-Options`, `Referrer-Policy: no-referrer`, `Permissions-Policy`, HSTS | idem |
| Abus du serveur Nuxt | Limite de débit et de taille de requête | idem |
| CORS permissif | Désactivé sur le serveur Nuxt (le module met `*` par défaut) | idem |
| Secret exposé au navigateur | Rien de secret dans `runtimeConfig.public` ; clés privées au premier niveau de `runtimeConfig` | idem |
| URL d'API codée en dur | L'URL vient de `NUXT_PUBLIC_API_URL`, injectée dans l'adaptateur HTTP par le conteneur | `src/app/bootstrap/container.ts` |

**À savoir** : la CSP est calculée au **build** ; `NUXT_PUBLIC_API_URL` doit donc
être défini au moment du build (Vercel : variable d'environnement du projet),
sinon les appels vers l'API seront bloqués par `connect-src`.

## Règles pour ajouter du code

1. Toute route a un schéma Zod pour le corps, les paramètres **et** la réponse
   (la réponse filtre aussi les champs : un champ non déclaré ne sort pas).
2. Aucune lecture de `process.env` hors `app/config/env.ts` (back). Toute nouvelle
   variable y est déclarée et validée.
3. Routes protégées : authentification vérifiée côté serveur, jamais seulement
   dans le front. L'autorisation (qui a le droit de lire/modifier cette ressource)
   se vérifie à chaque requête, pas à la connexion.
4. Requêtes SQL paramétrées uniquement (jamais de concaténation de chaînes).
5. Pas de secret en clair dans le code, les logs, les messages d'erreur ni
   `runtimeConfig.public`.
6. `npm audit` avant chaque mise en production ; mettre à jour plutôt que
   d'ignorer (voir « Dette connue »).

## Pas encore en place (à décider par projet)

- **Authentification / sessions** : volontairement absente du template (dépend
  du projet : JWT, session cookie, fournisseur OAuth). Ajouter en feature
  `features/auth/` avec cookies `HttpOnly`/`Secure`/`SameSite`.
- **Protection CSRF** : nécessaire dès qu'une authentification par cookie existe.
- **Journal d'audit** des actions sensibles.
- **Sauvegardes et chiffrement** de la base : à régler chez Neon/Supabase.

## Vérifier

```bash
cd apps/backend && npm test        # 18 tests : en-têtes, CORS, débit, erreurs, config, docs fermées, use cases
cd apps/backend && npm run check:arch   # frontières de couches (aussi dans apps/web/)
cd apps/backend && npm audit       # 0 vulnérabilité au dernier contrôle
cd apps/web && NUXT_PUBLIC_API_URL=https://api.exemple.com npx nuxt build
cd apps/web && node .output/server/index.mjs   # puis: curl -I localhost:3000
```

## Dette connue

`apps/web/` : `npm audit` signale 20 vulnérabilités dans des dépendances transitives
d'outils de build/développement (Nuxt, Tailwind, devtools). Aucune correction
sans mise à jour majeure (`npm audit fix --force` casserait la chaîne de build).
À réévaluer à chaque montée de version de Nuxt ; non bloquant pour le
template, à traiter avant la première mise en production d'un projet.
