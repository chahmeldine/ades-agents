---
name: stack-init
description: >
  Choisit et fige le stack technique d'un projet (frontend : Nuxt ou Next ;
  base de données : Neon ou Supabase) — une seule fois, au démarrage du
  projet. Écrit app-manifest/stack.json comme source de vérité, scaffold
  apps/web/ en conséquence. Déclencheurs : "nouveau projet", "choisir le stack",
  "Next au lieu de Nuxt", "Supabase au lieu de Neon".
---

# stack-init

## Pourquoi une seule fois, pas un bouton à bascule

Maintenir Nuxt ET Next (ou Neon ET Supabase) vivants en parallèle sur un
projet déjà codé double le travail indéfiniment. Ce skill **fige un choix
de départ** — changer d'avis après coup est un vrai chantier de migration,
pas une bascule.

## Étape 1 — Poser la question (si `app-manifest/stack.json` n'existe pas)

Deux choix indépendants :
- **Frontend** : `nuxt` (défaut — déjà scaffoldé dans `apps/web/`) ou `next`.
- **Database** : `neon` (défaut — géré par `terraform/modules/neon`,
  provisioning automatique) ou `supabase` (**projet à créer à la main** sur
  le dashboard Supabase — leur MCP `mcp-servers/supabase` n'a que
  `getProjectInfo`/`runMigration`, aucune capacité de création).

Écrire le résultat dans `app-manifest/stack.json` :
```json
{ "frontend": "nuxt", "database": "neon" }
```

## Étape 2 — Scaffolder `apps/web/` selon `frontend`

- **`nuxt`** : rien à faire, `apps/web/` est déjà le scaffold Nuxt par défaut.
- **`next`** : remplacer le contenu de `apps/web/` par
  `skills/stack-init/templates/web-next/` (copier tous les fichiers,
  écraser `apps/web/package.json`, `apps/web/app.vue` etc. n'existeront plus — Next
  utilise `app/` pas `pages/` + `app.vue`).

Dans les deux cas, la sortie de `scripts/build-tokens.sh`
(`apps/web/assets/design/tokens.css` + `tailwind.tokens.js`) reste identique —
le pipeline de design tokens ne dépend pas du framework (CSS + Tailwind
consommés pareil des deux côtés).

## Étape 3 — Ajuster selon `database`

- **`neon`** : ne rien ajouter côté `apps/web/` — l'accès DB passe uniquement
  par `apps/backend/` (API Fastify), jamais directement depuis le frontend.
- **`supabase`** :
  - Nuxt : ajouter `@nuxtjs/supabase` à `apps/web/package.json` +
    `modules: [...]` dans `nuxt.config.ts`, et les clés `runtimeConfig`
    (`NUXT_PUBLIC_SUPABASE_URL`, `NUXT_PUBLIC_SUPABASE_ANON_KEY`,
    `SUPABASE_SERVICE_KEY` côté serveur) — voir l'historique git de
    `apps/web/nuxt.config.ts` pour la forme exacte retirée lors du passage à
    Neon par défaut.
  - Next : ajouter `@supabase/supabase-js`, créer un client dans
    `apps/web/lib/supabase.ts` lisant `NEXT_PUBLIC_SUPABASE_URL`/
    `NEXT_PUBLIC_SUPABASE_ANON_KEY`.

## Étape 4 — Terraform

Dans `terraform/environments/<projet>/terraform.tfvars` :
- `db_provider = "neon"` (défaut, module Terraform actif) ou
  `db_provider = "supabase"` (module Neon désactivé — provisionner le
  projet Supabase à la main d'abord, cf. étape 1).
- `framework` du module `vercel` (dans `main.tf` du projet) :
  `"nuxtjs"` ou `"nextjs"` selon `stack.json.frontend` — déjà supporté par
  `terraform/modules/vercel`, juste une valeur différente.

## Fichiers de ce skill

- `templates/web-next/` : scaffold Next.js complet (App Router, Tailwind
  v4, TypeScript) — même niveau de simplicité que `apps/web/` (Nuxt) actuel.
