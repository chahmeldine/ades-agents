# Reprise (31 déc. 2026)

## Fait
- Mail (IMAP, brouillons, envoi par la personne seule), retouche d'image, découpe vidéo, édition 3D simple.
- Sites sensibles : « oui » demandé avant connexion. ADÈS Connect : QR code, approbation, liste fermée d'actions, mise en page téléphone.
- Workflow à nœuds (`*.flow.json`), import des mots de passe du navigateur, installation en une commande, version 0.4.0.

## Vérifié
- `cargo test -p ades-engine` (43), vitest `apps/demo` (71), clippy sans avertissement ; essais à l'écran avec de faux services.

## Reste
- GPU loué, comptes et droits d'équipe, passkey et chiffrement de bout en bout de Connect.
- Essais réels : IA, boîte mail, API d'images (`IMAGE_API_URL`, `IMAGE_MODEL`, `IMAGE_API_KEY` au Vault), cloudflared, macOS, Windows.

## En attente de Cherif
- Publier la version 0.4.0 (brouillon) : sans cela la commande d'installation ne prend pas l'application de bureau.
