#!/usr/bin/env bash
# Test de charge k6 contre l'API réelle (voir k6-smoke.js pour les seuils).
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
# shellcheck source=/dev/null
. "$root/scripts/ci/api-lib.sh"
api_up
docker run --rm --network host -v "$root/scripts/ci:/scripts:ro" -e BASE="http://127.0.0.1:$API_PORT" grafana/k6:0.55.0 run /scripts/k6-smoke.js
