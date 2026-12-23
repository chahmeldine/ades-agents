#!/usr/bin/env bash
# Analyse dynamique ZAP : scan de l'API à partir de son OpenAPI. Environnement jetable (données vides, porte ci).
# Les règles ignorées et leur raison sont dans scripts/ci/zap-rules.conf ; en ajouter exige une justification.
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
# shellcheck source=/dev/null
. "$root/scripts/ci/api-lib.sh"
api_up
mkdir -p "$root/reports/zap" && chmod 777 "$root/reports/zap"
docker run --rm --network host -v "$root/scripts/ci:/zap/wrk/rules:ro" -v "$root/reports/zap:/zap/wrk/out:rw" ghcr.io/zaproxy/zaproxy:stable \
  zap-api-scan.py -t "http://127.0.0.1:$API_PORT/api/openapi.json" -f openapi -c rules/zap-rules.conf -r out/zap.html -J out/zap.json \
  -z "-config replacer.full_list(0).description=porte -config replacer.full_list(0).enabled=true -config replacer.full_list(0).matchtype=REQ_HEADER -config replacer.full_list(0).matchstring=x-acrom-gate -config replacer.full_list(0).replacement=ci-gate -config replacer.full_list(0).initiators="
