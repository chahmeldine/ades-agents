# Reprise (29 déc. 2026)

## Fait
- Application de bureau Rust/Tauri : `apps/desktop`, moteur `apps/engine` (projets, détection des abonnements, interface embarquée).
- Workflow `.github/workflows/desktop.yml` (trois systèmes).

## Vérifié
- `cargo test -p ades-engine` : 5 tests. `.deb` installé et lancé, AppImage lancée sous écran virtuel. Installateur Windows produit par compilation croisée, contenu contrôlé, jamais lancé sous Windows. macOS : rien de construit.

## Reste
- Porter le reste du moteur (les autres routes répondent 501) : agents et missions, Spaces et fichiers, modèles, Vault, historique.
- Faire utiliser aux agents les abonnements choisis (`subscriptions.json` est écrit, rien ne le lit).
- Signature Windows et macOS.

## En attente de Cherif
- Facturation GitHub (les workflows ne démarrent pas), essai de l'installateur Windows, un Mac ou la CI pour macOS.
