#!/usr/bin/env bash
# tf-init.sh — lance `terraform init` pour un environnement, secrets injectés
# par Infisical (auth des providers, jamais stockée sur disque).
# Usage : bash scripts/tf-init.sh <environment> [infisical-env]

set -euo pipefail

ENV_NAME="${1:-}"
INFISICAL_ENVIRONMENT="${2:-prod}"

if [ -z "$ENV_NAME" ]; then
  echo "❌  Usage : bash scripts/tf-init.sh <environment> [infisical-env]"
  echo "    Exemple : bash scripts/tf-init.sh mon-projet prod"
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

echo "▶  terraform init ($ENV_DIR)..."
infisical run --projectId="$INFISICAL_PROJECT_ID" --env="$INFISICAL_ENVIRONMENT" -- \
  terraform -chdir="$ENV_DIR" init

echo "✅  Init terminé."
