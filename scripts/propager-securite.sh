#!/usr/bin/env bash
# Propage les contrôles de sécurité (docs/SECURITY-TESTING.md) du repo de base vers un autre projet.
# Usage : scripts/propager-securite.sh <dossier-du-projet> [--apply]
# Sans --apply : simulation (liste ce qui serait copié). Ne modifie JAMAIS le projet sans --apply.
#
# Règles :
#  - Fichiers génériques (scripts, workflow, skill, doc) : copiés, et mis à jour s'ils diffèrent (le repo de base fait foi).
#  - Fichiers propres au projet (security.md, routes.yml, threat-model.json, dependabot.yml, .trivyignore,
#    zap-rules.conf) : créés depuis un gabarit s'ils manquent, jamais écrasés.
#  - Les workflows existants du projet ne sont pas touchés : on ajoute .github/workflows/securite.yml.
#  - Rien n'est commité : le projet garde la main (revue, puis commit).
set -euo pipefail
base="$(cd "$(dirname "$0")/.." && pwd)"
dest="${1:?usage : propager-securite.sh <dossier-du-projet> [--apply]}"; apply=0; [[ "${2:-}" = "--apply" ]] && apply=1
[[ -d "$dest/.git" ]] || { echo "$dest n'est pas un dépôt git" >&2; exit 2; }
dest="$(cd "$dest" && pwd)"
[[ "$dest" != "$base" ]] || { echo "la destination est le repo de base" >&2; exit 2; }
cd "$dest"; [[ -z "$(git status --porcelain)" ]] || echo "attention : le projet a des modifications non commitées (rien n'est écrasé sans que vous le voyiez avec git diff)"

n_new=0; n_upd=0; n_keep=0
put() { # put <source> <destination relative> <always|once>
  local src="$base/$1" dst="$dest/$2" mode="$3"
  [[ -f "$src" ]] || { echo "source absente : $1" >&2; exit 2; }
  if [[ ! -e "$dst" ]]; then
    echo "  + $2"; n_new=$((n_new+1))
    if [[ $apply = 1 ]]; then mkdir -p "$(dirname "$dst")"; cp "$src" "$dst"; fi
  elif [[ "$mode" = always ]] && ! cmp -s "$src" "$dst"; then
    echo "  ~ $2 (mis à jour)"; n_upd=$((n_upd+1))
    if [[ $apply = 1 ]]; then cp "$src" "$dst"; fi
  else n_keep=$((n_keep+1)); fi
}

echo "Projet : $dest  ($([[ $apply = 1 ]] && echo APPLIQUÉ || echo simulation))"
for f in api-lib.sh rsc.sh gen-bruno.py check-security.mjs k6.sh k6-smoke.js zap.sh resilience.sh trivy.sh step.sh; do
  # step.sh existe déjà dans les projets dérivés du template : on ne le remplace pas s'il est là.
  put "scripts/ci/$f" "scripts/ci/$f" "$([[ $f = step.sh ]] && echo once || echo always)"
done
put scripts/ci/zap-rules.conf scripts/ci/zap-rules.conf once
put .github/workflows/securite.yml .github/workflows/securite.yml always
put docs/SECURITY-TESTING.md docs/SECURITY-TESTING.md always
for f in SKILL.md templates/security.template.md templates/routes.template.yml templates/threat-model.template.json; do
  put "skills/security-tests/$f" "skills/security-tests/$f" always
done
put .github/dependabot.yml .github/dependabot.yml once
put .trivyignore .trivyignore once
# Gabarits propres au projet : à remplir (ils échouent volontairement tant que les preuves n'existent pas).
put skills/security-tests/templates/security.template.md app-manifest/security.md once
put skills/security-tests/templates/threat-model.template.json docs/security/threat-model.json once
if [[ -d apps/api ]]; then put skills/security-tests/templates/routes.template.yml apps/api/routes.yml once; fi

if [[ $apply = 1 ]]; then chmod +x scripts/ci/*.sh scripts/ci/*.py 2>/dev/null || true; fi
echo "Résumé : $n_new nouveaux, $n_upd mis à jour, $n_keep inchangés ou conservés"
cat <<'MSG'

À faire dans le projet (rien ne passe tout seul) :
  1. app-manifest/security.md : remplacer les exigences du gabarit par celles du projet, chacune avec sa preuve réelle.
  2. apps/api/routes.yml : classer les routes du projet. Puis : python scripts/ci/gen-bruno.py  (génère api-tests/).
  3. docs/security/threat-model.json : décrire les menaces du projet.
  4. .github/dependabot.yml : ajuster les dossiers (copié tel quel s'il n'existait pas).
  5. Protection de branche : exiger « gate-securite » (workflow securite) en plus de la CI existante.
  6. Lancer : node scripts/ci/check-security.mjs  — doit être vert avant de pousser.
MSG
