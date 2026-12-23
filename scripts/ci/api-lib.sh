#!/usr/bin/env bash
# Fonctions communes : démarrer l'API (porte activée) pour les contrôles dynamiques, puis l'arrêter.
# Usage : source scripts/ci/api-lib.sh ; api_up ; ... ; (api_down est appelé à la sortie)
API_PORT="${API_PORT:-3000}"
api_up() {
  root="$(git rev-parse --show-toplevel)"; mkdir -p "$root/reports"
  data="$(mktemp -d)"
  ( cd "$root/apps/api" && ACROM_GATE=ci-gate ACROM_DATA="$data" exec "${PYTHON:-python}" -m uvicorn "${API_APP:-acrom.main:app}" --host 127.0.0.1 --port "$API_PORT" >"$root/reports/api-$$.log" 2>&1 ) &
  API_PID=$!
  trap api_down EXIT
  for _ in $(seq 1 60); do
    curl -fs -H "x-acrom-gate: ci-gate" -H "origin: http://127.0.0.1:$API_PORT" "http://127.0.0.1:$API_PORT/api/health" >/dev/null && return 0
    kill -0 "$API_PID" 2>/dev/null || { cat "$root/reports/api-$$.log"; echo "l'API ne démarre pas" >&2; return 1; }
    sleep 1
  done
  echo "l'API ne répond pas" >&2; return 1
}
api_down() { [[ -n "${API_PID:-}" ]] && kill "$API_PID" 2>/dev/null || true; }
