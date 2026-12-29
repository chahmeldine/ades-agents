# Reprise (29 déc. 2026)

## Fait
- Moteur Rust : projets, abonnements, Spaces et fichiers, modèles (Claude Code, Codex, clé API d'environnement), TWO, THREE, FOURTH, vérification, FIVE, missions, facts, liens, « stable », protection, mémoire et apprentissages, compétences, points de restauration, voix, OneBot, tableur, Word, PDF, aperçu, relecture, terminal, ONE (discussion, création, import, brief), Store de modèles, connexions d'outils, Vault (local au même format que Python, Infisical, OpenBao).

## Vérifié
- `cargo test -p ades-engine` : 16 tests (aussi en CI, job `moteur`). `engine/parity.py` : 157 requêtes, 0 écart avec le moteur Python (différences voulues normalisées ; le contenu binaire des classeurs n'est pas comparé).
- Toutes les routes appelées par les écrans ont leur moteur Rust, sauf `/api/ui/sync` (auto-hébergé).
- Interface dans un navigateur : projet, Space de code, terminal, pages de connaissance.
- Installateurs 0.2.2 construits (deb, AppImage, Windows) ; l'application Linux démarre et répond.
- Une mission réelle avec le Claude Code officiel (avant la fin du portage).
- Non essayé : Codex réel, appel par clé API, Infisical et OpenBao réels, mise en ligne réelle (GitHub, Vercel, Render), voix réelle, installateur Windows sur Windows, macOS.

## Reste
- Lookout, synchronisation auto-hébergée, images vers Claude Code, sandbox Tartaros, recherche sémantique (Qdrant, Meilisearch).
- Images d'un .docx réécrit non reprises. Signature Windows et macOS.

## En attente de Cherif
- ghcr.io refuse l’envoi de l’image (workflow `securite` rouge) : vérifier Packages et la facturation du compte. Valider l’exception zod de `.trivyignore`. Essai de l'installateur Windows, un Mac ou la CI pour macOS.
