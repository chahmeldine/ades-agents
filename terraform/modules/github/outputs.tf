output "full_name" {
  description = "\"owner/repo\" — format attendu par vercel_project.git_repository."
  value       = github_repository.this.full_name
}

output "html_url" {
  description = "URL https du repo — format attendu par render_web_service.runtime_source.repo_url."
  value       = github_repository.this.html_url
}
