# Module Neon — projet Postgres serverless (remplace Supabase pour la V1).
# Provider communautaire mais actif : https://registry.terraform.io/providers/kislerdm/neon
# Auth (NEON_API_KEY) injectée à l'apply par `infisical run` — jamais ici.

terraform {
  required_providers {
    neon = {
      source  = "kislerdm/neon"
      version = "~> 0.9"
    }
  }
}

resource "neon_project" "this" {
  name       = var.project_name
  region_id  = var.region_id
  pg_version = var.pg_version
}

resource "neon_role" "app" {
  project_id = neon_project.this.id
  branch_id  = neon_project.this.default_branch_id
  name       = var.role_name
}

resource "neon_database" "app" {
  project_id = neon_project.this.id
  branch_id  = neon_project.this.default_branch_id
  name       = var.database_name
  owner_name = neon_role.app.name
}

# neon_database n'expose pas de connection string toute faite — on a besoin
# d'un endpoint pour obtenir un host, puis on construit l'URI nous-mêmes
# (voir outputs.tf) à partir de host + rôle + mot de passe généré + db.
resource "neon_endpoint" "this" {
  project_id = neon_project.this.id
  branch_id  = neon_project.this.default_branch_id
  type       = "read_write"
}
