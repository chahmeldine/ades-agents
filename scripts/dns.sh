#!/usr/bin/env bash
# dns.sh — DNS en CLI pour les zones laissées chez o2switch (sous-domaines uniquement).
# Le jeton cPanel est injecté par Infisical (dossier /_dns), jamais affiché.
# Usage : bash scripts/dns.sh list   --domain exemple.com
#         bash scripts/dns.sh upsert --domain exemple.com --type CNAME --name app --value cname.vercel-dns.com [--apply]
#         bash scripts/dns.sh delete --domain exemple.com --type CNAME --name app [--apply]
# Sans --apply : simulation.

set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v infisical >/dev/null 2>&1; then
  echo "❌  CLI 'infisical' introuvable. Installer : https://infisical.com/docs/cli/overview"
  exit 1
fi
if [ -z "${INFISICAL_PROJECT_ID:-}" ]; then
  echo "❌  INFISICAL_PROJECT_ID manquant dans l'environnement."
  exit 1
fi

exec infisical run --projectId="$INFISICAL_PROJECT_ID" --env="${INFISICAL_ENV:-prod}" --path=/_dns -- \
  node scripts/dns/dns.mjs "$@"
