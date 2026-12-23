---
title: "Data model"
group: "Under the hood"
order: 5
---

# Data model

Everything the current version records fits in one SQLite file, `acrom.db`, in the data folder (`/data` in Docker). The schema is defined in `apps/api/acrom/db.py`. The state of running missions sits next to it, in `missions.db` (LangGraph).

## What links to what

```mermaid
erDiagram
  projects ||--o{ spaces : "contains"
  projects ||--o{ agents : "employs"
  projects ||--o{ missions : "traces"
  projects ||--o{ chat : "discusses"
  spaces ||--o{ agents : "hosts"
  spaces ||--o{ artifacts : "produces"
  missions ||--o{ missions : "delegates (parent_id)"
  missions ||--o{ mission_events : "tells"
  missions ||--o{ mission_usage : "consumes"
  missions ||--o{ artifacts : "delivers"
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

## Table by table

| Table | One row is |
|---|---|
| `projects` | a project, with its Brief |
| `spaces` | a work area of a project |
| `agents` | a named agent, attached to a project and possibly to a Space |
| `missions` | a unit of work: who asked, who does it, who checks it, where it stands |
| `mission_events` | an event in the life of a mission: created, submitted, refused, file written… |
| `mission_usage` | what **one agent** consumed on **one mission**: model, tokens, tools |
| `artifacts` | a deliverable waiting for approval or approved: document, code branch |
| `chat` | a message of a discussion |
| `models`, `custom_models`, `levels` | the enabled models, and which one serves which agent level |
| `connections` | a connected tool. Holds **the name** of its key, never the key |
| `audit` | one use of a secret: who, which key (the name), which command, which exit code |

## The life of a mission

```mermaid
stateDiagram-v2
  [*] --> doing: created
  doing --> to_validate: checked by THREE
  doing --> blocked: 2 redos without success, or error
  to_validate --> done: approved by the person
  to_validate --> blocked: refused
  doing --> done: task with no approval
```

## What is not in the database

- **Project files**: they are in `~/Acrom/<Project>/`.
- **Secrets**: they are in Infisical, or in a separate encrypted file.
- **The code produced**: it is in Git, on its branch.
