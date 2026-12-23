#!/usr/bin/env bash
# 4×4 RSC : démarre l'API avec la porte activée, joue la collection Bruno api-tests/, arrête l'API.
# La collection doit être à jour avec l'OpenAPI et routes.yml (sinon : scripts/ci/gen-bruno.py).
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
"${PYTHON:-python}" "$root/scripts/ci/gen-bruno.py" --check
# shellcheck source=/dev/null
. "$root/scripts/ci/api-lib.sh"
api_up
cd "$root/api-tests"
# Version exacte + nouvelles tentatives : un paquet publié à l'instant peut renvoyer 404 quelques minutes (incident du 18 déc.).
npm_config_fetch_retries=5 npm_config_fetch_retry_mintimeout=5000 npx --yes @usebruno/cli@2.15.1 run . -r --env ci --reporter-junit "$root/reports/junit-rsc.xml"
