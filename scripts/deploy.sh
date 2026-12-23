#!/usr/bin/env bash
# deploy.sh — orchestrateur "un clic" pour un environnement :
#   tf-init → tf-plan (relecture humaine) → tf-apply → push secrets Railway
#   si besoin (Railway n'est pas géré par Terraform ; Vercel/Render reçoivent
#   déjà leurs env vars directement via l'apply).
#
# Usage : bash scripts/deploy.sh <environment> [infisical-env] [railway-service]
#   <environment>     dossier sous terraform/environments/ (ex: mon-projet)
#   [infisical-env]   env Infisical à utiliser (défaut: prod)
#   [railway-service] nom du service Railway — requis seulement si
#                      backend_provider = "railway" dans ce environnement
#                      (le service doit déjà exister, créé via le MCP railway)

set -euo pipefail

ENV_NAME="${1:-}"
INFISICAL_ENVIRONMENT="${2:-prod}"
RAILWAY_SERVICE="${3:-}"

if [ -z "$ENV_NAME" ]; then
  echo "❌  Usage : bash scripts/deploy.sh <environment> [infisical-env] [railway-service]"
  echo "    Exemple : bash scripts/deploy.sh mon-projet prod"
  exit 1
fi

ENV_DIR="terraform/environments/$ENV_NAME"
if [ ! -d "$ENV_DIR" ]; then
  echo "❌  $ENV_DIR introuvable. Copier terraform/environments/_example d'abord :"
  echo "    cp -r terraform/environments/_example $ENV_DIR"
  exit 1
fi

for bin in terraform infisical; do
  if ! command -v "$bin" >/dev/null 2>&1; then
    echo "❌  '$bin' introuvable dans le PATH."
    exit 1
  fi
done

if [ -z "${INFISICAL_PROJECT_ID:-}" ]; then
  echo "❌  INFISICAL_PROJECT_ID manquant dans l'environnement."
  exit 1
fi

run_tf() {
  infisical run --projectId="$INFISICAL_PROJECT_ID" --env="$INFISICAL_ENVIRONMENT" -- \
    terraform -chdir="$ENV_DIR" "$@"
}

echo "▶  1/4 — terraform init ($ENV_DIR)"
run_tf init

echo ""
echo "▶  2/4 — terraform plan (relire le diff avant de continuer)"
run_tf plan

echo ""
read -r -p "Le plan ci-dessus te va ? Lancer l'apply ? [y/N] " confirm
if [ "$confirm" != "y" ] && [ "$confirm" != "Y" ]; then
  echo "Annulé après le plan."
  exit 0
fi

echo ""
echo "▶  3/4 — terraform apply (infra + env vars Vercel/Render en un coup)"
run_tf apply -auto-approve

BACKEND_PROVIDER="$(run_tf output -raw backend_provider 2>/dev/null || echo "render")"

echo ""
echo "▶  4/4 — secrets backend (backend_provider=$BACKEND_PROVIDER)"
if [ "$BACKEND_PROVIDER" = "railway" ]; then
  if [ -z "$RAILWAY_SERVICE" ]; then
    echo "❌  backend_provider=railway mais aucun [railway-service] fourni."
    echo "    Usage : bash scripts/deploy.sh $ENV_NAME $INFISICAL_ENVIRONMENT <railway-service>"
    exit 1
  fi
  echo "    Railway n'est pas géré par Terraform → push des secrets via secrets-sync..."
  infisical run --projectId="$INFISICAL_PROJECT_ID" --env="$INFISICAL_ENVIRONMENT" -- \
    node mcp-servers/secrets-sync/build/cli.js push-to-provider \
      --provider railway --target "$RAILWAY_SERVICE" --path "/$ENV_NAME"
else
  echo "    Render : env vars déjà poussées par l'apply (rien à faire ici)."
fi

echo ""
echo "✅  Déploiement terminé."
echo ""
echo "Résumé :"
run_tf output
