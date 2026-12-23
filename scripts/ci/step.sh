#!/usr/bin/env bash
# Exécute une commande, mesure sa durée, et historise le résultat (succès comme échec).
# Usage : scripts/ci/step.sh <nom-etape> <commande...>
# Fonctionne sur GitLab CI, GitHub Actions et en local (pre-commit).
# Toujours : une ligne dans reports/steps.log. Si RUNS_DB_URL est défini et que psql existe :
# une ligne dans la table runs (voir scripts/ci/runs.sql).
# Mode : CI_STRICT=1 (défaut) -> un échec est bloquant. CI_STRICT=0 (observation) -> le statut réel est
# enregistré mais le code de sortie est 0. STEP_STRICT=1 force le blocage pour une étape (gitleaks).
set -uo pipefail

root="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
# shellcheck source=/dev/null
[ -f "$root/scripts/ci/ci.conf" ] && . "$root/scripts/ci/ci.conf"
strict="${STEP_STRICT:-${CI_STRICT:-1}}"

step="${1:?nom de l etape manquant}"; shift
[ "$#" -gt 0 ] || { echo "commande manquante" >&2; exit 2; }

mkdir -p "$root/reports"
SECONDS=0
"$@"
code=$?
status=$([ "$code" -eq 0 ] && echo green || echo red)

if [ -n "${GITLAB_CI:-}" ]; then
  platform=gitlab; pipeline="${CI_PIPELINE_ID:-}"; job="${CI_JOB_NAME:-}"; ref="${CI_COMMIT_REF_NAME:-}"
elif [ -n "${GITHUB_ACTIONS:-}" ]; then
  platform=github; pipeline="${GITHUB_RUN_ID:-}"; job="${GITHUB_JOB:-}"; ref="${GITHUB_REF_NAME:-}"
else
  platform=local; pipeline=""; job=""; ref="$(git rev-parse --abbrev-ref HEAD 2>/dev/null || echo unknown)"
fi
sha="$(git rev-parse HEAD 2>/dev/null || echo none)"

# Trailers du dernier commit (Req, Task-Id, Agent-Role, Model, Attempt)
trailer() { git log -1 --format="%(trailers:key=$1,valueonly,separator=%x2C)" 2>/dev/null | tr -d '\n' || true; }
req="$(trailer Req)"; task="$(trailer Task-Id)"; role="$(trailer Agent-Role)"
model="$(trailer Model)"; attempt="$(trailer Attempt)"

echo "$(date -u +%FT%TZ) step=$step status=$status exit=$code duration_s=$SECONDS sha=$sha strict=$strict" >> "$root/reports/steps.log"

if [ -n "${RUNS_DB_URL:-}" ] && command -v psql >/dev/null 2>&1; then
  psql "$RUNS_DB_URL" -q -v ON_ERROR_STOP=1 \
    -v platform="$platform" -v pipeline="$pipeline" -v job="$job" -v step="$step" \
    -v sha="$sha" -v ref="$ref" -v status="$status" -v exit_code="$code" -v duration_s="$SECONDS" \
    -v task="$task" -v req="$req" -v role="$role" -v model="$model" -v attempt="$attempt" \
    -f - <<'SQL' || echo "avertissement : run non enregistré en base" >&2
INSERT INTO runs (platform, pipeline_id, job, step, sha, ref, status, exit_code, duration_s,
                  task_id, req_id, agent_role, model, attempt)
VALUES (:'platform', NULLIF(:'pipeline',''), NULLIF(:'job',''), :'step', :'sha', :'ref', :'status',
        :'exit_code'::int, :'duration_s'::int,
        NULLIF(:'task',''), NULLIF(:'req',''), NULLIF(:'role',''), NULLIF(:'model',''),
        NULLIF(:'attempt','')::int);
SQL
fi

if [ "$code" -ne 0 ] && [ "$strict" != "1" ]; then
  echo "[ci] étape '$step' en échec (code $code) — mode observation (CI_STRICT=0) : non bloquant, historisé." >&2
  exit 0
fi
exit "$code"
