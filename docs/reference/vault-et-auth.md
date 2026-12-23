# ADÈS Vault et ADÈS Auth

Statut : **feuille de route / architecture prévue**, à ne présenter comme fonctionnel que ce que le repo fait réellement. Dernière mise à jour : 31 oct. 2026.

Ce doc (ancien « Atta Vault », le chemin du fichier n'a pas changé) remplace aussi l'ancien doc `claude/secrets-et-auth-agents.md`.

## Principes

- **Auto-hébergé partout.** Y compris la version que ADÈS propose à tout le monde : elle tourne sur l'infra d'ADÈS. Aucune dépendance à un service tiers dont la politique peut changer (1Password, Bitwarden cloud écartés).
- **Une couche stable au-dessus de briques remplaçables.** Interface et API ADÈS devant des moteurs interchangeables. L'utilisateur ne voit qu'un seul « Vault ».
- **L'agent ne voit jamais un secret.** Il décide d'une action ; un broker déterministe exécute avec le secret ; le LLM ne reçoit que le résultat (succès, erreur, référence).
- Ne jamais écrire sa propre cryptographie.

## ADÈS Vault

### Moteurs
- **Secrets techniques** (agents, infra) : **Infisical auto-hébergé** d'abord. **OpenBao** en alternative (MPL 2.0, plus de code à écrire côté ADÈS). Tout passe par le broker : on peut changer de moteur sans toucher aux agents ni à l'interface.
- **Accès humains** (identifiants de connexion) : Vaultwarden auto-hébergé (AGPL, non modifié) ; Bitwarden cloud écarté (service tiers). *À trancher : un coffre séparé, ou un seul moteur pour tout.*
- Passbolt écarté pour les agents (pensé pour des humains, pas de broker natif, l'agent devrait détenir une clé privée).

### Trois niveaux de secrets : compte, projet, Space
- Le niveau **compte** contient les secrets partagés (Vercel, Stripe, GitHub…), stockés **une seule fois**.
- Le niveau **projet** référence les secrets du compte (jamais de copie) et ajoute ses secrets propres.
- Le niveau **Space** référence le projet et ajoute ses secrets propres si besoin.
- **Le plus précis gagne** : pour un secret demandé, le broker cherche d'abord au niveau du Space, puis du projet, puis du compte. Un secret propre au projet écrase le global.
- **Lien explicite, jamais hérité automatiquement** : un projet n'accède à un secret du compte que si le lien est déclaré (même logique que les Bridges). Pas de transitivité.
- **Mise en œuvre Infisical** : un projet Infisical par compte ADÈS ; des dossiers `/compte`, `/projets/A`, `/projets/A/spaces/Legal` ; des **imports** et **références** pour partager sans dupliquer. Tout reste dans un seul projet Infisical (les imports et références sont limités à un projet par défaut).
- **Mise en œuvre OpenBao (alternative)** : un namespace par compte (isolation entre comptes), chemins et règles d'accès à l'intérieur. La table des liens est dans la base d'ADÈS ; le broker applique « le plus précis gagne ».
- Le broker résout les références avec de larges droits. Un agent de Space n'a jamais le droit de lire le niveau compte.
- Chaque agent reçoit un token restreint à son Space et aux secrets liés à son projet.
- Rayon d'impact : pour les services qui le permettent, créer des **tokens limités au projet** (le token compte ne sert qu'à les créer). Secrets critiques (Stripe production) : validation humaine avant usage.
- Journal d'audit de chaque lecture : quel agent, quel projet, quel secret.
- Dès qu'ADÈS stocke les secrets des utilisateurs, il en est dépositaire : sauvegardes chiffrées, audit, procédure de fuite, conditions d'utilisation claires.

### Création à l'inscription
L'utilisateur crée un compte ADÈS ; le serveur, avec une identité d'administration, crée son espace isolé dans le coffre (projet Infisical ou namespace OpenBao). L'utilisateur ne se connecte jamais au coffre, il passe par l'interface ADÈS.

### Flux : mot de passe admin à la création du compte
1. Un script de déploiement (hors du modèle) génère le mot de passe admin aléatoire à la création du compte.
2. Il l'écrit dans le moteur de secrets techniques, source de vérité utilisée par l'infra et les agents.
3. Dans la même étape, il crée une entrée dans le coffre de l'utilisateur (URL, identifiant, mot de passe) et la partage avec son compte.
4. L'utilisateur ouvre la plateforme, l'extension du coffre remplit le login. Aucun copier-coller.
- Le mot de passe ne passe jamais par le modèle ni par le chat : généré et transmis dans le script, logs masqués.
- Renforcement possible : changement du mot de passe au premier login, lien d'invitation à usage unique ou SSO.

## Faire agir les agents : broker et exécuteur isolé

### Trois niveaux d'accès par agent
Chaque agent n'a droit qu'au niveau dont il a besoin :
1. **API / MCP / OAuth / access token** : chemin par défaut dès qu'une API existe. Le plus sûr.
2. **Identifiants de test injectés par le broker** : pour tester une application (la nôtre ou un staging). Comptes dédiés, droits minimaux, jamais les vrais identifiants.
3. **Session ouverte par l'humain** : pour les sites sans API (facturation, back-office, impôts). L'humain se connecte une fois dans le navigateur de l'agent ; l'agent travaille dans la session sans jamais détenir le mot de passe.

### Architecture
1. **Vault** : stocke les secrets.
2. **Broker** (service ADÈS) : reçoit des demandes d'action, résout les références, exécute.
3. **Exécuteur isolé** : conteneur Playwright jetable, profil vierge, détruit après usage (cookies, cache, profil).
4. **Garde-fous** : actions autorisées par agent, secrets liés à leur domaine, validation humaine avant l'irréversible, logs d'audit.

### Agents et scripts éphémères
Détruire l'agent après usage ne protège que si le secret n'est jamais entré dans son contexte. Pour l'étape sensible (remplir un champ), un script à usage unique est plus sûr qu'un LLM. Renforts : secret à usage unique, clé dédiée par injection avec quota et droits minimaux, liste des destinations autorisées.

### Sessions persistantes (navigateur toujours actif)
- Navigateur isolé (profil dédié, conteneur ou VM), jamais le Chrome personnel.
- L'agent détecte « session expirée » et demande à l'humain de se reconnecter.
- Sites critiques (impôts, banque) : session ouverte à la demande pour une tâche précise, puis fermée. Risque modéré : session persistante.
- 2FA, FranceConnect et CAPTCHA restent à la charge de l'humain.
- Même IP et même profil pour limiter les blocages anti-bot. Lecture seule d'abord.
- L'agent prépare, l'humain valide le clic final. Vérifier les conditions d'utilisation de chaque site avant d'automatiser, surtout les services fiscaux.

## UX : demande de secret dans la conversation
- Le champ n'est **pas** le champ de chat. L'agent émet un appel d'outil `request_secret({ name, label, target })`.
- Le front affiche une carte avec champ masqué. La valeur part du navigateur vers `POST /secrets` puis le coffre, jamais par l'API du modèle.
- Le LLM reçoit uniquement une référence : `secret:<name> — enregistré`. L'historique affiche « ••••• enregistré ».
- Logs masqués sur ces routes ; pas de capture d'écran ni d'enregistrement de session pendant la saisie.
- Détecteur côté front des formats de clés (`sk-...`, `ghp_...`) qui bloque l'envoi dans le chat normal et redirige vers le champ sécurisé.
- TTL optionnel : suppression du coffre après usage unique.

## ADÈS Auth

- **Login des utilisateurs, organisations** : Better Auth au départ ; Keycloak (Apache 2.0) pour le SSO entreprise. Zitadel écarté par défaut (AGPL depuis la v3).
- **Services tiers** : Nango écarté par défaut (licence Elastic, fonctions limitées en auto-hébergé). Piste : Better Auth pour les gros fournisseurs (Google, GitHub, Facebook…), flux OAuth maison pour les autres, tokens déplacés dans le coffre. Sinon, clés API ou identifiants saisis dans le formulaire sécurisé ci-dessus. *À confirmer.*
- Les agents n'ont jamais accès aux identifiants : ils utilisent des références, avec droits limités.

## Règles de sécurité

- Un secret n'est utilisable que pour son domaine.
- Validation humaine avant les actions sensibles (modification DNS, déploiement en production, envoi, paiement, déclaration).
- Journal d'audit de ce que chaque agent a utilisé.
- Portée minimale des tokens, révocation en un clic.
- Préférer l'API ou OAuth au login par mot de passe (dernier recours). Respecter les conditions d'utilisation des plateformes.
- 2FA : TOTP dans le coffre ou validation humaine. *À trancher* : avoir le mot de passe et le TOTP au même endroit affaiblit le 2FA, à réserver aux comptes à risque modéré.

## Contraintes de licence (vérifiées le 31 oct. 2026)

À relire avant d'intégrer dans une offre commerciale. Je ne suis pas juriste.

- **Infisical** : MIT sauf le dossier `ee` (SCIM, HSM, streaming d'audit, sous-organisations). Le palier Enterprise self-hosted d'ADÈS ne peut pas s'appuyer dessus : le construire soi-même.
- **OpenBao** : MPL 2.0. Appel par API sans modification : aucune obligation. Modification de ses fichiers : publier les modifications.
- **Vaultwarden** : AGPL, mêmes règles si modifié et offert en service.
- **Better Auth** : MIT (propriété de Vercel depuis juillet 2026). **Keycloak** : Apache 2.0.
- **Nango** : licence Elastic v2, interdit de le fournir à des tiers comme service géré donnant accès à l'essentiel de ses fonctions.
- **MinIO** (stockage des Skills et uploads dans d'autres docs) : édition communautaire archivée, AIStor Free sous licence propriétaire. Remplaçant retenu en discussion : SeaweedFS (Apache 2.0). Les autres docs ne sont pas encore modifiés.

## Les trois modes de déploiement

| Mode | Qui héberge | Pour qui |
|---|---|---|
| Cloud | ADÈS, sur sa propre infra auto-hébergée | Fondateurs, PME, démarrage rapide |
| Auto-hébergé | Le client | Contraintes de souveraineté, air-gap |
| Hybride | Orchestration chez ADÈS, exécution et données chez le client | Grands comptes |

## Points à vérifier avant de les affirmer

- Déploiement complet testé sur un VPS (pour justifier « auto-hébergé »).
- Infisical : création de projets et d'organisations par API, règles d'accès fines par dossier, limites de la version gratuite, partage entre projets.
- Better Auth : déplacement des tokens OAuth vers le coffre (hooks) et rafraîchissement pour les fournisseurs non intégrés.
- Flux de dépôt automatique dans Vaultwarden testé de bout en bout (création, partage, CLI), si ce coffre est retenu.
- État actuel de la spec MCP sur l'*elicitation* (variante pour données sensibles).
- Conditions d'utilisation des fournisseurs de modèles et des API SaaS (revente de crédits, automatisation de l'INPI).
- Licences de chaque brique avant intégration dans une offre commerciale.

## Phrase pour le dossier

> ADÈS Vault et ADÈS Auth unifient la gestion des secrets, des accès et de l'authentification derrière une interface unique, au-dessus de moteurs open source interchangeables, auto-hébergés par défaut.
