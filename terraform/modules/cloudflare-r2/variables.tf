variable "account_id" {
  description = "ID du compte Cloudflare."
  type        = string
}

variable "bucket_name" {
  description = "Nom du bucket R2 (doit être unique dans le compte)."
  type        = string
}

variable "location" {
  description = "Zone de résidence des données (ex: \"apac\", \"wnam\", \"eeur\" — voir doc Cloudflare R2 pour les valeurs valides)."
  type        = string
  default     = null
}

variable "storage_class" {
  description = "Classe de stockage par défaut pour les objets uploadés."
  type        = string
  default     = "Standard"
}
