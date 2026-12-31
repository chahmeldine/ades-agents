# Reprise (31 déc. 2026, soir)

## Fait
- Agents : classeurs, Word, PDF, PowerPoint, images, montage vidéo et son, mail, commandes, workflows (`actions.rs`).
- Messagerie complète (`MailApp.vue`) et automatisations (nouveau mail, intervalle) ; l'agent peut envoyer.
- Workflow à nœuds : listes, juge qui renvoie corriger, agents enchaînés entre Spaces, répétition.
- À la main : table de montage, pages de PDF, texte de présentation. Version 0.5.0.

## Vérifié
- `cargo test -p ades-engine` (49), clippy sans avertissement, vitest `apps/demo` (71) ; essais à l'écran avec de faux services et un faux modèle.

## Reste
- Essais réels : modèle d'IA, boîte mail, API d'images, cloudflared, macOS, Windows.
- GPU loué, comptes et droits d'équipe, passkey et chiffrement de bout en bout de Connect.
- ffmpeg est téléchargé au premier lancement (`ffmpeg.rs`, version figée, empreinte vérifiée) ; essayé sous Linux seulement. Version 0.5.1.

## En attente de Cherif
- Essayer puis publier la version 0.5.1 (brouillon) : sans cela la commande d'installation ne prend pas l'application de bureau.
