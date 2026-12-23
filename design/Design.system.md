---
title: "Design system"
---

# Design system

L'identité d'ADÈS : **une nuit violette, une seule couleur d'accent, peu de mots.** Ce qui est affiché ci-dessous est dessiné à partir des tokens du projet (`app-manifest/design-tokens.json`, relevés dans la maquette) : si un token change, cette page change.

<DesignSystem />

## Le logo

Trois hexagones reliés, qui forment un **A**. C'est aussi le résumé du produit : des unités autonomes, tenues par une structure.

## Les personnages

Les agents ont un visage : une tête, et **autant d'yeux que leur niveau**. On sait à qui on parle avant d'avoir lu son nom.

![Les quatre niveaux d'agents, reconnaissables à leur nombre d'yeux](../architecture/assets/acrom-logique.webp)

Quand un agent travaille, sa tête s'anime. L'animation s'arrête si le système demande de réduire les mouvements.

## Les règles d'interface

| Règle | Pourquoi |
|---|---|
| Utilisable à 14 ans comme à 65 | si une personne non technique hésite, c'est l'écran qui a tort |
| Peu de mots, des icônes claires, pas de jargon | on doit comprendre sans lire un mode d'emploi |
| **Le violet est la seule couleur de statut** | pas de code rouge / orange / vert à apprendre |
| Le reste en gris | le contenu du projet doit ressortir, pas l'outil |
| Une action n'apparaît que quand elle a un sens | « Exporter » ne s'affiche que si quelque chose est sélectionné |

## Pour un agent ou un développeur

- La référence de rendu est `design/Acrom.dc.html`, une maquette interactive. L'application la rend telle quelle et ne branche que les données.
- Raisonner en sémantique (`primary`, `surface`), jamais en valeur brute.
- Ne jamais remplacer un bloc de la maquette par une interface maison. Tout ajout est noté dans le journal des décisions.
