variable "service_name" {
  description = "Nom du service Render."
  type        = string
}

variable "plan" {
  description = "Plan Render. Le tier gratuit permanent existe pour les web services ; son identifiant exact (\"free\" présumé ici) est à confirmer contre le provider installé avant le premier apply (voir NOTE dans main.tf)."
  type        = string
  default     = "free"
}

variable "region" {
  description = "Région Render : frankfurt | ohio | oregon | singapore | virginia."
  type        = string
  default     = "frankfurt"
}

variable "runtime" {
  description = "Runtime natif Render : node | python | ruby | go | rust | elixir."
  type        = string
  default     = "node"
}

variable "repo_url" {
  description = "URL du repo GitHub à builder."
  type        = string
}

variable "branch" {
  type    = string
  default = "main"
}

variable "build_command" {
  type    = string
  default = "npm install"
}

variable "start_command" {
  type    = string
  default = "npm start"
}

variable "health_check_path" {
  description = "Endpoint de health check pour les déploiements zero-downtime."
  type        = string
  default     = null
}

variable "domains" {
  description = "Domaines custom à attacher au service."
  type        = set(string)
  default     = []
}

variable "env_vars" {
  description = "Env vars du service. Valeurs sensibles fournies via TF_VAR_env_vars (infisical run), jamais dans terraform.tfvars."
  type        = map(string)
  default     = {}
  sensitive   = true
}
