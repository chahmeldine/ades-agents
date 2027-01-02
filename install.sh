#!/bin/sh
# Installe ou met à jour ADES SYSTEM, puis le démarre.
#   curl -fsSL https://raw.githubusercontent.com/chahmeldine/ades-agents/main/install.sh | sh
# Sur macOS et Linux, installe l'application de bureau de la dernière version publiée.
# Sans version publiée, ou avec ADES_SERVEUR=1, installe la version serveur avec Docker.
# Réglages facultatifs : ADES_DIR (dossier, ~/ades), ADES_REPO (dépôt), ACROM_PORT (port, 3000).
set -eu

say() { printf '\033[35mADES SYSTEM\033[0m  %s\n' "$*"; }
die() { printf 'ADES SYSTEM  %s\n' "$*" >&2; exit 1; }

# L'adresse du paquet de la dernière version publiée qui finit par $1 ; rien s'il n'y en a pas.
package() {
  curl -fsSL "${ADES_API:-https://api.github.com/repos/chahmeldine/ades-agents}/releases/latest" 2>/dev/null \
    | grep -o '"browser_download_url": *"[^"]*"' | cut -d'"' -f4 | grep -- "$1\$" | head -n 1
}

# Renvoie 1 quand il n'y a pas de paquet pour cette machine : on passe alors à la version serveur.
desktop() {
  command -v curl >/dev/null 2>&1 || return 1
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) url=$(package _amd64.AppImage) ;;
    Darwin-arm64) url=$(package _aarch64.dmg) ;;
    Darwin-x86_64) url=$(package _x64.dmg) ;;
    *) return 1 ;;
  esac
  [ -n "$url" ] || return 1
  tmp=$(mktemp -d)
  say "Téléchargement de $(basename "$url")"
  curl -fL --progress-bar -o "$tmp/paquet" "$url" || die "Le téléchargement a échoué."
  if [ "$(uname -s)" = Linux ]; then
    bin="${ADES_BIN:-$HOME/.local/bin}"
    mkdir -p "$bin"
    chmod +x "$tmp/paquet"
    mv "$tmp/paquet" "$bin/ades"
    say "Installé : $bin/ades  (lance « ades » ; il faut libfuse2 pour une AppImage)"
  else
    apps="${ADES_APPS:-/Applications}"
    mkdir "$tmp/disque"
    hdiutil attach -quiet -nobrowse -mountpoint "$tmp/disque" "$tmp/paquet" || die "L'image disque ne s'ouvre pas."
    rm -rf "$apps/ADES SYSTEM.app"
    cp -R "$tmp/disque/ADES SYSTEM.app" "$apps/" || die "Copie impossible dans $apps."
    hdiutil detach -quiet "$tmp/disque" || true
    say "Installé : $apps/ADES SYSTEM.app"
  fi
  rm -rf "$tmp"
}

main() {
  if [ "${ADES_SERVEUR:-0}" != 1 ] && desktop; then return 0; fi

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
      || die "Accès refusé au dépôt. Connecte-toi avec « gh auth login », puis relance."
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
  die "ADES SYSTEM a démarré mais ne répond pas encore sur $url. Regarde : cd $dir && docker compose logs -f"
}

main
