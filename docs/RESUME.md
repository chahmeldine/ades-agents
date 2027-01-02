# ADES SYSTEM — résumé du projet

État au 2 janvier 2027, version 0.6.0. Écrit à partir du code et du journal (`WORKLOG.md`).

## En une phrase

Tu décris un projet, des agents le découpent en Spaces, produisent, se relisent, et tu valides.

## Niveau de preuve

| Vérifié comment | Ce que ça couvre |
|---|---|
| Tests automatiques (79 moteur, 180 interface) | Règles, contrôles, écritures, API |
| Parcours dans un navigateur avec un **faux modèle** | Accueil, visite guidée, création d'un projet |
| Essai installé sur Windows (31 déc.) | Premier lancement ; tes retours ont été corrigés ensuite |
| **Jamais essayé** | Un vrai modèle de bout en bout ; `tester.cmd` et `suivre.cmd` sous Windows |

« Présent dans le code » ne veut donc pas dire « éprouvé par toi ».

## Les agents

| Agent | Rôle | Portée |
|---|---|---|
| ONE | Aide à créer un projet | Le compte |
| TWO | Dirige et répartit le travail | Un projet |
| THREE | Fixe la mission et surveille | Un Space |
| FOURTH | Produit | Une tâche |
| FIVE | Juge, avec preuve | Les critères non mesurables |
| SIX | Mesure (du code, pas d'IA) | Un contrôle |

## Le parcours

1. **Accueil** : logo animé, choix de l'IA (abonnement, clé API ou modèle local), langue FR/EN sur l'accueil seulement.
2. **Visite guidée** : ONE présente l'application avec son propre curseur ; TWO présente un nouveau projet ; THREE présente un Space.
3. **Créer un projet avec ONE** : il remplit la fiche pendant la conversation. La création à la main est retirée de l'écran.
4. **La fiche** : 5 informations obligatoires (nom, ce que c'est, objectif, ce que tu veux faire, situation). Le reste est facultatif. Les formats sont vérifiés par le serveur, et rien n'est créé sans ta validation.
5. **Les Spaces** sont calculés par le code depuis « ce que tu veux faire », et annoncés avant la création.
6. **Ensuite**, TWO relaie les nouvelles et pose une question à la fois.

## Les Spaces

Onze types : Bureautique, Knowledge (toujours créé), Application web, Design, Images, 3D, Vidéo, Audio, Communication, Workflow, Sur mesure.

Dans les Spaces, selon les fichiers : éditeur de documents, tableur, diapositives, PDF, code, terminal, navigateur, Git, canevas de design, SVG, image et Photoshop, studio son, montage vidéo, atelier 3D, mail, workflow.

**La vue d'ensemble** montre les Spaces en cubes reliés, Knowledge au centre ; chaque point est une vraie mission.

**Chaque Space s'ouvre sur son accueil** : le compte de ses vrais fichiers. Dans Coding, les applications avec leur type et le dépôt ; chaque application s'ouvre dans son onglet, avec son IDE, son terminal et son navigateur.

## Autres fonctions présentes

- **Missions** : chaque action d'agent est tracée.
- **Validation** : un agent différent du producteur vérifie, puis toi.
- **Facts et artefacts** en base, avec les anciennes valeurs. Quand l'un change, les travaux qui en dépendent sont repris.
- **Space Knowledge** : notes reliées entre elles, publication en ligne.
- **Vault** à trois niveaux (compte, projet, Space). Les agents utilisent les secrets sans les voir.
- **Mots de passe du navigateur** : lecture directe sur Mac et Linux ; sur Windows et Firefox, ADES SYSTEM ouvre la page d'export et prend le fichier tout seul.
- **Store** : agents, compétences, modèles, outils.
- **Automatisations** : à heure fixe ou quand une page web change, seulement tant qu'ADES SYSTEM est ouvert.
- **Historique** et points de restauration.
- **Voix** : dictée sur l'ordinateur (Windows et Linux) et mode pilote, où TWO ou THREE conduit l'écran.
- **Une branche Git par mission** : les agents n'écrivent jamais sur `main`.
- **Page Agents** : la hiérarchie de chaque Space ; le modèle et les skills se changent sur la fiche de l'agent.
- **ADÈS Connect** : accès depuis un autre appareil, avec des actions limitées.

## Ce qui manque

- Aide quand tu ne sais pas répondre (nom de domaine, droits, RGPD, rentabilité).
- Une organisation type à l'intérieur de chaque Space.
- Création d'un projet à la main et import d'un projet existant (retirés de l'écran pour l'instant).
- Plusieurs dépôts dans un même Space Coding.
- Recherche par le sens (la version bureau cherche des mots exacts).
- Chiffrement de bout en bout pour ADÈS Connect.
- Application traduite en anglais.

## Où est le référentiel

Dossier `apps/engine/referentiel/` :

| Fichier | Contenu |
|---|---|
| `space-types.yaml` | Les types de Space : nom, résumé, besoins qui les créent, règles, moteurs, capacités |
| `fiche-projet.yaml` | Les champs de la fiche projet et leurs formats |
| `mission-types.yaml` | Les types de missions et la limite de reprises |
| `six-tools.yaml` | Les contrôles automatiques |

Limite actuelle : les spécificités d'un Space sont écrites à **trois endroits**. `space-types.yaml` sert à choisir les Spaces ; les consignes des agents sont dans `apps/engine/src/agents.rs` (`kind_rules`) ; les widgets affichés sont dans `design/Acrom.dc.html` (`ALLOW`). Les moteurs et capacités du YAML sont déclarés mais ne changent pas l'écran.

## Utiliser ADES SYSTEM sur ton PC

Il faut Git, Node.js et Rust. Dans le dossier `ades-agents` :

```bash
git pull
```

Une fois, pour essayer la version actuelle :

```bash
.\tester.cmd
```

Ou pour suivre les changements au fil de l'eau :

```bash
.\suivre.cmd
```

La première construction prend plusieurs minutes. L'application s'ouvre sur `http://127.0.0.1:47300`. N'en lance qu'un à la fois. Les données d'essai sont dans le dossier `ades-essai` de ton profil.

**Installateur** : la version 0.6.0 est construite par GitHub en brouillon (page Releases). Une personne la publie ; le site et les commandes d'installation la proposent alors tout seuls. Les paquets ne sont pas signés.

## Où est le reste

| Fichier | Contenu |
|---|---|
| `WORKLOG.md` | Les décisions et pourquoi |
| `docs/ECARTS.md` | Différences entre la documentation et l'application |
| `docs/ACROM_V1.md`, `docs/ACROM_UX_Spec.md` | Périmètre et spécification |
| `Architecture/` | Agents, installation chez soi, EnginOps |
