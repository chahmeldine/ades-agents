---
title: "Architecture overview"
group: "Start here"
order: -1
---

# Architecture

ADES SYSTEM is four parts: **an interface** in the browser, **a server** that decides everything, **agents** that the server runs, and **data** that stays on your machine.

```mermaid
flowchart TB
  subgraph M["Your machine"]
    UI["Interface<br/>Nuxt 3, renders the mock-up"]
    subgraph S["FastAPI backend"]
      API["API<br/>validated by Pydantic"]
      H["LangGraph agents<br/>ONE to SIX"]
      V["Vault<br/>secrets broker"]
    end
    DB[("SQLite<br/>missions, tokens, discussions")]
    F[("~/Acrom/<br/>one folder per project")]
    G[("Git<br/>one branch per mission")]
  end
  UI -->|"/api/**"| API
  API --> H
  API --> DB
  H -->|"confined file tools"| F
  H -->|"worktree"| G
  H -->|"prompts, never secrets"| LLM["Model of your choice<br/>subscription, API key, aggregator, local"]
  API --> V
  V -->|"on human request"| EXT["GitHub, Vercel, Render"]
  V --- INF["Infisical<br/>or local encrypted vault"]
```

## The three ideas that hold it together

1. **What must be safe lives in code, not in a prompt.** File confinement, one branch per mission, refusing to integrate an unapproved document: these are conditions the server executes. A model cannot negotiate them.
2. **What may change sits behind an interface.** The model provider (`llm.py`), the vault (`vault.py`). You can move from Infisical to an encrypted file, or from Claude to another model, without touching the agents.
3. **Your data stays readable outside ADES SYSTEM.** Projects are folders, code is in Git, the database is a SQLite file.

## Where to read

| I want to understand… | Page |
|---|---|
| what the ADES SYSTEM components are called | [Component names](/architecture/nomenclature) |
| the philosophy and the cycle | [EnginOps and S.P.I.R.A.L.E](/architecture/enginops-spirale) |
| how it works, start to finish | [How it works](/architecture/comment-ca-marche) |
| how everything stacks up | [The layers](/architecture/les-couches) |
| what is behind a Design or Coding Space | [Behind a Space](/architecture/les-spaces) |
| how the Vault protects keys | [The Vault](/architecture/le-vault) |
| how the agents are organised | [The agents](/architecture/les-agents) |
| what a project, a Space and a mission are | [Projects, Spaces and missions](/architecture/spaces-et-missions) |
| how an agent actually runs | [The harness](/architecture/harnais) |
| what data exists | [Data model](/architecture/schema-de-donnees) |
| how the interface is made | [Front end](/architecture/front-end) |
| the server routes | [API](/api/) |
| how keys are protected | [Security and secrets](/architecture/securite) |
| how models are chosen and counted | [Models and costs](/architecture/modeles-et-couts) |
| how a project goes live | [Publishing](/architecture/publication) |
| the memory | [Memory](/architecture/memoire) |
| how to run it | [Self-hosting](/architecture/installer-chez-soi) |

## Today and tomorrow

| Part | Today | Later |
|---|---|---|
| Interface | Nuxt 3, built as static files | the same, plus desktop (Tauri) and mobile (Flutter) |
| API | FastAPI (`apps/api`) | FastAPI |
| Agents | LangGraph, inside the backend | LangGraph |
| Database | SQLite | SQLite locally, Postgres on a VPS |
| Files | disk | disk, object storage as an option |
| Accounts | Better Auth, in Docker | Better Auth |
| Memory | Qdrant + Meilisearch | + Memgraph |

## The repository

```text
repository/
├── apps/
│   ├── api/         the backend: FastAPI + LangGraph
│   ├── demo/        the Nuxt interface (its old Nitro server is to be removed)
│   ├── backend/     old NestJS skeleton, abandoned
│   ├── web/         target front end, Nuxt 3
│   └── agents/      local embeddings for memory
├── design/          the interactive mock-up and the logo
├── app-manifest/    source of truth: stack, design tokens
├── docs/            design documents
├── scripts/ci/      CI steps, shared by GitHub and GitLab
├── Produit/         this documentation: features, changelog, decisions
└── Architecture/    this documentation: the technical side
```
