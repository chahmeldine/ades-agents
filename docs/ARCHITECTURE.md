# Architecture

## Vue d'ensemble — 4 stations

```
STATION 0 — STACK (skill stack-init, une fois, figé)
   app-manifest/stack.json → frontend (nuxt|next) + database (neon|supabase)

STATION 1 — CONCEPTION (skills)
   Brief + inspiration libre → app-manifest/ (source de vérité)

STATION 2 — COFFRE-FORT (MCP secrets-sync)
   secrets.enc (SOPS+age) OU projet Infisical → lus par le MCP
   (même interface de tools des deux côtés, cf. SECRETS_BACKEND)

STATION 3 — PROVISIONING (Terraform)
   terraform/environments/<projet> → GitHub (repo) · Vercel (projet) · Cloudflare (R2 + CDN) · Neon (db) · Render (backend)
   Auth providers + secrets générés (ex: connection string Neon) transitent par Infisical,
   jamais par des fichiers .tf/.tfvars versionnés. Un seul projet Infisical partagé entre
   toutes les apps : chaque projet obtient juste son dossier (/<projet>), créé automatiquement.

STATION 4 — DÉPLOIEMENT (automatique après l'apply)
   git push → Vercel/Render redéploient tout seuls (aucune action requise ici)
   Drive (APK)
```

`scripts/deploy.sh <projet>` enchaîne tf-init → tf-plan (relecture humaine) →
tf-apply → push des secrets Railway si `backend_provider = "railway"` (Vercel/
Render reçoivent déjà leurs env vars directement via l'apply). Voir
`terraform/README.md`.

Backend : **Render** par défaut (`backend_provider = "render"`) — vrai tier
gratuit permanent, provider Terraform officiel. **Railway** reste disponible
(`backend_provider = "railway"`) mais hors Terraform, via son MCP dédié déjà
scripté — Railway n'a plus de tier gratuit permanent en 2026 et n'a pas de
provider Terraform officiel mûr.

## Stack switchable — figé une fois, pas un bouton à bascule

`app-manifest/stack.json` (`{ "frontend": "nuxt"|"next", "database":
"neon"|"supabase" }`) est la source de vérité, écrite une fois par le skill
`stack-init` au démarrage du projet. Maintenir deux implémentations vivantes
en parallèle sur un projet déjà codé n'est pas réaliste — changer d'avis
après coup est un vrai chantier de migration, pas une bascule.

- **Frontend** : le pipeline de design tokens (Style Dictionary → CSS +
  Tailwind) est identique des deux côtés, aucun fork nécessaire. Seul le
  scaffold applicatif change (`apps/web/` = Nuxt par défaut, ou remplacé par
  `skills/stack-init/templates/web-next/`).
- **Database** : Neon = entièrement automatisé par Terraform
  (`terraform/modules/neon`). Supabase = projet créé **à la main** sur leur
  dashboard (`mcp-servers/supabase` n'a que `getProjectInfo`/`runMigration`,
  aucune capacité de création), géré ensuite via ce même MCP.
- Terraform lit ces choix comme de simples valeurs de tfvars
  (`db_provider`, `frontend_framework`) — mêmes modules, pas de code
  dupliqué.

## Backend & API — doc OpenAPI automatique

`apps/backend/` (Fastify + Zod) : le schéma de validation Zod d'une route EST sa
documentation — `fastify-type-provider-zod` + `@fastify/swagger` génèrent
la spec OpenAPI directement, zéro duplication. UI interactive (Scalar) sur
`/docs`, spec brute sur `/openapi.json` — utile aussi pour qu'un agent
connaisse la forme exacte de l'API sans lire tout le code.

## Sécurité — scan de secrets avant chaque commit

`.githooks/pre-commit` (activé via `scripts/setup-hooks.sh`, une fois par
clone) lance `gitleaks protect --staged` avant tout commit — bloque un
secret réel avant qu'il n'atteigne git. `.gitleaks.toml` allowlist les
fichiers `.example` du repo (valeurs factices à but documentaire).

## Skills vs MCP — la règle de découpage

| Si la brique… | Alors c'est… | Pourquoi |
|---------------|--------------|----------|
| produit du contenu (md, json, assets) | un **skill** | pas de secret, génération |
| appelle une API authentifiée | un **MCP** | code typé, secrets côté serveur |
| manipule des secrets | un **MCP** | jamais dans le contexte de l'IA |

## Source de vérité : app-manifest/

Tout le reste lit ici. Web (Nuxt) et mobile (Flutter) ne partagent pas de code,
mais partagent la même source → cohérence par construction.

## Design system — entrée flexible, sortie fixe

Source d'inspiration LIBRE (HTML, URL, logo, image, texte, ou champ libre)
→ design-tokens.json (toujours le même format)
→ générateurs web + mobile (Style Dictionary)
→ Penpot (recommandé, gratuit/self-hostable, MCP officiel — voir
`docs/penpot-setup.md`) ou Figma (Enterprise uniquement) en sortie optionnelle.

Couvre la FORME complète : couleurs, typo, rayons, ombres, espacements, icônes.

## Secrets — deux backends possibles (SECRETS_BACKEND)

**Option A — SOPS + age (historique, 100% local)**
- `secrets.enc.yaml` : coffre chiffré, dans le repo (illisible sans clé).
- `age.key` : clé maître, dans 1Password + sauvegarde. JAMAIS sur Git.
- Flux : artefact central chiffré → déchiffré en mémoire (MCP) → poussé vers les
  variables natives de chaque provider.

**Option B — Infisical (coffre en ligne, recommandé pour démarrer)**
- Cloud gratuit au démarrage, migrable vers self-host (Docker) plus tard sans
  changer de code (`INFISICAL_SITE_URL` change, tout le reste identique) —
  voir `docs/secrets-migration.md`.
- Auth par machine identity (Universal Auth), jamais un token utilisateur.
- Flux identique côté MCP : mêmes tools `decryptSecrets`/`pushToProvider`.
- Sert aussi de cible d'écriture pour les secrets générés par Terraform
  (resource `infisical_secret`), qui sont ensuite propagés vers Vercel/Railway
  par `pushToProvider`.

**Identifiants pour l'humain (optionnel)** — le tool `createCredential` génère un
login/mot de passe et l'écrit dans Infisical (apps) **et** dans une collection
Bitwarden (autofill navigateur) via un compte « bot » dédié dont les
identifiants vivent eux-mêmes dans Infisical. Le mot de passe ne transite jamais
par le contexte de l'IA. Voir `docs/bitwarden-setup.md`.

Détail des deux backends : `mcp-servers/secrets-sync/README.md`.

## Conventions

- Frames/boards (Penpot ou Figma) : préfixes `Page/` (web) et `Screen/` (mobile), PascalCase.
- Tokens : raisonner en sémantique (primary), jamais en valeur brute (#4F46E5).
- Pages : chaque page liée à une fonctionnalité (`Lié à : Fx`), pas d'orphelin.

## Stack

- Web : Nuxt 3 par défaut, Next.js en option (`app-manifest/stack.json`)
- Backend : Fastify + Zod + doc OpenAPI (Scalar)
- Mobile : Flutter (Dart)
- Database : Neon par défaut, Supabase en option
- MCP : TypeScript (SDK officiel)
- Tokens : Style Dictionary
- Secrets : SOPS + age (historique) ou Infisical (en ligne, recommandé)
- Infra : Terraform (GitHub, Vercel, Cloudflare R2/CDN, Neon, Render) — state
  sur bucket R2
- Sécurité : gitleaks en pre-commit
- Mobile distrib : APK via Google Drive (Android), iOS plus tard (TestFlight)
