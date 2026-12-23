#!/usr/bin/env bash
# build-tokens.sh
# Génère les tokens web (Nuxt/CSS) + mobile (Flutter/Dart) depuis
# app-manifest/design-tokens.json via Style Dictionary.
#
# Prérequis : node + npx disponibles.
# Usage : bash scripts/build-tokens.sh [--watch]

set -euo pipefail

TOKENS_FILE="app-manifest/design-tokens.json"
CONFIG_FILE="skills/design-system/templates/style-dictionary.config.js"

if [ ! -f "$TOKENS_FILE" ]; then
  echo "❌  $TOKENS_FILE introuvable. Lancer le skill design-system d'abord."
  exit 1
fi

echo "▶  Build tokens depuis $TOKENS_FILE..."

if [ "${1:-}" = "--watch" ]; then
  npx --yes style-dictionary build --config "$CONFIG_FILE" --watch
else
  npx --yes style-dictionary build --config "$CONFIG_FILE"
fi

echo "✅  Tokens générés :"
echo "    web    → apps/web/assets/design/"
echo "    mobile → mobile/lib/theme/"
