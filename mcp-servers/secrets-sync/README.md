# secrets-sync-mcp

Serveur MCP qui lit les secrets du coffre-fort et les pousse vers les
providers. Deux tools : `decryptSecrets` et `pushToProvider`.

Deux backends possibles, choisis via `SECRETS_BACKEND` — même interface de
tools des deux côtés, aucun autre MCP n'a besoin de savoir lequel est actif :

| Backend | Valeur | Quand l'utiliser |
|---|---|---|
| SOPS + age | `sops` (défaut) | historique du projet, 100% local/versionné, zéro compte tiers |
| Infisical | `infisical` | coffre en ligne, UI + audit, gratuit pour démarrer, migrable en self-host plus tard |

## 1. Installer

```bash
cd mcp-servers/secrets-sync
npm install
npm run build
```

## 2a. Backend SOPS + age (historique)

1. Générer une clé age (une fois par machine) :
   `age-keygen -o ~/.config/sops/age/keys.txt`
2. Ajouter la clé publique dans `.sops.yaml` à la racine du repo.
3. Créer `secrets/secrets.enc.yaml` depuis `secrets/secrets.enc.yaml.example`
   puis `sops --encrypt --in-place secrets/secrets.enc.yaml`.

## 2b. Backend Infisical (recommandé pour démarrer)

1. Créer un compte gratuit sur [infisical.com](https://infisical.com) et un
   projet.
2. Créer une **machine identity** (Universal Auth) et lui donner accès au
   projet/environnement à utiliser — jamais un token de compte personnel.
3. Renseigner ces variables (injectées par votre gestionnaire de secrets
   local — 1Password, `infisical run`, secret CI... jamais en dur) :

| Variable | Contenu |
|---|---|
| `SECRETS_BACKEND` | `infisical` |
| `INFISICAL_CLIENT_ID` | client ID de la machine identity |
| `INFISICAL_CLIENT_SECRET` | client secret de la machine identity |
| `INFISICAL_PROJECT_ID` | ID du projet Infisical |
| `INFISICAL_ENV` | `dev` / `staging` / `prod` (défaut `dev`) |
| `INFISICAL_SITE_URL` | défaut `https://app.infisical.com` (cloud) — mettre `https://eu.infisical.com` si ton compte est spécifiquement en région EU. Pointera vers l'instance self-hosted après migration (voir `docs/secrets-migration.md`), sans autre changement de code |
| `INFISICAL_SECRET_PATH` | dossier à lire (défaut `/`). Un seul projet Infisical peut être partagé entre plusieurs apps : chaque app a son dossier (`/mon-app`), créé automatiquement par `infisical_secret_folder` dans `terraform/environments/mon-app` — mettre `INFISICAL_SECRET_PATH=/mon-app` pour cibler ses secrets. Les tokens de compte (Cloudflare/Vercel/Neon/Render/GitHub) restent à la racine (`/`), partagés entre toutes les apps. |

## 3. Déclarer dans ton outil MCP

```json
{
  "mcpServers": {
    "secrets-sync": {
      "command": "node",
      "args": ["./mcp-servers/secrets-sync/build/index.js"],
      "env": {
        "SECRETS_BACKEND": "infisical",
        "INFISICAL_CLIENT_ID": "...",
        "INFISICAL_CLIENT_SECRET": "...",
        "INFISICAL_PROJECT_ID": "..."
      }
    }
  }
}
```

## 4. Utilisation

- `decryptSecrets({ listKeysOnly: true })` (défaut) → liste les clés
  présentes, jamais les valeurs.
- `pushToProvider({ provider: "vercel", target: "team/mon-projet", prefix: "NUXT_PUBLIC_" })`
  → pousse les secrets filtrés par préfixe vers Vercel (env vars production).
  `provider: "railway"` idem via `railway variables set`. `supabase`/`github`/
  `neon` sont acceptés par le schéma mais n'ont pas d'action native aujourd'hui
  (ces providers n'ont pas de notion d'« env var applicative » à pousser —
  leurs secrets générés par Terraform sont écrits directement dans Infisical,
  puis propagés vers l'app via `pushToProvider` en ciblant vercel/railway).

### Identifiants pour l'humain : `createCredential` (optionnel, Bitwarden)

Quand l'agent provisionne un service qui a un login (admin d'un outil
auto-hébergé, compte de service…), il appelle :

```
createCredential({ service: "grafana-admin", username: "admin", url: "https://grafana.exemple.com/login" })
```

L'outil génère un mot de passe (CSPRNG, 32 car. par défaut), écrit
`GRAFANA_ADMIN_USERNAME` / `GRAFANA_ADMIN_PASSWORD` dans Infisical
(`INFISICAL_SECRET_PATH`) **et** une entrée `<projet>/grafana-admin` dans une
collection Bitwarden partagée avec ton compte → autofill navigateur, sans
copier-coller. Il ne renvoie **jamais** le mot de passe : seulement les noms de
clés, l'id de l'entrée et le nom de la collection.

Pour utiliser le mot de passe dans une commande sans le voir :

```bash
infisical run --path=/mon-projet -- ./provision-grafana.sh   # lit $GRAFANA_ADMIN_PASSWORD
```

Garanties (couvertes par `npm test`) : mot de passe absent des arguments, de
l'environnement du CLI `bw`, du résultat et des erreurs ; en cas d'échec
Bitwarden les clés Infisical de l'appel sont annulées (ou restaurées avec
`overwrite`) ; refus d'écraser sans `overwrite: true` ; `dryRun` n'écrit rien.
Limite : `overwrite` ne supprime pas l'ancienne entrée Bitwarden.

