---
title: "Derrière un Space"
group: "Comment c'est pensé"
order: 4
---

# Ce qu'il y a derrière un Space

Un Space, ce n'est pas une application. C'est **un dossier + un éditeur + une équipe d'agents**.

```mermaid
flowchart TB
  S["Un Space"] --> D["Un dossier<br/>la matière : les vrais fichiers"]
  S --> E["Un éditeur<br/>choisi selon le type de Space"]
  S --> M["Un SPACE.md<br/>objectif, règles, journal, notes"]
  S --> A["THREE<br/>le chef du Space, et ses FOURTH"]
  E <-->|"la personne édite"| D
  A <-->|"les agents éditent"| D
  M -->|"lu avant de travailler"| A
```

Le point important : **la personne et les agents modifient le même fichier**. Il n'y a ni export, ni synchronisation, ni deux versions.

## Sur le disque

```text
~/Acrom/
└── Orbite/                  le projet
    ├── BRIEF.md             ce qu'on construit
    ├── agents/              la fiche de chaque agent
    ├── Site/                un Space Coding
    │   ├── SPACE.md
    │   ├── index.html
    │   └── styles.css
    ├── Identité/            un Space Design
    │   ├── SPACE.md
    │   └── maquette.acrom
    └── Contenu/             un Space Documents
        ├── SPACE.md
        ├── lancement.docx
        └── budget.xlsx
```

## Le Space Design

Ce qu'on voit : un plan libre avec des planches, des formes, du texte, des images, comme dans Figma ou Penpot.

Ce qu'il y a derrière : **un fichier JSON**. Un bouton violet de 200 pixels, c'est ça :

```json
{
  "id": "k3f9a1b",
  "type": "rect",
  "name": "Bouton principal",
  "x": 60, "y": 420, "w": 200, "h": 48,
  "radius": 12,
  "fill": "#7B6EF6"
}
```

La chaîne complète :

```mermaid
flowchart LR
  F["maquette.acrom<br/>du JSON"] -->|"lu"| K["Konva<br/>dessine sur un canvas HTML"]
  K --> V["Ce qu'on voit"]
  V -->|"on déplace le bouton"| F
  A["Un agent"] -->|"change fill ou x"| F
  X["Fichier Adobe XD<br/>ou export Figma"] -->|"converti en éléments"| F
  F -->|"export"| O["PNG, SVG, PDF"]
```

- Une **planche** est un élément de type `frame`. Les autres éléments sont `rect`, `ellipse`, `text`, `line`, `image` ou `path`.
- Déplacer un bouton à la souris change `x` et `y` dans le fichier.
- Demander « passe le bouton en noir » à un agent change `fill`. Même fichier, même résultat.
- C'est pour ça qu'un agent peut travailler sur une maquette : pour lui, c'est du texte.

## Le Space Coding

| Ce qu'on voit | Ce qu'il y a derrière |
|---|---|
| L'explorateur | le contenu réel du dossier, sans `node_modules`, `.git` ni `.env` |
| L'éditeur | Monaco, le moteur de VS Code |
| Le navigateur | une iframe servie par ADÈS, rechargée quand le code change, et isolée par le serveur |
| Le terminal | un vrai shell, ouvert dans le dossier du Space, **réservé à la personne**. Aucun agent n'y a accès |

## Le Space Documents

| Type de fichier | Ouvert avec | Enregistré en |
|---|---|---|
| Texte `.md` | TipTap | Markdown |
| Word `.docx` | converti en HTML, édité dans TipTap | `.docx`, l'original est gardé |
| Excel `.xlsx` | une grille | `.xlsx`, l'original est gardé |
| `.csv` | une grille | `.csv` |
| PDF, images | une visionneuse | lecture seule |

Quand un agent doit lire un PDF, un Word ou un Excel, le serveur en extrait le texte et lui donne le texte.

## Le SPACE.md

C'est la mémoire de poche du Space. ADÈS le tient à jour :

```md
# Site
Projet : Orbite · Type : Coding

## Objectif et règles
Un site vitrine d'une page. Pas de framework.

## Chiffres
- Fichiers : 12
- Missions récentes : 4

## Journal
- 2026-12-14 10:32 · THREE-Site · terminé · Ajouter la page Tarifs

## Notes
Tout ce qui est écrit ici n'est jamais réécrit par ADÈS.
```

Un agent qui arrive dans le Space lit ce fichier et sait où il est, ce qu'on attend de lui et ce qui a déjà été fait.

## Ajouter un nouveau type de Space

C'est la raison de cette découpe. Un type de Space = **un format de fichier + un éditeur qui sait l'ouvrir**. Le dossier, les agents, les missions et l'historique existent déjà.

| Type prévu | Format | Éditeur envisagé |
|---|---|---|
| Audio | `.wav`, `.mp3` | WaveSurfer |
| Data | `.csv`, `.parquet` | DuckDB WASM |
| 3D | `.glb` | Three.js |

Ces trois-là ne sont pas construits.
