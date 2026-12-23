#!/usr/bin/env bash
# setup-hooks.sh — active les git hooks partagés de ce repo (une fois par clone).
# Usage : bash scripts/setup-hooks.sh

set -euo pipefail

git config core.hooksPath .githooks
chmod +x .githooks/pre-commit .githooks/commit-msg scripts/ci/*.sh 2>/dev/null || true

echo "✅  Hooks activés (.githooks/) — le pre-commit scanne les secrets via gitleaks."

if ! command -v gitleaks >/dev/null 2>&1; then
  echo "⚠️  gitleaks n'est pas installé — le hook ne bloquera rien tant que ce n'est pas fait."
  echo "    Installer : scoop install gitleaks"
  echo "    (ou : choco install gitleaks / voir https://github.com/gitleaks/gitleaks#installing)"
fi
