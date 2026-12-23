# Backend d'état : bucket Cloudflare R2 (S3-compatible).
# Le bucket "terraform-state" lui-même doit être créé UNE FOIS manuellement
# (dashboard Cloudflare ou wrangler) — chicken-and-egg classique, Terraform ne
# peut pas créer le bucket qui stocke son propre state. Voir terraform/README.md.
#
# Remplacer PROJECT_NAME et ACCOUNT_ID ci-dessous pour chaque environnement copié
# depuis _example/. Les credentials d'accès au bucket (access key/secret R2,
# distincts du compte applicatif) sont stockés dans Infisical sous les noms
# AWS_ACCESS_KEY_ID / AWS_SECRET_ACCESS_KEY (imposés par le backend S3 de
# Terraform — ce sont des creds R2, pas un vrai compte AWS) et injectés par
# `infisical run` — jamais écrits ici.
#
# Limite connue : ce backend S3-compatible sur R2 ne fournit pas de locking
# distribué fiable (pas d'équivalent DynamoDB) — convention : un seul terminal
# applique à la fois tant qu'on est solo (voir terraform/README.md).

terraform {
  backend "s3" {
    bucket = "terraform-state"
    key    = "PROJECT_NAME/terraform.tfstate"
    region = "auto"

    skip_credentials_validation = true
    skip_metadata_api_check     = true
    skip_region_validation      = true
    skip_requesting_account_id  = true
    skip_s3_checksum            = true

    endpoints = {
      s3 = "https://ACCOUNT_ID.r2.cloudflarestorage.com"
    }
  }
}
