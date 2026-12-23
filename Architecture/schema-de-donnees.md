---
title: "Schéma de données"
group: "Sous le capot"
order: 5
---

# Schéma de données

Tout ce que la version actuelle enregistre tient dans un fichier SQLite, `acrom.db`, dans le dossier de données (`/data` en Docker). Le schéma est défini dans `apps/api/acrom/db.py`. L'état des missions en cours est à côté, dans `missions.db` (LangGraph).

## Ce qui est lié à quoi

```mermaid
erDiagram
  projects ||--o{ spaces : "contient"
  projects ||--o{ agents : "emploie"
  projects ||--o{ missions : "trace"
  projects ||--o{ chat : "discute"
  spaces ||--o{ agents : "accueille"
  spaces ||--o{ artifacts : "produit"
  missions ||--o{ missions : "délègue (parent_id)"
  missions ||--o{ mission_events : "raconte"
  missions ||--o{ mission_usage : "consomme"
  missions ||--o{ artifacts : "livre"
  projects {
    text id PK
    text name
    text path
    text brief_md
  }
  spaces {
    text id PK
    text project_id FK
    text type
    text name
  }
  agents {
    text id PK
    text project_id FK
    text space_id FK
    text level
    text name
  }
  missions {
    text id PK
    text project_id FK
    text parent_id FK
    text executor
    text verifier
    text status
    int rework_count
    int tokens
    real cost_usd
  }
  mission_events {
    int id PK
    text mission_id FK
    text event
    text by_agent
    text reason
  }
  mission_usage {
    int id PK
    text mission_id FK
    text agent
    text model
    int tokens_in
    int tokens_out
    text tools
  }
  artifacts {
    text id PK
    text mission_id FK
    text kind
    text status
    text validated_at
  }
  chat {
    int id PK
    text project_id FK
    text role
    text text
  }
```

## Table par table

| Table | Une ligne, c'est |
|---|---|
| `projects` | un projet, avec son Brief |
| `spaces` | un espace de travail d'un projet |
| `agents` | un agent nommé, rattaché à un projet et éventuellement à un Space |
| `missions` | une unité de travail : qui l'a demandée, qui la fait, qui la vérifie, où elle en est |
| `mission_events` | un événement de la vie d'une mission : créée, soumise, refusée, fichier écrit… |
| `mission_usage` | ce qu'**un agent** a consommé sur **une mission** : modèle, tokens, outils |
| `artifacts` | un livrable en attente de validation ou validé : document, branche de code |
| `chat` | un message d'une discussion |
| `models`, `custom_models`, `levels` | les modèles activés, et lequel sert à quel niveau d'agent |
| `connections` | un outil connecté. Contient **le nom** de sa clé, jamais la clé |
| `audit` | un usage de secret : qui, quelle clé (le nom), quelle commande, quel code retour |

## La vie d'une mission

```mermaid
stateDiagram-v2
  [*] --> doing: créée
  doing --> to_validate: vérifiée par THREE
  doing --> blocked: 2 reprises sans succès, ou erreur
  to_validate --> done: validée par la personne
  to_validate --> blocked: refusée
  doing --> done: tâche sans validation
```

## Ce qui n'est pas dans la base

- **Les fichiers des projets** : ils sont dans `~/Acrom/<Projet>/`.
- **Les secrets** : ils sont dans Infisical, ou dans un fichier chiffré à part.
- **Le code produit** : il est dans Git, sur sa branche.
