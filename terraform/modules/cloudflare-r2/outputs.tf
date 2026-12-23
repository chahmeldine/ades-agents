output "bucket_name" {
  value = cloudflare_r2_bucket.this.name
}

output "s3_endpoint" {
  description = "Endpoint S3-compatible du compte (pas un secret — l'access key/secret le sont, eux, gérés hors Terraform via Infisical)."
  value       = "https://${var.account_id}.r2.cloudflarestorage.com"
}
