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

## Les six niveaux

| | ONE | TWO | THREE | FOURTH | FIVE | SIX |
|---|---|---|---|---|---|---|
| Rôle | conseiller | chef du projet | chef du Space | producteur | juge | contrôleur et collecteur |
| Périmètre | le compte | un projet | un Space | une tâche | les critères d'une tentative | un contrôle ou une collecte |
| Modèle | MAX | XL | L | M | S | **aucun** : du code |
| Vous lui parlez | oui | oui | oui | jamais | jamais | jamais |
| Il délègue à | TWO | THREE | FOURTH | personne | personne | personne |
| Il écrit | un plan de projet | un plan d'étapes | un contrat de mission | les fichiers du Space | son verdict | son relevé, des brouillons de Knowledge |

**La hiérarchie, c'est le poids du modèle.** Décider demande un gros modèle, vérifier qu'un fichier existe n'en demande aucun. Un agent ne passe jamais de lui-même à un modèle plus cher que le sien.

### ONE — l'intention
Il voit tous les projets du compte, conseille et construit : créer ou importer un projet. Il n'exécute pas le travail d'un Space.

### TWO — le plan
Il découpe la demande en étapes et dit ce que chaque étape doit recevoir des autres Spaces. L'ordre, les attentes et les reprises sont tenus par le code de l'orchestrateur, pas par le modèle.

### THREE — la supervision
Il comprend le besoin dans son Space, pose la question qui manque, puis fixe le **contrat de mission** avant toute production : état de départ, état visé, invariants, critères. FOURTH ne peut pas le modifier. Après la production, THREE relit sans outil d'écriture.

### FOURTH — la production
Il produit le candidat dans le dossier de son Space. S'il lui manque une information, il la remonte à THREE, qui vous la demande.

### FIVE — le jugement (Rhadamanthe)
Un agent distinct de celui qui produit et de celui qui supervise, sans outil d'écriture. Il juge les critères qu'aucune mesure ne peut trancher, et **doit citer sa preuve**. Sans preuve, le verdict est `INCONCLUSIVE`.

### SIX — la mesure, sans modèle (Éaque)
Même entrée, même résultat. Il contrôle `exists`, `json`, `contains`, `absent`, `max_bytes`, et pour les invariants `unchanged` et `fact`. Un échec de SIX suffit à refuser : aucun juge ne peut le contredire. Un SIX rassemble aussi les connaissances du Space Knowledge, avec THREE-Knowledge pour vérificateur.

**Cerberus** est prévu comme trois SIX (Identity, Access, Policy). Aujourd'hui ces contrôles sont du code (comptes, protections, validations), pas trois agents distincts.

## Comment un travail est jugé

```mermaid
flowchart TD
  P["THREE<br/>fixe le contrat"] --> B["SIX<br/>état de départ et invariants"]
  B -->|faux| P
  B -->|vrai| F["FOURTH<br/>produit"]
  F --> S["SIX<br/>mesures"]
  S --> T["THREE<br/>relit"]
  T --> J["FIVE<br/>critères sans mesure"]
  J --> V{"Verdict : le pire l'emporte"}
  V -->|FAIL| F
  V -->|INCONCLUSIVE| Q["Question à la personne"]
  V -->|PASS| A["Stable, ou votre validation"]
```

Chaque tentative garde sa preuve : le verdict, le résultat critère par critère et l'empreinte de chaque fichier jugé. Si une mesure de SIX échoue, THREE et FIVE ne sont pas appelés.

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
