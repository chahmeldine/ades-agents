variable "project_name" {
  description = "Nom du projet Neon."
  type        = string
}

variable "region_id" {
  description = "Région Neon (ex: \"aws-eu-central-1\")."
  type        = string
  default     = "aws-eu-central-1"
}

variable "pg_version" {
  description = "Version majeure de Postgres."
  type        = number
  default     = 16
}

variable "role_name" {
  description = "Nom du rôle applicatif propriétaire de la base."
  type        = string
  default     = "app_owner"
}

variable "database_name" {
  description = "Nom de la base applicative."
  type        = string
  default     = "app"
}
