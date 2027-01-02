#!/usr/bin/env bash
# Lance une phase de vérification pour une application du monorepo.
# Usage : scripts/ci/test-app.sh <app> <phase>     (app : demo|site|backend|web|agents|api ; phase : lint|unit|arch|audit|e2e)
# Les rapports JUnit sont écrits dans <racine>/reports/. À appeler via scripts/ci/step.sh.
set -euo pipefail

app="${1:?app manquante (backend|web)}"; phase="${2:?phase manquante (lint|unit|arch|audit|e2e)}"
root="$(git rev-parse --show-toplevel)"
dir="$root/apps/$app"
[ -d "$dir" ] || { echo "apps/$app introuvable" >&2; exit 2; }
mkdir -p "$root/reports"
cd "$dir"

if [ "$app" = agents ] || [ "$app" = api ]; then # Python : seule la phase unit s'applique
  case "$phase" in
    unit) python -m pytest -q --junitxml="$root/reports/junit-$app.xml" ;;
    *) echo "apps/$app : phase $phase sans objet — ignoré" ;;
  esac
  exit
fi

has_script() { node -e "process.exit(require('./package.json').scripts?.['$1'] ? 0 : 1)"; }

case "$phase" in
  lint)
    if has_script lint; then npm run lint; else echo "apps/$app : pas de script lint — ignoré"; fi ;;
  unit)
    case "$app" in
      backend)
        JEST_JUNIT_OUTPUT_FILE="$root/reports/junit-backend.xml" npx jest --reporters=default --reporters=jest-junit ;;
      web|demo)
        npx vitest run --testTimeout=30000 --reporter=default --reporter=junit --outputFile.junit="$root/reports/junit-$app.xml" ;;
      site)
        node --test --test-reporter=spec --test-reporter-destination=stdout --test-reporter=junit --test-reporter-destination="$root/reports/junit-site.xml" ;;
      *) npm test ;;
    esac ;;
  arch)
    if has_script check:arch; then npm run check:arch; else echo "apps/$app : pas de check:arch — ignoré"; fi ;;
  audit)
    npm audit --audit-level=high ;;
  e2e)
    [ -f playwright.config.ts ] || [ -f playwright.config.js ] || { echo "apps/$app : pas de Playwright — ignoré"; exit 0; }
    PLAYWRIGHT_JUNIT_OUTPUT_FILE="$root/reports/junit-e2e-$app.xml" npx playwright test --reporter=list,junit ;;
  *) echo "phase inconnue : $phase" >&2; exit 2 ;;
esac
