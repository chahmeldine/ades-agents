output "project_id" {
  value = vercel_project.this.id
}

output "default_url" {
  description = "URL par défaut *.vercel.app (les domaines custom sont dans var.domains)."
  value       = "https://${var.project_name}.vercel.app"
}
