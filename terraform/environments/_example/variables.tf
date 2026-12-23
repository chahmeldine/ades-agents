variable "project_name" {
  description = "Nom court du projet (utilisé pour Vercel, Neon, bucket R2)."
  type        = string
}

variable "domain" {
  description = "Domaine principal, déjà ajouté à Cloudflare (ex: mon-app.com)."
  type        = string
}

variable "github_owner" {
  description = "Compte ou organisation GitHub où créer le repo du projet."
  type        = string
}

variable "repo_visibility" {
  description = "Visibilité du repo créé automatiquement : public | private | internal."
  type        = string
  default     = "private"
}

variable "cloudflare_account_id" {
  description = "ID du compte Cloudflare."
  type        = string
}

variable "neon_region_id" {
  description = "Région Neon."
  type        = string
  default     = "aws-eu-central-1"
}

variable "db_provider" {
  description = "\"neon\" (défaut, provisioning Terraform automatique) ou \"supabase\" (projet créé à la main, géré ensuite via le MCP supabase — pas de capacité de création côté MCP)."
  type        = string
  default     = "neon"

  validation {
    condition     = contains(["neon", "supabase"], var.db_provider)
    error_message = "db_provider doit être \"neon\" ou \"supabase\"."
  }
}

variable "frontend_framework" {
  description = "Valeur passée au module vercel : \"nuxtjs\" ou \"nextjs\", selon app-manifest/stack.json (frontend)."
  type        = string
  default     = "nuxtjs"

  validation {
    condition     = contains(["nuxtjs", "nextjs"], var.frontend_framework)
    error_message = "frontend_framework doit être \"nuxtjs\" ou \"nextjs\" (cf. app-manifest/stack.json)."
  }
}

variable "dns_records" {
  description = "Enregistrements DNS proxiés (cf. module cloudflare-cdn)."
  type = map(object({
    type    = string
    content = string
  }))
  default = {}
}

variable "vercel_env_vars" {
  description = "Env vars Vercel — valeurs sensibles fournies via TF_VAR_vercel_env_vars par `infisical run`, jamais dans terraform.tfvars."
  type = map(object({
    value     = string
    targets   = list(string)
    sensitive = bool
  }))
  default   = {}
  sensitive = true
}

variable "infisical_project_id" {
  description = "ID du projet Infisical où écrire les secrets générés par Terraform."
  type        = string
}

variable "infisical_environment" {
  description = "Environnement Infisical cible (dev/staging/prod)."
  type        = string
  default     = "prod"
}

variable "infisical_site_url" {
  description = "URL de l'instance Infisical (cloud par défaut, VPS self-hosted plus tard)."
  type        = string
  default     = "https://app.infisical.com"
}

variable "backend_provider" {
  description = "\"render\" (défaut, tier gratuit, géré par ce Terraform) ou \"railway\" (géré hors Terraform, via le MCP railway)."
  type        = string
  default     = "render"

  validation {
    condition     = contains(["render", "railway"], var.backend_provider)
    error_message = "backend_provider doit être \"render\" ou \"railway\"."
  }
}

variable "backend_domains" {
  description = "Domaines custom du backend Render (ex: [\"api.mon-app.com\"])."
  type        = set(string)
  default     = []
}

variable "backend_env_vars" {
  description = "Env vars du backend Render — valeurs sensibles via TF_VAR_backend_env_vars (infisical run), jamais dans terraform.tfvars."
  type        = map(string)
  default     = {}
  sensitive   = true
}
