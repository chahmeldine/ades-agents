#!/usr/bin/env bash
# Commit et pousse docs/STATUS.md depuis le CI, sans relancer de pipeline ([skip ci]).
# GitLab : nécessite la variable masquée CI_PUSH_TOKEN (jeton de projet avec write_repository).
# GitHub : le GITHUB_TOKEN du checkout suffit (permissions: contents: write sur ce job).
set -euo pipefail

git config user.name "ci-bot"
git config user.email "ci-bot@users.noreply.invalid"

if [ -n "${GITLAB_CI:-}" ]; then
  : "${CI_PUSH_TOKEN:?variable CI_PUSH_TOKEN manquante}"
  git remote set-url origin "https://oauth2:${CI_PUSH_TOKEN}@${CI_SERVER_HOST}/${CI_PROJECT_PATH}.git"
  branch="${CI_COMMIT_BRANCH}"
else
  branch="${GITHUB_REF_NAME}"
fi

git add docs/STATUS.md
if git diff --cached --quiet; then
  echo "docs/STATUS.md inchangé : rien à committer"
  exit 0
fi
git commit -q -m "docs(status): met à jour le statut des exigences [skip ci]"
git push origin "HEAD:${branch}"
