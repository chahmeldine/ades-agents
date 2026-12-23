# Bitwarden — identifiants générés par l'agent (`createCredential`)

Objectif : quand l'agent crée un service avec un login, tu te connectes par
l'autofill de ton navigateur, sans copier-coller. Infisical garde la valeur de
référence (apps, automatisation) ; Bitwarden la rend utilisable par l'humain.

## Pourquoi un compte « bot » séparé

La clé d'API du CLI Bitwarden ne fait que s'authentifier auprès du serveur : pour
**créer** une entrée, le CLI doit déchiffrer un coffre, donc connaître le mot de
passe maître du compte utilisé. On ne donne jamais celui de ton coffre perso :
un compte dédié écrit dans une collection partagée, et c'est tout ce qu'il peut voir.

Organisation Bitwarden gratuite : 2 utilisateurs (toi + le bot), 2 collections —
on en utilise une.

## Mise en place (une seule fois, par toi)

1. **Compte du bot** : crée un compte Bitwarden avec une adresse dédiée
   (ex. `bot+agent@ton-domaine`) et un mot de passe maître fort. Garde-le aussi
   dans ton coffre perso (c'est ta sauvegarde).
2. **Organisation** : depuis ton compte, crée une organisation gratuite.
   Invite l'adresse du bot, puis **confirme** le membre (Gérer → Membres → Confirmer).
   Le bot doit aussi accepter l'invitation depuis son e-mail.
3. **Collection** : crée la collection `agent-credentials`, donne au bot le droit
   « Peut modifier » dessus. Toi, tu y as accès comme propriétaire.
4. **Clé d'API du bot** : connecté en tant que bot → Paramètres → Sécurité → Clés →
   « Afficher la clé API » → note `client_id` et `client_secret`.
5. **Dans Infisical** (interface web, dossier `/_bitwarden-bot` de ton projet
   `infra`) : crée trois secrets `BW_CLIENTID`, `BW_CLIENTSECRET`, `BW_PASSWORD`
   (mot de passe maître du bot). Ne les colle jamais dans le chat.
6. **UUID** : l'id de l'organisation et celui de la collection apparaissent dans
   l'URL de la console web de l'organisation (ce ne sont pas des secrets). Mets-les
   dans `.mcp.json` : `BITWARDEN_ORGANIZATION_ID`, `BITWARDEN_COLLECTION_ID`.
7. **CLI** : `winget install Bitwarden.CLI` (ou `npm i -g @bitwarden/cli`), puis
   vérifie `bw --version`.
8. Redémarre l'app pour recharger les MCP, puis demande à l'agent de lancer
   `checkVaultAccess` : tout doit être ✅.

## Vérifier

Demande un `createCredential` avec `service: "zz-test-credential"` : l'entrée
`<projet>/zz-test-credential` doit apparaître dans ta collection, et les clés
`ZZ_TEST_CREDENTIAL_USERNAME/PASSWORD` dans Infisical. Supprime-les ensuite à la
main (pas d'outil de suppression, volontairement).

## Plus tard : Vaultwarden

Auto-hébergé, compatible avec le même CLI : seul `BITWARDEN_SERVER_URL` change.
