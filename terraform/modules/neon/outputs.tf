output "project_id" {
  value = neon_project.this.id
}

# Construite nous-mêmes : neon_database n'expose pas de connection string
# toute faite (vérifié contre le schéma réel du provider). Secret par nature
# (contient user+password) — marqué sensitive et destiné à être écrit
# directement dans Infisical par l'environnement appelant (resource
# "infisical_secret"), jamais affiché en clair dans un plan/apply log.
output "connection_uri" {
  value     = "postgresql://${neon_role.app.name}:${neon_role.app.password}@${neon_endpoint.this.host}/${neon_database.app.name}?sslmode=require"
  sensitive = true
}
