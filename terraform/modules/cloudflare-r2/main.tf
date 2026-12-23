# Module Cloudflare R2 — crée un bucket de stockage objet.
# Provider officiel : https://registry.terraform.io/providers/cloudflare/cloudflare
# Auth (CLOUDFLARE_API_TOKEN) injectée à l'apply par `infisical run` — jamais ici.
#
# NOTE : le provider Cloudflare a connu des renommages de ressources entre
# versions majeures (v4 → v5). Vérifier les noms d'attributs exacts contre la
# doc de la version réellement installée (`terraform providers` /
# registry.terraform.io/providers/cloudflare/cloudflare/<version>) avant le
# premier apply réel.

terraform {
  required_providers {
    cloudflare = {
      source  = "cloudflare/cloudflare"
      version = "~> 5.0"
    }
  }
}

resource "cloudflare_r2_bucket" "this" {
  account_id    = var.account_id
  name          = var.bucket_name
  location      = var.location
  storage_class = var.storage_class
}
