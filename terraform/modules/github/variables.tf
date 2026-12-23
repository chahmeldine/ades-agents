variable "repo_name" {
  description = "Nom du repo (sans le owner)."
  type        = string
}

variable "description" {
  type    = string
  default = ""
}

variable "visibility" {
  description = "public | private | internal."
  type        = string
  default     = "private"
}
