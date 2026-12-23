---
title: "Projets, Spaces et missions"
group: "Comment c'est pensé"
order: 3
---

# Projets, Spaces et missions

## Comment c'est rangé

```mermaid
flowchart TD
    P["Projet = un dossier"] --> S1["Space Coding<br/>éditeur, terminal"]
    P --> S2["Space Design<br/>canevas"]
    P --> S3["Space Documentation<br/>documents"]
    S1 --> A1["fichiers"]
    S2 --> A2["planches, images"]
    S3 --> A3["pages"]
```

Un **projet** est un vrai dossier sur le disque. Un **Space** est un sous-dossier avec son outil, ses agents et ses specs. On peut tout ouvrir sans ADÈS.

## Une mission

Toute action d'un agent est une mission. C'est ce qui permet de répondre à « qui a fait ça, et combien ça a coûté ? ».

```mermaid
stateDiagram-v2
    [*] --> EnCours: un agent ou une personne demande
    EnCours --> Validee: produit puis vérifié par THREE, en stable tout seul
    EnCours --> AValider: tu as demandé à voir avant, ou Space protégé
    EnCours --> Question: il manque une information, ou ça bloque
    Question --> EnCours: tu réponds, la mission reprend où elle s'était arrêtée
    AValider --> Validee: l'humain accepte
    AValider --> EnCours: l'humain refuse, à refaire
    Validee --> [*]
```

**ADÈS travaille seul.** Ce que THREE a vérifié passe en `stable` sans t'attendre : tu peux tout modifier ou revenir à une version d'avant. Tu n'interviens que dans trois cas :

- **Tu l'as demandé** : « montre-moi avant », « je veux valider », ou une consigne dans les specs du Space. La mission s'arrête à « À valider ».
- **Il manque une information** : THREE te pose une question précise dans sa discussion (FOURTH ne te parle jamais : il la remonte à THREE). Ta réponse relance la mission.
- **Ça bloque** : après deux reprises refusées par la vérification, THREE te demande quoi changer au lieu d'abandonner.

Dans un Space (ou un fichier, ou un fact) protégé en écriture, rien ne passe en stable sans toi. `ACROM_VALIDATION=manual` remet la validation humaine partout.

Chaque mission garde : la demande, qui l'a faite, l'agent exécutant, le modèle, les outils appelés, les tokens lus et écrits, le coût et la durée. L'**Historique** les liste, les **Stats** les additionnent.

## La boîte de verre

Tout ce qu'un agent produit est modifiable à la main, dans le même modèle de données. Il n'y a pas une version « agent » et une version « humain » d'un fichier.
