#!/usr/bin/env bash
# Trivy : dépendances, configurations d'infrastructure (Terraform, Docker) et images.
# Usage : scripts/ci/trivy.sh fs | scripts/ci/trivy.sh image <nom:tag>
# Seuil : HIGH et CRITICAL avec correctif disponible. Les exceptions vont dans .trivyignore, avec leur raison.
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
mkdir -p "$root/reports"
common=(--severity HIGH,CRITICAL --exit-code 1 --no-progress --ignorefile /src/.trivyignore)
case "${1:?fs|image}" in
  fs) docker run --rm -v "$root:/src" -w /src aquasec/trivy:0.58.1 fs --scanners vuln,misconfig,secret "${common[@]}" --ignore-unfixed \
        --skip-dirs node_modules,.venv,reports,api-tests,mcp-servers/secrets-sync/node_modules . ;;
  image) docker run --rm -v /var/run/docker.sock:/var/run/docker.sock -v "$root:/src" aquasec/trivy:0.58.1 image "${common[@]}" --ignore-unfixed "${2:?image}" ;;
  *) echo "usage : trivy.sh fs | image <nom:tag>" >&2; exit 2 ;;
esac
