variable "project_name" {
  description = "Nom du projet Vercel."
  type        = string
}

variable "framework" {
  description = "Framework détecté par Vercel (nuxtjs pour ce template)."
  type        = string
  default     = "nuxtjs"
}

variable "team_id" {
  description = "ID de la team Vercel (optionnel, sinon compte personnel)."
  type        = string
  default     = null
}

variable "git_repository" {
  description = "Repo GitHub à lier au format \"owner/repo\" (optionnel)."
  type        = string
  default     = null
}

variable "domains" {
  description = "Domaines custom à attacher au projet."
  type        = list(string)
  default     = []
}

variable "env_vars" {
  description = <<-EOT
    Variables d'environnement Vercel. Les valeurs sensibles doivent être
    fournies via TF_VAR_env_vars (injecté par `infisical run`), jamais
    codées dans terraform.tfvars.
  EOT
  type = map(object({
    value     = string
    targets   = list(string) # ex: ["production"], ["preview", "development"]
    sensitive = bool
  }))
  default   = {}
  sensitive = true
}
