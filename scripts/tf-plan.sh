#!/usr/bin/env bash
# tf-plan.sh — lance `terraform plan` pour un environnement, secrets injectés
# par Infisical. Usage : bash scripts/tf-plan.sh <environment> [infisical-env]

set -euo pipefail

ENV_NAME="${1:-}"
INFISICAL_ENVIRONMENT="${2:-prod}"

if [ -z "$ENV_NAME" ]; then
  echo "❌  Usage : bash scripts/tf-plan.sh <environment> [infisical-env]"
  echo "    Exemple : bash scripts/tf-plan.sh mon-projet prod"
  exit 1
fi

ENV_DIR="terraform/environments/$ENV_NAME"
if [ ! -d "$ENV_DIR" ]; then
  echo "❌  $ENV_DIR introuvable. Copier terraform/environments/_example d'abord."
  exit 1
fi

if ! command -v terraform >/dev/null 2>&1; then
  echo "❌  'terraform' introuvable dans le PATH."
  exit 1
fi

if ! command -v infisical >/dev/null 2>&1; then
  echo "❌  CLI 'infisical' introuvable. Installer : https://infisical.com/docs/cli/overview"
  exit 1
fi

if [ -z "${INFISICAL_PROJECT_ID:-}" ]; then
  echo "❌  INFISICAL_PROJECT_ID manquant dans l'environnement."
  exit 1
fi

echo "▶  terraform plan ($ENV_DIR, env infisical=$INFISICAL_ENVIRONMENT)..."
infisical run --projectId="$INFISICAL_PROJECT_ID" --env="$INFISICAL_ENVIRONMENT" -- \
  terraform -chdir="$ENV_DIR" plan

echo "✅  Plan terminé — vérifier le diff ci-dessus avant tf-apply.sh."
