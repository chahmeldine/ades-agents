#!/usr/bin/env bash
# Échoue si un commit de l'agent d'implémentation (Agent-Role: implementation) modifie un fichier de test.
# Seul l'agent de tests (Agent-Role: tests) ou un humain peut toucher aux tests.
root="$(git rev-parse --show-toplevel)"; [ -f "$root/scripts/ci/ci.conf" ] && . "$root/scripts/ci/ci.conf"
set -uo pipefail

TEST_PATHS_REGEX="${TEST_PATHS_REGEX:-^(tests/|e2e/)|\.(test|spec)\.(js|ts|jsx|tsx|mjs)$}"
base_branch="${DEFAULT_BRANCH:-main}"
git fetch --quiet origin "$base_branch" 2>/dev/null || true
base="$(git merge-base "origin/$base_branch" HEAD 2>/dev/null || true)"
[ -n "$base" ] || { echo "base introuvable (origin/$base_branch) : historique complet requis" >&2; exit 2; }

bad=0
for sha in $(git rev-list --no-merges "$base"..HEAD); do
  role="$(git log -1 --format='%(trailers:key=Agent-Role,valueonly)' "$sha" | tr -d '[:space:]')"
  [ "$role" = "implementation" ] || continue
  touched="$(git diff-tree --no-commit-id --name-only -r --root "$sha" | grep -E "$TEST_PATHS_REGEX" || true)"
  if [ -n "$touched" ]; then
    echo "ERREUR $(git rev-parse --short "$sha") : l'agent d'implémentation a modifié des tests :" >&2
    printf '  %s\n' $touched >&2
    bad=$((bad+1))
  fi
done

[ "$bad" -eq 0 ] || exit 1
echo "tests non modifiés par l'agent d'implémentation : ok"
