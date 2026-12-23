variable "zone_name" {
  description = "Nom de domaine déjà ajouté à Cloudflare (ex: \"mon-app.com\")."
  type        = string
}

variable "records" {
  description = "Enregistrements DNS proxiés à créer, clé = sous-domaine (\"@\" pour la racine)."
  type = map(object({
    type    = string # "A" | "CNAME" | ...
    content = string # IP ou cible CNAME (ex: cname.vercel-dns.com)
  }))
  default = {}
}

variable "cache_rules" {
  description = "Règles du ruleset de cache (phase http_request_cache_settings). Vide = pas de ruleset créé."
  type        = list(any)
  default     = []
}
