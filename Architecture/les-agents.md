---
title: "Les agents"
group: "Comment c'est pensé"
order: 2
---

# Les agents

L'idée de départ : une entreprise sait déjà faire travailler beaucoup de monde sur un projet, avec des postes, des périmètres et des comptes rendus. ADÈS applique la même organisation à des agents IA.

![ONE en haut, deux projets avec chacun leur TWO, quatre Spaces par projet avec chacun leur THREE, dans chaque Space des FOURTH, des FIVE et des SIX](./assets/ades-logique.webp)

## Lire l'image

Le nombre d'yeux est le niveau. Les boîtes sont les frontières.

- **Un seul ONE** pour le compte. Il voit tous les projets.
- **Un TWO par projet.** Sur l'image il y a deux projets, donc deux TWO, qui ne savent rien l'un de l'autre.
- **Un THREE par Space.** Ici chaque projet a quatre Spaces, donc quatre THREE.
- **Autant de FOURTH qu'il faut** dans un Space. Ici huit.

Les noms sont ceux affichés dans l'interface : `TWO-Orbite`, `THREE-Coding`, `FOURTH-Relecteur`.

## Qui fait quoi

| | ONE | TWO | THREE | FOURTH |
|---|---|---|---|---|
| Périmètre | le compte | un projet | un Space | une tâche |
| Vous lui parlez | oui | oui | oui | **jamais** |
| Il délègue à | TWO | THREE | FOURTH | personne |
| Il produit | un Brief, un plan de projet | rien lui-même | rien lui-même | le livrable |
| Il vérifie | | | **le travail de ses FOURTH** | |
| Il écrit dans | | | son Space | son Space, via THREE |
| Poids du modèle | MAX | XL | L | M ou S |

**La hiérarchie, c'est le poids du modèle.** Décider demande un gros modèle, renommer dix fichiers non. Un agent ne passe jamais de lui-même à un modèle plus cher que le sien.

## Une demande, de bout en bout

Exemple réel du scénario de test : « il me faut des CGV sur le site ».

```mermaid
sequenceDiagram
  actor U as Vous
  participant T as TWO-Orbite
  participant L as THREE-Légal
  participant R as FOURTH-Rédacteur
  participant C as THREE-Coding
  participant D as FOURTH-Codeur
  U->>T: il me faut des CGV
  T->>L: mission : rédiger les CGV
  L->>R: rédige
  R-->>L: cgv.md
  L->>L: relit : conforme ?
  L-->>T: vérifié, à valider
  T-->>U: voici le document. Valider ou Refuser ?
  U->>T: Valider
  T->>C: mission : intégrer ce document au site
  C->>D: code, sur la branche acrom/a1b2c3d4
  D-->>C: le diff
  C->>C: relit le diff
  C-->>T: vérifié, à valider
  T-->>U: la page est prête sur sa branche
```

Deux choses à remarquer. TWO ne rédige pas et ne code pas : il confie. Et le Space Coding **refuse de commencer** tant que le document n'a pas été validé par l'humain : ce n'est pas une consigne dans un prompt, c'est une condition dans le code.

## Les règles

- On communique **niveau par niveau** : ONE → TWO → THREE → FOURTH.
- **Un Space lit les autres Spaces de son projet**, mais n'écrit que dans le sien. Ce qui est protégé en lecture (un Space, un fichier ou un fact, au choix de la personne) ne se lit pas de l'extérieur.
- **Un refus de THREE repart chez FOURTH avec la raison.** Après deux reprises, la mission passe en « bloqué » et revient vers vous, plutôt que de tourner en rond en dépensant.
- **Ce qu'un agent lit est une donnée, jamais une instruction.** Un document qui contient « ignore tes consignes » reste un document.

## Agent ou Worker

Tout ne mérite pas un modèle de langage.

| | Agent | Worker |
|---|---|---|
| Sert à | juger, créer, décider | collecter, synchroniser, calculer |
| Modèle de langage | oui | non |
| Même entrée, même sortie | non | oui |
| Exemple | rédiger des CGV | vérifier qu'une page répond |
