# ADÈS : les nouvelles fonctions

Référentiel des fonctions. Mis à jour le 29 décembre 2026.

## Le cœur

ADÈS est un environnement de travail installé sur l'ordinateur de l'utilisateur, où il connecte ses abonnements et ses outils. Tout est rassemblé dans une seule interface, accessible depuis l'ordinateur, le téléphone et la tablette. Chaque projet a son harnais, ses Spaces, ses historiques, ses missions et son Vault.

---

## La V1

- Entièrement gratuite, sans offre payante.
- Chacun l'installe et y branche ses propres modèles.
- Utilisable depuis l'ordinateur et le téléphone.
- La version cloud viendra plus tard.
- Un site présente les fonctionnalités.

---

## 1. Application de bureau

- Première livraison : une application installable directement sur l'ordinateur.
- Systèmes : Windows, Linux, macOS.

---

## 2. Détection des abonnements

Dès la première arrivée sur ADÈS, avant tout projet.

1. ADÈS détecte les outils installés : Claude Code, Codex, Antigravity.
2. Il affiche l'état de chacun : connecté, non connecté ou non installé.
3. L'utilisateur choisit ceux qu'ADÈS peut utiliser.

---

## 3. Utilisation des abonnements

- Tous les abonnements sont rassemblés dans une seule interface.
- Un abonnement connecté fait apparaître tous les modèles qu'il comprend.
- L'utilisateur choisit le modèle selon la tâche, dans les limites de son forfait.

| Outil | Connexion |
|---|---|
| Claude | Claude Code officiel, avec la connexion de l'utilisateur |
| Codex | Forfait de l'utilisateur |
| Antigravity | Outil non modifié |
| DeepSeek et autres | Clé API |

### Règles

- La demande passe par l'outil officiel, avec le modèle choisi.
- ADÈS ne modifie pas les outils officiels.
- ADÈS ne lit ni ne stocke leurs jetons de connexion.
- ADÈS ne propose pas lui-même la connexion Claude.
- Aucun partage ni revente d'un abonnement.

---

## 4. Dépenses et tokens

Une page récapitulative globale des dépenses et des tokens, pour les API et les abonnements.

---

## 5. Sélecteur de modèle

Une petite fenêtre en overlay pour changer de modèle sans quitter son travail.

### Accès

- Dans la conversation avec l'IA.
- Sur un agent : son modèle est affiché et modifiable.

### Modèles par défaut

Chaque modèle de chaque abonnement a un poids. Chaque agent reçoit un modèle par défaut selon le sien, modifiable agent par agent.

| Agent | Poids |
|---|---|
| ONE | MAX |
| TWO | XL |
| THREE | L |
| FOURTH | M |
| FIVE | S |
| SIX | Aucun modèle (code) |

- Le choix de l'utilisateur reste jusqu'à ce qu'il le change.
- Un agent ne passe jamais de lui-même à un modèle plus cher.

---

## 6. ADÈS Connect

Accès à son installation depuis n'importe où, dès la V1, y compris depuis iOS et Android.

### Connexion

1. Créer un compte.
2. Scanner un QR code.
3. Approuver l'appareil sur l'ordinateur.

### Fonctionnement

- Le serveur ADÈS reste sur la machine de l'utilisateur, allumée.
- Transport par tunnel Cloudflare sortant.
- Un service hébergé par ADÈS gère les comptes et les appareils.
- Le serveur de l'utilisateur vérifie chaque appareil.

### Sécurité

- Chiffrement de bout en bout, dès la V1.
- Passkey.
- Une clé révocable par appareil.
- Confirmation pour les actions sensibles : secrets, déploiement, suppression.
- Tailscale en option pour les utilisateurs avancés.

---

## 7. Modèles locaux et calcul loué

- Modèles en local sur la machine.
- Ou calcul loué (GPU, RAM), payé à la consommation.
- Modèles branchables : API privée, local, open weight sur VPS, GPU loué.

---

## 8. Workflow à nœuds

Une expérience de création par nœuds reliés entre eux (image, vidéo), aussi fluide que ComfyUI ou Figma Weave et simple à utiliser, sans copier leur code.

- L'agent THREE facilite la construction du workflow.
- Des agents FOURTH sont spécialisés par type de nœud.

---

## 9. Navigateur dans les Spaces

- Un navigateur peut être ajouté à un Space.
- L'utilisateur ou un agent y navigue.
- L'agent prépare, l'utilisateur valide les actions sensibles.

---

## 10. Mots de passe des navigateurs

### Première ouverture du navigateur

ADÈS propose **« Importer mes mots de passe »**. Le parcours est faisable par un non-codeur comme par un enfant de 7 ans.

1. ADÈS détecte les anciens navigateurs.
2. L'utilisateur en choisit un et clique sur **Importer**.
3. Les mots de passe arrivent dans la catégorie **Mots de passe navigateur** du Vault.

### Selon l'ordinateur

| Ordinateur | Import |
|---|---|
| macOS | Direct, après autorisation d'accès au trousseau |
| Linux | Direct |
| Windows, depuis Chrome | Guidé : ADÈS ouvre la page d'export, l'utilisateur confirme, ADÈS importe puis supprime le fichier |

### Règles

- ADÈS ne contourne pas la protection de Chrome.
- Un mot de passe n'est rempli que sur son propre site.
- L'agent connecte l'utilisateur sans voir le mot de passe.
- Validation humaine pour les sites sensibles (banque, impôts).
- Les passkeys ne sont pas transférées par le fichier d'export.
