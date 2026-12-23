---
title: "Présentation"
---

# ADÈS, c'est quoi ?

**ADÈS est un OS agentique.** Vous décrivez un projet, son moteur d’orchestration coordonne les agents IA dans leurs Spaces et vous validez les décisions importantes. Vous l’installez chez vous, avec vos modèles et vos clés.

Derrière ADÈS, une philosophie : [EnginOps](https://github.com/chahmeldine/Enginops) (concevoir le processus, pas seulement le produit) et son cycle [S.P.I.R.A.L.E](https://github.com/chahmeldine/Spirale-framework) : Specification, Prescription, Iteration, Review, Application, Lookout, Evolution.

Cette documentation est écrite pour être lue par n'importe qui : quelqu'un qui découvre le projet, un recruteur, un développeur ou un agent IA.

## Toute la logique en une image

![La logique d'ADÈS : un agent ONE, un TWO par projet, un THREE par Space, des FOURTH, des FIVE et des SIX dans chaque Space](./architecture/assets/ades-logique.webp)

Il suffit de compter les yeux :

| Sur l'image | Agent | Il s'occupe de | Dans une entreprise, ce serait |
|---|---|---|---|
| 1 œil, tout en haut | **ONE** | tous vos projets | le conseiller |
| 2 yeux, une grande boîte | **TWO** | un projet | le directeur du projet |
| 3 yeux, une boîte dans la boîte | **THREE** | un Space (code, design, documents…) | le chef de service |
| 4 yeux | **FOURTH** | une tâche précise | la personne qui fait |
| 5 yeux | **FIVE** | juger un résultat, preuve à l'appui | le contrôleur |
| 6 yeux | **SIX** | collecter et vérifier, sans modèle d'IA | la machine qui contrôle |

Une **grande boîte** est un projet. Une **petite boîte** est un Space, c'est-à-dire un espace de travail de ce projet. Un agent ne sort pas de sa boîte : c'est ce qui rend le système lisible, et c'est ce qui le rend sûr.

## Les composants

| Nom | Rôle |
|---|---|
| **Styx** | Communication |
| **Charon** | Distribution et orchestration |
| **Cerberus** | Sécurité et défauts d'autorisation identifiés |
| **Mnemosys** | Mémoire et connaissances |
| **Tartaros** | Isolation et restauration |
| **Minos** | Évaluation et arbitrage |

Le détail de chacun, et ce qui est déjà construit, est dans la [nomenclature des composants](/architecture/nomenclature).

## Le problème

Un agent IA seul sait produire. Dès qu'il y en a dix sur un vrai projet, quatre questions n'ont plus de réponse.

- **Qui a fait quoi ?** Les conversations se mélangent, personne ne garde la trace.
- **Qui a le droit de toucher à quoi ?** Donner un terminal à un agent, c'est lui donner la machine et les mots de passe.
- **Qui a relu ?** Un agent qui juge son propre travail se donne raison.
- **Combien ça coûte ?** Le plus gros modèle finit par renommer des fichiers.

## Notre réponse

```mermaid
flowchart TD
  A["Vous décrivez<br/>ce que vous voulez"] --> B["TWO<br/>découpe et confie"]
  B --> C["THREE<br/>organise dans son Space"]
  C --> D["FOURTH<br/>produit"]
  D --> E{"THREE relit"}
  E -->|"ça ne va pas<br/>2 reprises maximum"| D
  E -->|"ça va"| F{"Vous validez"}
  F -->|"non"| B
  F -->|"oui"| G["Le résultat est gardé,<br/>la mission est dans l'Historique"]
```

## L'objectif final

Pas un chatbot de plus, et pas un framework pour développeurs : un outil « comme un Roblox ou un n8n, sans la complexité », utilisable à 14 ans comme à 65, que l'on héberge soi-même.

```mermaid
flowchart LR
  subgraph now["Aujourd'hui, en local"]
    a["Créer ou importer<br/>un projet"] --> b["Le faire produire<br/>par les agents"] --> c["Relire, retoucher,<br/>valider"] --> d["Publier<br/>code, site, API"]
  end
  subgraph next["Ensuite"]
    e["Comptes<br/>et équipes"] --> f["Mémoire<br/>du projet"] --> g["Installation<br/>en une commande"] --> h["Marketplace<br/>d'agents"]
  end
  now --> next
```

## Pour qui

| | Ce qu'il vient chercher | Ce qu'ADÈS lui donne |
|---|---|---|
| **Une personne seule avec un projet** | ne pas tout faire elle-même | une équipe d'agents déjà organisée |
| **Un indépendant ou une petite équipe** | tenir plusieurs projets de front | une boîte par projet, qui ne se mélangent pas |
| **Quelqu'un de technique** | garder la main sur ses modèles, ses clés et ses données | de l'auto-hébergé, agnostique au modèle |

## Les fonctions de base, et pourquoi elles existent

| Fonction | Dans quel but |
|---|---|
| Hiérarchie d'agents | que chacun ait un périmètre, et un modèle à la taille de sa tâche |
| Spaces | que le code, le design et les documents aient chacun leur outil et leurs droits |
| Missions | que toute action d'agent laisse une trace : qui, quoi, combien |
| Relecture puis validation | que rien ne soit tenu pour vrai parce qu'un agent l'a dit |
| Boîte de verre | que tout ce qu'un agent produit reste modifiable à la main |
| Vault | qu'un agent puisse se servir d'un accès sans jamais voir le mot de passe |
| Store | choisir ses modèles, ses compétences et ses outils sans toucher au code |

Le détail de chacune, avec la manière de vérifier qu'elle marche, est dans [Fonctionnalités](/produit/).

## Les règles qu'on ne casse pas

- **Aucune valeur de secret ne passe par un agent.** Il a un droit d'usage, jamais de lecture.
- **Un agent de code travaille sur sa propre branche Git**, `acrom/<mission>`, jamais sur `main`.
- **Celui qui produit n'est pas celui qui vérifie.**
- **Mettre en ligne est une décision humaine.** Aucun agent ne déploie de lui-même.

## Où en est le projet

ADÈS est en cours de construction, depuis le 9 décembre 2026. Une première version complète de bout en bout tourne en local (Nuxt, SQLite) ; l'architecture de production (NestJS, FastAPI, Postgres) est commencée. Tout ce qui n'est pas encore fait est écrit « prévu » dans cette documentation.

## Comment lire cette documentation

| Je me demande… | Je vais voir |
|---|---|
| Que fait ADÈS, précisément ? | [Produit](/produit/) |
| Qu'est-ce qui a changé récemment ? | [Changelog](/produit/changelog) |
| Pourquoi c'est fait comme ça ? | [Historique](/produit/historique) |
| À quoi ça ressemble ? | [Design](/design/) |
| Comment c'est construit ? | [Architecture](/architecture/) |
| Comment l'interface parle au serveur ? | [API](/api/) |
| Comment on sait que ça marche ? | [Tests](/architecture/tests) |
| Comment je l'installe ? | [Installer chez soi](/architecture/installer-chez-soi) |
