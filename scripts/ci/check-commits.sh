#!/usr/bin/env bash
# Vérifie le format des messages de commit (Conventional Commits) et les trailers des commits d'agent.
# Deux modes :
#   check-commits.sh --message <fichier>   (hook commit-msg, un seul message)
#   check-commits.sh                       (CI : tous les commits entre la branche par défaut et HEAD)
set -uo pipefail

TYPES='feat|fix|test|docs|refactor|chore|ci|build|perf|style|revert'
SUBJECT_RE="^(${TYPES})(\([a-z0-9_-]+\))?!?: .{1,100}$"
ROLES='tests|implementation|review'
errors=0

validate() { # $1 = libellé, lecture du message sur stdin
  local label="$1" msg subject trailers
  msg="$(cat)"
  subject="$(printf '%s\n' "$msg" | head -n1)"
  case "$subject" in Merge*|Revert\ \"*) return 0 ;; esac
  if ! printf '%s' "$subject" | grep -Eq "$SUBJECT_RE"; then
    echo "ERREUR $label : sujet invalide : « $subject »" >&2
    echo "         attendu : type(portée): description  (types : ${TYPES//|/, })" >&2
    errors=$((errors+1)); return 0
  fi
  trailers="$(printf '%s\n' "$msg" | git interpret-trailers --parse)"
  if printf '%s\n' "$trailers" | grep -q '^Agent-Role:'; then
    local role; role="$(printf '%s\n' "$trailers" | sed -n 's/^Agent-Role: *//p' | head -n1)"
    if ! printf '%s' "$role" | grep -Eq "^(${ROLES})$"; then
      echo "ERREUR $label : Agent-Role « $role » invalide (attendu : ${ROLES//|/, })" >&2; errors=$((errors+1))
    fi
    for k in Req Task-Id Model Attempt; do
      printf '%s\n' "$trailers" | grep -q "^${k}:" || { echo "ERREUR $label : trailer manquant : $k" >&2; errors=$((errors+1)); }
    done
  fi
}

if [ "${1:-}" = "--message" ]; then
  validate "message" < "${2:?fichier de message manquant}"
else
  base_branch="${DEFAULT_BRANCH:-main}"
  git fetch --quiet origin "$base_branch" 2>/dev/null || true
  base="$(git merge-base "origin/$base_branch" HEAD 2>/dev/null || true)"
  [ -n "$base" ] || { echo "base introuvable (origin/$base_branch) : historique complet requis" >&2; exit 2; }
  for sha in $(git rev-list --no-merges "$base"..HEAD); do
    # here-string : validate s'exécute dans le shell courant, donc le compteur d'erreurs est conservé
    validate "$(git rev-parse --short "$sha")" <<< "$(git log -1 --format=%B "$sha")"
  done
fi

[ "$errors" -eq 0 ] || { echo "$errors erreur(s) de format de commit" >&2; exit 1; }
echo "format des commits : ok"
