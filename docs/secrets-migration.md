# Migration Infisical Cloud → self-host (VPS Hetzner)

Ce document décrit la bascule du backend secrets `infisical` de l'offre cloud
gratuite vers une instance auto-hébergée, quand le besoin s'en fait sentir
(volumétrie, conformité, ou simplement envie de tout garder chez soi).
Rien n'est urgent : tant que le cloud gratuit suffit, ne rien faire.

## Pourquoi ce n'est pas fait par défaut

- Le VPS de référence (2 vCPU / 4 Go RAM / 80 Go disque) tourne déjà N8N,
  **sans reverse proxy en place**. Ajouter Infisical self-hosted nécessite :
  Postgres + Redis + backend + frontend Infisical (Docker Compose officiel),
  soit ~1.5-2 Go de RAM en plus — à surveiller de près sur une machine à 4 Go
  déjà partagée avec N8N.
- Aucun reverse proxy existant devant N8N aujourd'hui : il en faut un pour
  exposer Infisical en HTTPS sur son propre sous-domaine sans conflit de port
  avec N8N.

## Recommandation : Caddy comme reverse proxy

Plus simple que Traefik ou Nginx Proxy Manager pour ce cas (deux services
Docker sur un même hôte) : configuration en quelques lignes de `Caddyfile`,
HTTPS automatique (Let's Encrypt) sans configuration manuelle de certificats.

```caddyfile
# /etc/caddy/Caddyfile (exemple)
n8n.tondomaine.com {
  reverse_proxy localhost:5678
}

secrets.tondomaine.com {
  reverse_proxy localhost:8080
}
```

## Étapes de migration

1. **Avant tout** : vérifier la RAM disponible sur le VPS (`free -h`) avec N8N
   déjà en cours d'exécution. Si marge insuffisante, envisager d'abord un
   upgrade du VPS plutôt que de démarrer Infisical à côté.
2. Installer Caddy sur le VPS (`apt install caddy` ou via Docker), configurer
   le `Caddyfile` ci-dessus (adapter les ports/domaines), pointer le DNS du
   sous-domaine `secrets.tondomaine.com` vers le VPS.
3. Déployer Infisical self-hosted via son
   [Docker Compose officiel](https://infisical.com/docs/self-hosting/deployment-options/docker-compose)
   (backend + Postgres + Redis + frontend), sur un port distinct de N8N
   (ex: `8080`).
4. Exporter les projets/secrets/machine identities depuis Infisical Cloud
   (API ou UI d'export) et les réimporter sur l'instance self-hosted.
5. Créer une nouvelle machine identity sur l'instance self-hosted, avec les
   mêmes accès que celle utilisée en cloud.
6. Mettre à jour uniquement ces variables (partout où `SECRETS_BACKEND=infisical`
   est utilisé — MCP `secrets-sync`, `terraform run` via `infisical run`) :
   - `INFISICAL_SITE_URL` → `https://secrets.tondomaine.com`
   - `INFISICAL_CLIENT_ID` / `INFISICAL_CLIENT_SECRET` → nouvelle machine identity
   - `INFISICAL_PROJECT_ID` → nouvel ID de projet si différent après import
7. Vérifier avec `decryptSecrets({ listKeysOnly: true })` (MCP secrets-sync)
   que les clés attendues remontent bien depuis la nouvelle instance.
8. Une fois validé, révoquer la machine identity et supprimer le projet côté
   Infisical Cloud.

Aucun changement de code n'est nécessaire au-delà de ces variables d'env —
c'est tout l'intérêt d'avoir conçu `SECRETS_BACKEND`/`INFISICAL_SITE_URL`
comme un point de bascule unique dès le départ.
