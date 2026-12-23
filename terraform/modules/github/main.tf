# Module GitHub — crée le repo d'un nouveau projet. Les secrets GitHub
# Actions restent poussés par le MCP `github` existant (tool `setSecret`),
# pas dupliqués ici, pour n'avoir qu'un seul chemin d'écriture des secrets.
# Provider officiel : https://registry.terraform.io/providers/integrations/github
# Auth (GITHUB_TOKEN) injectée à l'apply par `infisical run`.

terraform {
  required_providers {
    github = {
      source  = "integrations/github"
      version = "~> 6.0"
    }
  }
}

resource "github_repository" "this" {
  name        = var.repo_name
  description = var.description
  visibility  = var.visibility
  auto_init   = true # premier commit (README) nécessaire pour que Vercel/Render aient une branche à suivre

  # Alertes Dependabot sur les dépendances vulnérables (OWASP A03 ; Trivy AVD-GIT-0003).
  vulnerability_alerts = true
}
