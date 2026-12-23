---
title: "Les couches"
group: "Comment c'est pensé"
order: 0
---

# Comment les couches fonctionnent

ADÈS est un empilement de cinq couches. Chacune ne parle qu'à sa voisine, et chacune peut être remplacée sans toucher aux autres.

```mermaid
flowchart TB
  subgraph C1["1. Ce qu'on voit"]
    UI["Les Spaces : éditeur de code, canevas, documents"]
  end
  subgraph C2["2. Ce qui décide"]
    API["Le serveur : routes, droits, validations, chemins autorisés"]
  end
  subgraph C3["3. Ce qui réfléchit"]
    AG["Les agents : ONE, TWO, THREE, FOURTH"]
  end
  subgraph C4["4. Ce qui agit"]
    OUT["Les outils de fichiers"]
    V["Le Vault"]
  end
  subgraph C5["5. Ce qui reste"]
    F["Des dossiers sur le disque"]
    G["Git"]
    DB["SQLite : missions, tokens, discussions"]
  end
  UI -->|"une demande"| API
  API -->|"une mission"| AG
  AG -->|"lire, écrire dans son dossier"| OUT
  API -->|"une action validée par l'humain"| V
  OUT --> F
  OUT --> G
  API --> DB
```

## Le rôle de chaque couche

| Couche | Elle fait | Elle ne fait jamais | Aujourd'hui | On pourrait la remplacer par |
|---|---|---|---|---|
| 1. Interface | afficher, laisser éditer à la main | décider d'un droit | Nuxt 3, Monaco, Konva, TipTap | une app desktop ou mobile |
| 2. Serveur | vérifier chaque demande, appliquer les règles | faire confiance à un modèle | FastAPI | FastAPI |
| 3. Agents | comprendre, planifier, rédiger, déléguer | toucher au disque ou aux clés directement | Claude Agent SDK, Codex, ou un autre modèle | n'importe quel fournisseur |
| 4. Outils et Vault | exécuter une action précise | improviser | code TypeScript, Infisical | d'autres outils, un autre coffre |
| 5. Données | conserver | dépendre d'ADÈS pour être lues | dossiers, Git, SQLite | Postgres, stockage S3 |

## Une demande, de bout en bout

Exemple : « Ajoute une page Tarifs au site. »

```mermaid
sequenceDiagram
  actor U as Vous
  participant UI as 1. Interface
  participant S as 2. Serveur
  participant T as 3. TWO, chef du projet
  participant C as 3. THREE, chef du Space Coding
  participant O as 4. Outils de fichiers
  participant D as 5. Dossier du projet
  U->>UI: « Ajoute une page Tarifs »
  UI->>S: la phrase, et le projet ouvert
  S->>T: nouvelle mission
  T->>C: délègue au Space Coding
  C->>O: écrire tarifs.html
  O->>S: ce chemin est-il dans le Space ?
  S-->>O: oui
  O->>D: le fichier est écrit
  C-->>T: fait, voici quoi
  T-->>S: compte rendu, tokens, coût
  S-->>UI: le fichier apparaît dans l'éditeur
  U->>UI: relit, corrige à la main ou valide
```

## Pourquoi cette découpe

La couche 3 est la seule qui peut se tromper de façon imprévisible : c'est un modèle. Elle est donc **prise en sandwich**. Au-dessus, le serveur décide de ce qu'elle a le droit de demander. En dessous, les outils décident de ce qu'elle a le droit de toucher.

Conséquence : on peut changer de modèle, en brancher un moins cher ou un moins bon, sans que les règles de sécurité changent. Elles ne sont pas écrites dans un prompt, elles sont écrites dans le code.

Pour aller plus loin : [ce qu'il y a derrière un Space](/architecture/les-spaces) et [comment le Vault est pensé](/architecture/le-vault).
