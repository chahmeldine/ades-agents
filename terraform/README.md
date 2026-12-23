# terraform/

Provisionne l'infra par provider : **GitHub** (repo), **Vercel** (web),
**Cloudflare R2** (storage), **Cloudflare CDN** (DNS + cache), **Neon**
(Postgres), **Render** (backend, tier gratuit). Chaque provider est un module
indépendant sous `modules/`, composé dans `environments/<projet>/`.

Un `terraform apply` crée le repo GitHub, le connecte directement à
Vercel/Render (`module.repo.full_name`/`html_url`), et crée le dossier
Infisical de ce projet (`infisical_secret_folder`) — rien à faire à la main
au-delà de `terraform.tfvars`.

## Un seul projet Infisical partagé entre toutes tes apps

Pas besoin de recréer un projet Infisical (ni une machine identity) à chaque
nouvelle app : garde le même `infisical_project_id` partout. Chaque
environnement obtient juste son propre **dossier** (`/mon-app`), créé
automatiquement par `infisical_secret_folder` — les tokens de compte
(Cloudflare/Vercel/Neon/Render/GitHub) restent à la racine, partagés. Le MCP
`secrets-sync` lit un dossier précis via `INFISICAL_SECRET_PATH` (voir
`mcp-servers/secrets-sync/README.md`).

## Backend : Render par défaut, Railway en option hors Terraform

Railway n'a plus de tier gratuit permanent en 2026 (crédit d'essai unique
puis facturation à l'usage) et n'a pas de provider Terraform officiel
(seulement un provider communautaire peu mûr :
`terraform-community-providers/railway`). **Render** a un vrai tier gratuit
permanent pour les web services (avec mise en veille après 15 min
d'inactivité) et un provider Terraform officiel (`render-oss/render`) — c'est
le module `backend` par défaut (`backend_provider = "render"` dans
`variables.tf`).

Railway reste disponible si tu préfères payer pour éviter le cold-start :
mettre `backend_provider = "railway"` désactive le module `backend` côté
Terraform, et le provisioning se fait alors via le MCP `railway` déjà présent
dans ce repo (création de service, variables, domaines, buckets...), pas via
`terraform apply`.

## Principe : zéro secret dans les fichiers `.tf`/`.tfvars`

- `terraform.tfvars` ne contient que de la config (noms, régions, domaines).
- L'auth des providers (`VERCEL_API_TOKEN`, `CLOUDFLARE_API_TOKEN`,
  `NEON_API_KEY`) et les valeurs sensibles des variables (`vercel_env_vars`,
  etc.) sont injectées **au moment de l'apply** via le CLI officiel
  [`infisical run`](https://infisical.com/docs/cli/overview), qui lit le
  projet Infisical configuré et exporte les valeurs comme variables d'env
  éphémères pour la commande wrappée. Rien n'est jamais écrit sur disque.
- Les secrets *générés* par Terraform (ex: connection string Neon) sont
  écrits directement dans Infisical via la resource `infisical_secret` (voir
  `environments/_example/main.tf`), puis propagés vers Vercel/Railway par le
  MCP `secrets-sync` (`pushToProvider`).

## Bootstrap (une fois par compte Cloudflare)

Le state Terraform est stocké dans un bucket **Cloudflare R2** dédié
(`terraform-state`), backend S3-compatible. Ce bucket ne peut pas être créé
par Terraform lui-même (il stockerait son propre state) :

1. Créer le bucket `terraform-state` à la main (dashboard Cloudflare ou
   `wrangler r2 bucket create terraform-state`).
2. Créer un token R2 (access key/secret) dédié à ce bucket, à stocker dans
   Infisical **directement sous les noms `AWS_ACCESS_KEY_ID` /
   `AWS_SECRET_ACCESS_KEY`** (ce sont les noms que le backend S3 de Terraform
   lit nativement — ce sont bien des creds R2, pas un vrai compte AWS, mais
   il faut les nommer ainsi pour que `terraform init` les trouve).

## Limite connue : pas de locking distribué sur R2

Le backend `s3` pointé vers R2 n'a pas d'équivalent DynamoDB pour le lock
distribué (confirmé dans la doc Cloudflare). Convention tant qu'on est
solo : **un seul terminal lance `plan`/`apply` à la fois**. Si un
collaborateur ou une CI s'ajoute, migrer vers un backend avec locking natif
(ex: HCP Terraform) — `terraform init -migrate-state` suffit.

## Utilisation

```bash
# 1. Copier le squelette pour un nouveau projet
cp -r terraform/environments/_example terraform/environments/mon-projet
cp terraform/environments/mon-projet/terraform.tfvars.example \
   terraform/environments/mon-projet/terraform.tfvars
# adapter terraform.tfvars et backend.tf (PROJECT_NAME / ACCOUNT_ID)

# 2a. En un coup : init → plan (relecture humaine) → apply → secrets Railway si besoin
bash scripts/deploy.sh mon-projet
# backend_provider = "railway" dans ce environnement → ajouter le nom du service :
bash scripts/deploy.sh mon-projet prod mon-service-railway

# 2b. Étape par étape (plus de contrôle)
bash scripts/tf-init.sh mon-projet
bash scripts/tf-plan.sh mon-projet
bash scripts/tf-apply.sh mon-projet
```

Prérequis CLI : `terraform`, [`infisical`](https://infisical.com/docs/cli/overview)
(loggé ou avec une machine identity configurée), et `INFISICAL_PROJECT_ID` dans
l'environnement.

## Après l'apply : les mises à jour de code sont automatiques, sans rien de plus

Une fois `git_repository`/`repo_url` connecté (fait par l'apply), **chaque
`git push` déclenche déjà un redeploy** — c'est le comportement natif de
Vercel et Render, rien à ajouter côté ce repo. Pour Railway (hors Terraform),
le MCP railway a un tool `connect-service-source` qui fait la même connexion
une fois, à l'initialisation du service.

Ce que `deploy.sh`/`terraform apply` gère : la création/mise à jour de
l'infra et des env vars. Ce qu'il ne gère pas : le schéma de base de données
(migrations, à faire séparément — Terraform crée une base Neon vide) ni le
code applicatif lui-même (à écrire, avec Claude ou un autre agent).

## Ce qui n'est pas fait ici

- Pas de génération automatique de `terraform.tfvars` depuis `app-manifest/` :
  le schéma `app-manifest` (design-tokens.json, features.md...) n'existe pas
  encore comme fichiers concrets dans ce template — à brancher une fois le
  skill `app-spec` stabilisé.
- Les attributs exacts des ressources Cloudflare (`cloudflare_dns_record`,
  `data.cloudflare_zone`) et Neon (`connection_uri`) sont écrits d'après la
  doc au moment de la rédaction — le provider Cloudflare en particulier a
  renommé des ressources entre versions majeures. Vérifier avec
  `terraform init` + la doc de la version réellement installée avant le
  premier apply réel.
