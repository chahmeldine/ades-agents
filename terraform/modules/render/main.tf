# Module Render — backend avec un vrai tier gratuit permanent (alternative à
# Railway, qui n'a plus de tier gratuit en 2026 — reste géré via son MCP si
# préféré, cf. terraform/README.md).
# Provider officiel : https://registry.terraform.io/providers/render-oss/render
# Auth (RENDER_API_KEY, RENDER_OWNER_ID) injectée à l'apply par `infisical run`.
#
# NOTE : l'identifiant exact du plan gratuit ("free" présumé) n'a pas pu être
# confirmé à 100% depuis la doc publique au moment de l'écriture (certaines
# pages listent starter/standard/pro/... sans "free" explicite, alors que
# Render propose bien un plan gratuit pour les web services). Vérifier avec
# `terraform plan` (le provider renvoie la liste des valeurs valides en cas
# d'erreur) avant le premier apply réel, et ajuster var.plan si besoin.

terraform {
  required_providers {
    render = {
      source  = "render-oss/render"
      version = "~> 1.8"
    }
  }
}

resource "render_web_service" "this" {
  name   = var.service_name
  plan   = var.plan
  region = var.region

  runtime_source = {
    native_runtime = {
      runtime       = var.runtime
      repo_url      = var.repo_url
      branch        = var.branch
      build_command = var.build_command
    }
  }

  start_command     = var.start_command
  health_check_path = var.health_check_path
  # custom_domains attend un set d'objets ({ name = "..." }), pas de simples
  # chaînes (vérifié contre le schéma réel du provider).
  custom_domains = [for d in var.domains : { name = d }]

  # Valeurs sensibles fournies via TF_VAR_env_vars (infisical run), jamais
  # dans terraform.tfvars.
  env_vars = { for k, v in var.env_vars : k => { value = v } }
}
