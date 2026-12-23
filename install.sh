#!/bin/sh
# Installe ou met à jour ADÈS, puis le démarre.
#   curl -fsSL https://ades-agents-docs.vercel.app/install.sh | sh
# Réglages facultatifs : ADES_DIR (dossier, ~/ades), ADES_REPO (dépôt), ACROM_PORT (port, 3000).
set -eu

say() { printf '\033[35mADÈS\033[0m  %s\n' "$*"; }
die() { printf 'ADÈS  %s\n' "$*" >&2; exit 1; }

main() {
  dir="${ADES_DIR:-$HOME/ades}"
  repo="${ADES_REPO:-https://github.com/chahmeldine/ades-agents.git}"
  port="${ACROM_PORT:-3000}"

  command -v git >/dev/null 2>&1 || die "Il manque git : https://git-scm.com/downloads"
  command -v docker >/dev/null 2>&1 || die "Il manque Docker : https://docs.docker.com/get-docker/"
  docker compose version >/dev/null 2>&1 || die "Il manque « docker compose » : mets Docker à jour."
  docker info >/dev/null 2>&1 || die "Docker ne répond pas : démarre-le (et vérifie que ton compte a le droit de s'en servir)."

  if [ -d "$dir/.git" ]; then
    say "Mise à jour de $dir"
    git -C "$dir" pull --ff-only || die "Mise à jour impossible : des fichiers ont été modifiés dans $dir."
  else
    say "Téléchargement dans $dir"
    GIT_TERMINAL_PROMPT=0 git clone --depth 1 "$repo" "$dir" 2>/dev/null \
      || { command -v gh >/dev/null 2>&1 && gh repo clone "$repo" "$dir" -- --depth 1; } \
      || die "Accès refusé au dépôt (il est privé). Connecte-toi avec « gh auth login », puis relance."
  fi

  say "Construction et démarrage (5 à 10 minutes la première fois)"
  (cd "$dir" && docker compose up -d --build) || die "Le démarrage a échoué. Détail : cd $dir && docker compose logs"

  url="http://127.0.0.1:$port"
  i=0
  while [ "$i" -lt 60 ]; do
    if curl -fsS -o /dev/null "$url" 2>/dev/null; then
      say "Prêt : $url  (le premier compte créé est l'administrateur)"
      return 0
    fi
    i=$((i + 1)); sleep 2
  done
  die "ADÈS a démarré mais ne répond pas encore sur $url. Regarde : cd $dir && docker compose logs -f"
}

main
