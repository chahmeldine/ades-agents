# Exposés pour l'orchestrateur (scripts/deploy.sh) et pour affichage humain
# après un apply — aucune valeur sensible ici (les secrets restent dans
# Infisical, jamais dans un output Terraform en clair).

output "backend_provider" {
  value = var.backend_provider
}

output "db_provider" {
  value = var.db_provider
}

output "repo_url" {
  value = module.repo.html_url
}

output "vercel_url" {
  value = module.web.default_url
}

output "storage_bucket" {
  value = module.storage.bucket_name
}

output "backend_url" {
  description = "URL du backend Render, null si backend_provider = \"railway\" (géré hors Terraform)."
  value       = var.backend_provider == "render" ? try(module.backend[0].default_url, null) : null
}