`checkVaultAccess()` renvoie des booléens (Infisical lecture/écriture, identifiants
du bot présents, login Bitwarden, collection atteignable) — à utiliser avant de
conclure qu'un accès manque.

Variables (toutes optionnelles — sans les deux premières, rien ne change) :

| Variable | Rôle |
|---|---|
| `BITWARDEN_ORGANIZATION_ID` | UUID de l'organisation (pas un secret) |
| `BITWARDEN_COLLECTION_ID` | UUID de la collection où le bot écrit (pas un secret) |
| `BITWARDEN_SERVER_URL` | défaut `https://vault.bitwarden.com` (EU ou Vaultwarden possibles) |
| `BITWARDEN_CREDS_PATH` | dossier Infisical du compte bot, défaut `/_bitwarden-bot` |
| `BITWARDEN_CLI_PATH` | binaire `bw`, défaut `bw` |

Le compte bot (`BW_CLIENTID`, `BW_CLIENTSECRET`, `BW_PASSWORD`) vit dans
Infisical, dossier `BITWARDEN_CREDS_PATH`. Mise en place unique :
`docs/bitwarden-setup.md`. Tests : `npm test`.

## Terraform

Les modules `terraform/` (Vercel, Cloudflare R2/CDN, Neon, Render) authentifient
leurs providers via `infisical run` plutôt que via ce MCP, et Vercel/Render
reçoivent déjà leurs env vars directement par `terraform apply` (resources
`vercel_project_environment_variable` / `render_web_service.env_vars`) — voir
`terraform/README.md`. `pushToProvider` reste utile pour **Railway**
(non géré par Terraform) et pour toute mise à jour ponctuelle de secrets sans
relancer un apply complet.

### CLI (utilisé par scripts/deploy.sh)

En plus des tools MCP (pour Claude), un point d'entrée CLI existe pour les
scripts bash — même logique, pas de duplication :

```bash
npm run build
node build/cli.js push-to-provider --provider railway --target mon-service [--prefix X] [--dry-run]
```

## Sécurité

- `decryptSecrets` ne renvoie les valeurs que si `listKeysOnly: false` est
  explicitement demandé — à éviter sauf besoin réel, conformément au principe
  CLAUDE.md « secrets = références ».
- Les credentials Infisical (client id/secret) sont eux-mêmes des secrets de
  bootstrap : à stocker dans votre gestionnaire de mots de passe, jamais commités.
