# Module Cloudflare CDN — DNS + cache pour un domaine déjà rattaché à
# Cloudflare (l'ajout de zone + changement de nameservers chez le registrar
# reste une étape manuelle unique, faite une fois par domaine).
# Provider officiel : https://registry.terraform.io/providers/cloudflare/cloudflare
#
# NOTE : à vérifier contre la version pinnée avant le premier apply — le
# provider Cloudflare a renommé plusieurs ressources entre versions majeures
# (ex: cloudflare_record → cloudflare_dns_record en v5). Les noms ci-dessous
# correspondent au schéma le plus récent connu au moment de l'écriture.

terraform {
  required_providers {
    cloudflare = {
      source  = "cloudflare/cloudflare"
      version = "~> 5.0"
    }
  }
}

data "cloudflare_zone" "this" {
  filter = {
    name = var.zone_name
  }
}

# Un enregistrement DNS proxié par record (ex: "@"  → Vercel, "api" → Railway).
resource "cloudflare_dns_record" "this" {
  for_each = var.records
  zone_id  = data.cloudflare_zone.this.zone_id
  name     = each.key
  type     = each.value.type
  content  = each.value.content
  proxied  = true
  ttl      = 1 # "auto" quand proxied = true
}

# Règles de cache — laissé volontairement simple (v1) : à étendre par projet
# si besoin de règles plus fines (bypass sur /api, cache agressif sur /assets...).
resource "cloudflare_ruleset" "cache" {
  count   = length(var.cache_rules) > 0 ? 1 : 0
  zone_id = data.cloudflare_zone.this.zone_id
  name    = "${var.zone_name}-cache-rules"
  kind    = "zone"
  phase   = "http_request_cache_settings"

  rules = var.cache_rules
}
