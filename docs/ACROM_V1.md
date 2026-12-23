# ACROM : V1, première tranche

**Démarrage :** 4 décembre 2026
**Livraison :** 18 décembre 2026

## Objectif

Prouver un parcours complet : une personne décrit son besoin, les agents créent une matrice avec deux Spaces, produisent un résultat, et la personne le retouche à la main.

Test : 5 personnes font le parcours sans aide.

## Parcours

1. L'utilisateur décrit son besoin à ONE.
2. ONE pose les questions de cadrage, puis « Générer le projet » crée la matrice ; le projet s'ouvre sur le **Brief** (synthèse modifiable, source de vérité des agents).
3. TWO crée deux Spaces : Write et Graphic.
4. Dans chaque Space, THREE dirige le travail et délègue aux FOURTH.
5. L'utilisateur voit le résultat, le modifie à la main ou le fait modifier par THREE.
6. Un visuel du Space Graphic est utilisé dans un document du Space Write. Quand la source change, le document suit.
7. Un FOURTH validateur, distinct du producteur, vérifie le livrable ; l'utilisateur valide ; le contenu passe de `en-cours` à `stable`.

## Périmètre

| Dans la tranche | Hors tranche |
|---|---|
| Une matrice par parcours, avec son Brief | Bridges, Space Research, ontologie |
| Spaces Write et Graphic | Autres types de Space |
| ONE, TWO, THREE, FOURTH | Stores (agents, skills, modèles) |
| Édition à la main et par agent | Facturation et crédits |
| Un lien d'artefact entre les deux Spaces | Applications mobile et desktop |
| Web | Marketplace |

## Règles

- **Hiérarchie :** la communication passe niveau par niveau (ONE, TWO, THREE, FOURTH).
- **Écriture :** seuls les agents d'un Space écrivent dans ce Space.
- **Organisation :** matrice > Space > artefact > fact.
- **Boîte de verre :** tout ce qu'un agent génère est modifiable à la main. Les agents voient l'historique des modifications.
- **Validation :** rien ne passe en `stable` sans validation.
- **Missions :** chaque action d'agent est tracée.

## Interface

Référence visuelle : `design/Acrom.dc.html`. Les entrées de la barre latérale hors tranche sont affichées désactivées. Le terme affiché à l'écran est « Projet » (« matrice » dans le modèle).

- Utilisable aussi simplement à 14 ans qu'à 65 ans.
- Le chat avec l'agent est présent dans chaque Space.
- Un clic sur un élément du résultat l'envoie à l'agent comme contexte.
- Accueil ONE : une salutation et une zone de saisie.
- Mode sombre. Violet `#7B6EF6` comme seule couleur, le reste en gris.
- Fonds : `#0B0A12`, `#100F1A`, `#151423`, `#1C1A2E`, `#252238`.
- Polices : Syne (titres), DM Sans (interface), DM Mono (code et identifiants).
- Space Write : liste de documents puis éditeur.
- Space Graphic : espace libre, en commençant par icônes, logos et formes géométriques.

## Stack

| Besoin | Choix |
|---|---|
| Frontend | Nuxt (Vue) |
| API | NestJS (Node.js) |
| Agents | FastAPI, CrewAI, LiteLLM |
| Base de données | Neon (Postgres) |
| Authentification | Better Auth (service Auth de Neon en cloud) |
| Stockage | Cloudflare R2, SeaweedFS en auto-hébergé |
| Éditeur de texte | TipTap |
| Canvas | Konva |

## Ordre de construction

| Période | Livrable |
|---|---|
| 4 au 6 décembre | Squelette : authentification, matrice, Spaces, navigation |
| 7 au 10 décembre | Chaîne d'agents de ONE à FOURTH, missions tracées |
| 11 au 14 décembre | Spaces Write et Graphic, édition à la main |
| 15 et 16 décembre | Lien d'artefact, sélection au clic, validation vers `stable` |
| 17 et 18 décembre | Corrections et mise en ligne |

Les tests avec les 5 personnes suivent la mise en ligne.

## Critères de fin

- [ ] Une personne crée une matrice à partir d'une phrase.
- [ ] Les deux Spaces produisent chacun un livrable.
- [ ] Les deux livrables sont modifiables à la main.
- [ ] Modifier le visuel source met à jour le document.
- [ ] Le parcours fonctionne en ligne, pas seulement en local.
