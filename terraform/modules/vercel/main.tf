# Module Vercel — crée un projet, ses domaines et ses variables d'environnement.
# Provider officiel : https://registry.terraform.io/providers/vercel/vercel
# Auth (VERCEL_API_TOKEN) injectée à l'apply par `infisical run` — jamais ici.

terraform {
  required_providers {
    vercel = {
      source  = "vercel/vercel"
      version = "~> 4.0"
    }
  }
}

resource "vercel_project" "this" {
  name      = var.project_name
  framework = var.framework
  team_id   = var.team_id

  # git_repository est un objet (pas un bloc) dans ce schéma de provider —
  # vérifié contre le schéma réel installé (v4.8.2).
  git_repository = var.git_repository == null ? null : {
    type = "github"
    repo = var.git_repository
  }
}

resource "vercel_project_domain" "custom" {
  for_each   = toset(var.domains)
  project_id = vercel_project.this.id
  team_id    = var.team_id
  domain     = each.value
}

# Les valeurs viennent de var.env_vars, alimenté à l'apply par TF_VAR_env_vars
# (via `infisical run`) — jamais depuis terraform.tfvars.
resource "vercel_project_environment_variable" "this" {
  # nonsensitive() sur les clés seulement (les noms de variables ne sont pas
  # secrets, seules leurs valeurs le sont) — for_each refuse une valeur
  # sensible telle quelle (vérifié : erreur réelle de Terraform).
  for_each   = nonsensitive(var.env_vars)
  project_id = vercel_project.this.id
  team_id    = var.team_id
  key        = each.key
  value      = each.value.value
  target     = each.value.targets
  sensitive  = each.value.sensitive
}
