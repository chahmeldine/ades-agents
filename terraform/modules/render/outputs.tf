output "service_id" {
  value = render_web_service.this.id
}

output "default_url" {
  description = "URL par défaut *.onrender.com (les domaines custom sont dans var.domains)."
  value       = try(render_web_service.this.url, null)
}
