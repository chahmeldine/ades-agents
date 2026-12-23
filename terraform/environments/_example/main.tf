# Squelette d'environnement — copier ce dossier vers
# terraform/environments/<ton-projet>/ et adapter variables.tf/backend.tf.
#
# Aucune valeur secrète ici : l'auth des providers (Vercel/Cloudflare/Neon) et
# les credentials du backend R2 sont injectés à l'apply par `infisical run`
# (voir terraform/README.md et scripts/tf-*.sh).

terraform {
  required_providers {
    vercel = {
      source  = "vercel/vercel"
      version = "~> 4.0"
    }
    cloudflare = {
      source  = "cloudflare/cloudflare"
      version = "~> 5.0"
    }
    neon = {
      source  = "kislerdm/neon"
      version = "~> 0.9"
    }
    infisical = {
      source  = "Infisical/infisical"
      version = "~> 0.15"
    }
    render = {
      source  = "render-oss/render"
      version = "~> 1.8"
    }
    github = {
      source  = "integrations/github"
      version = "~> 6.0"
    }
  }
}

# Chaque provider lit son token depuis l'environnement (VERCEL_API_TOKEN,
# CLOUDFLARE_API_TOKEN, NEON_API_KEY, GITHUB_TOKEN) — injecté par
# `infisical run`, jamais ici.
provider "vercel" {}
provider "cloudflare" {}
provider "neon" {}
provider "render" {} # inutilisé si backend_provider = "railway"
provider "github" {
  owner = var.github_owner
}

provider "infisical" {
  host = var.infisical_site_url
  # auth également via env (INFISICAL_CLIENT_ID/INFISICAL_CLIENT_SECRET)
}

# Un seul projet Infisical partagé entre toutes les apps (les tokens de
# compte — Cloudflare/Vercel/Neon/Render/GitHub — restent à la racine) :
# chaque projet obtient juste son propre dossier pour ses secrets générés
# (ex: connection string Neon), sans re-créer de projet Infisical ni de
# machine identity à chaque fois.
resource "infisical_secret_folder" "this" {
  name              = var.project_name
  folder_path       = "/"
  environment_slug  = var.infisical_environment
  project_id        = var.infisical_project_id
}

# Repo GitHub du projet — un seul apply crée le repo, Vercel/Render s'y
# connectent tout de suite après (cf. modules web/backend ci-dessous).
module "repo" {
  source     = "../../modules/github"
  repo_name  = var.project_name
  visibility = var.repo_visibility
}

# Neon par défaut (provisioning automatique). Supabase reste disponible
# (db_provider = "supabase") mais désactive ce module — leur MCP
# (mcp-servers/supabase) n'a pas de capacité de création de projet, à faire
# à la main sur le dashboard Supabase avant d'utiliser runMigration/getProjectInfo.
module "db" {
  count = var.db_provider == "neon" ? 1 : 0

  source        = "../../modules/neon"
  project_name  = var.project_name
  region_id     = var.neon_region_id
  database_name = "app"
  role_name     = "app_owner"
}

module "storage" {
  source      = "../../modules/cloudflare-r2"
  account_id  = var.cloudflare_account_id
  bucket_name = "${var.project_name}-storage"
}

module "cdn" {
  source    = "../../modules/cloudflare-cdn"
  zone_name = var.domain
  records   = var.dns_records
}

module "web" {
  source         = "../../modules/vercel"
  project_name   = var.project_name
  framework      = var.frontend_framework
  git_repository = module.repo.full_name
  domains        = [var.domain]
  env_vars       = var.vercel_env_vars
}

# Backend : Render par défaut (tier gratuit permanent). Railway reste
# disponible mais géré hors Terraform, via son MCP dédié (pas de provider
# officiel mûr) — mettre backend_provider = "railway" désactive ce module et
# ne fait rien ici ; provisionner Railway via le MCP dans ce cas.
module "backend" {
  count  = var.backend_provider == "render" ? 1 : 0
  source = "../../modules/render"

  service_name = "${var.project_name}-api"
  repo_url     = module.repo.html_url
  domains      = var.backend_domains
  env_vars     = var.backend_env_vars
}

# Boucle fermée : la connection string générée par Neon est écrite directement
# dans Infisical, dans le dossier propre à ce projet (jamais dans le state en
# clair côté consommation — le state la contient malgré tout, d'où le bucket
# R2 dédié à protéger comme un secret). `pushToProvider` (MCP secrets-sync,
# avec INFISICAL_SECRET_PATH="/${var.project_name}") la propage ensuite vers
# Vercel/Railway. Rien à écrire ici si db_provider = "supabase" — ses clés
# (NUXT_PUBLIC_SUPABASE_URL, SUPABASE_SERVICE_KEY...) sont rentrées à la main
# dans Infisical après création manuelle du projet Supabase.
resource "infisical_secret" "neon_database_url" {
  count = var.db_provider == "neon" ? 1 : 0

  name         = "NEON_DATABASE_URL"
  value        = module.db[0].connection_uri
  workspace_id = var.infisical_project_id
  env_slug     = var.infisical_environment
  folder_path  = infisical_secret_folder.this.path
}
