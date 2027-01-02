---
title: "How it works"
group: "Start here"
order: 0
---

# How it works

ADES SYSTEM in one technical sentence: **a Nuxt interface, an engine that runs the agents, and folders on a disk.** The engine is in Rust in the desktop application, and in Python on a server.

This page explains the whole thing, from the install command to the delivered work (approved by you only if you asked for it). The table [at the bottom](#what-works-what-remains) says what already works and what is left to do.

## Two engines, one interface

| | Desktop application | Server version |
|---|---|---|
| For whom | you, on your computer | you or a team, on a server |
| Install | the installer of the [website](https://ades-system.pages.dev/telecharger) | `docker compose up -d` |
| Engine | **Rust**: axum, tokio (`apps/engine`) | Python: FastAPI (`apps/api`) |
| Agents | orchestrated by the Rust engine, mission state in SQLite | LangGraph |
| Window | Tauri 2, in Rust (`apps/desktop`) | your browser |
| Interface | Nuxt 3, static files (`apps/demo`) | the same |

The rest of this page describes the server version. The rules, the Spaces and the files are the same in both.

## Running the server version

It is the same ADES SYSTEM and the same command. Only the machine changes.

| | At home | On a VPS |
|---|---|---|
| Command | `docker compose up -d` | `docker compose up -d` |
| Address | `http://127.0.0.1:3000` | your domain, behind an HTTPS proxy |
| Files and database | on your disk | on the VPS disk |
| For whom | you | you and your team |
| Cost | nothing | the price of the VPS |

## The parts

```mermaid
flowchart TB
  N["Browser"] --> P["The gate<br/>accounts, passwords, teams"]
  P --> A
  subgraph A["Container of one person or team (about 80 MB)"]
    UI["Interface<br/>Nuxt, static files"]
    API["Backend<br/>FastAPI, Python"]
    G["Agents<br/>LangGraph"]
    DB[("SQLite<br/>missions, versions, facts")]
    F[("Folders<br/>one per Space")]
    UI --> API
    API --> G
    API --> DB
    G --> F
    G --> DB
  end
  G -->|"prompts, never secrets"| M["Model of your choice<br/>ChatGPT subscription, API key, Ollama"]
  API --> V["Vault<br/>Infisical Cloud, self-hosted Infisical,<br/>or local encrypted vault"]
  API -.-> R["Memory<br/>Qdrant + Meilisearch"]
```

| Part | Technology | Its role |
|---|---|---|
| Interface | Nuxt 3 | What you see. Built once into static files, no Node server to run for it |
| Backend | FastAPI (Python 3.12), `apps/api/` | All the routes, all the rules. It also serves the interface |
| Agents | LangGraph (Python) | The sequence of a mission: who works, who checks, when we wait for the human |
| Data | SQLite + folders | One database file and folders readable without ADES SYSTEM |
| Secrets | Infisical, or local encrypted vault | Keeps the keys. Agents do not see them |
| Memory | Qdrant + Meilisearch | Search by meaning and by words inside a project |
| Accounts | Better Auth, in the gate | Sign-in, teams, one container per person or team |

Node remains in the image for two things only: the gate, and Codex, the OpenAI program that drives the ChatGPT subscription.

## A Space is a folder

Creating a Space starts no machine and costs nothing. It creates a folder.

```text
/data/projets/
└── Orbite/                    ← a project
    ├── Cahier des charges/    ← a Space
    │   ├── SPACE.md           ← what the Space must know
    │   └── bienvenue.md       ← an artefact
    ├── Identité visuelle/     ← another Space
    └── Application mobile/
```

The Space type (Coding, Design, Write…) changes **the interface laid over it** and **the tools given to the agents**. Underneath, it is always a folder.

## Artefacts and facts

- An **artefact** is a file of a Space, with a state and a history on top. Each save, yours or an agent's, makes a **version** that can be restored.
- An artefact is **in progress** (draft) or **stable** (approved).
- A **fact** is a short, exact value: "price = €9". Nobody has to declare it: SIX, which uses no model, reads it in the document each time it changes. You can still correct a fact by hand, and an agent cannot overwrite that correction.
- Each document has a **hidden sheet** next to it, in JSON, with its facts and their identifiers. See [Facts and hidden sheets](/architecture/memoire#facts-and-hidden-sheets).
- A **link** joins two artefacts, including across Spaces. It is **live** (follows the latest stable version) or **pinned** (stays on the chosen version).

## What happens when you ask for something

You write to TWO: "create a welcome page in the Cahier des charges (specification) Space".

```mermaid
sequenceDiagram
  participant T as You
  participant W as TWO (project lead)
  participant H as THREE (Space lead)
  participant F as FOURTH (worker)
  participant D as Space folder
  T->>W: "create a welcome page"
  W->>H: hands the mission to the right Space
  H->>F: precise order + expected result
  F->>D: writes bienvenue.md (version 1, in progress)
  F->>H: done
  H->>D: reads it back and checks
  alt the work is not right
    H->>F: do it again, here is why (twice at most)
  end
  H->>W: report
  W->>T: "it is done"
  Note over H,T: By default, once THREE has checked, the artefact becomes stable by itself.
  Note over H,T: If you asked to see it first (or the Space is protected), the mission waits for your click on Valider (Approve).
  T->>D: "here is what was done, everything can be edited"
```

The check is more than one reader: mechanical checks with no model run first (SIX), THREE reviews, and a separate judge (FIVE) rules on what cannot be measured. See [The agents](/architecture/les-agents).

If some information is missing, or if the check refuses twice, THREE asks you in its discussion and the mission waits for your answer, wherever it stands.

Every step is recorded: which agent, which model, which tools, how many tokens. That is what the History page shows.

## Why LangGraph

A mission is a graph of steps. LangGraph saves the state after each one.

```mermaid
stateDiagram-v2
  [*] --> THREE: mission received
  THREE --> FOURTH: order
  THREE --> Question: information is missing
  FOURTH --> Question: information is missing (via THREE)
  FOURTH --> Check: work delivered
  Check --> FOURTH: refused (2 attempts)
  Check --> Question: still refused, what should change?
  Question --> THREE: you answer
  Question --> FOURTH: you answer
  Check --> Report: accepted
  Report --> [*]: stable by itself
  Report --> Waiting: you asked to approve, or protected Space
  Waiting --> [*]: you click Valider
```

This gives three things:

1. **A mission survives a restart.** If the server stops halfway, it resumes at the step it had reached.
2. **A mission can wait for days.** "Waiting for the human" is a normal step: nothing runs and nothing is spent meanwhile.
3. **The rules are in the graph.** An agent cannot decide to skip the check: no path goes around it.

## Models

Agents are tied to no provider. You choose per level: a large model for TWO, a lighter one for FOURTH.

| You have | You do |
|---|---|
| A ChatGPT subscription | **Connecter mon abonnement ChatGPT** (Connect my subscription) on the `/compte` page |
| An API key | Put it in the Vault, then pick the model in the Store |
| Ollama on your machine | Nothing, ADES SYSTEM finds it |

## The Vault

| Case | Where the keys are |
|---|---|
| Recommended default | **Central Infisical**: three `ACROM_INFISICAL_ADMIN_…` lines in `.env`, then each account gets its own isolated vault. Each project is a folder in it. Connecting your own Infisical account remains possible |
| You want everything at home | **Self-hosted Infisical**: `docker compose -f docker-compose.yml -f docker-compose.infisical.yml up -d` |
| You configured nothing | **Local encrypted vault** (AES-256-GCM), one per person. It works right away |

In all three cases the interface is the same and so is the rule: no key value goes to a model, to the database or to the browser.

## The Store

Agents, skills, models and tools to share or install will come from an **online service**, the Store. Your installation only holds its interface and the install functions. Nothing heavy to host.

## Later: mobile

A mobile app (Flutter) will use the same API.

## What works, what remains

State as of 17 December 2026.

| | State |
|---|---|
| FastAPI backend with automated tests (301 passing on 23 December) | ✅ |
| Accounts, teams, permissions (read only, can edit, ONE) | ✅ tried in Docker |
| History signed with the person's name, in teams | ✅ tried in Docker |
| Finance and Legal Spaces closed to TWO | ✅ tested |
| Current interface wired to it, with no visual change | ✅ |
| Real TWO → THREE → FOURTH mission with a ChatGPT subscription | ✅ tried |
| Approving an artefact ends the mission, after a server restart | ✅ tried |
| `docker compose up -d`: account, sign-in, app, files, versions | ✅ tried |
| Vault as a local encrypted file | ✅ |
| An Infisical vault created with every account and team, self-hosted Infisical | ✅ tried in Docker |
| The same on Infisical Cloud | 🟡 code tried against a local Infisical, not yet against app.infisical.com |
| Qdrant + Meilisearch search with this backend | 🟡 coded, not yet tried end to end |
| ChatGPT subscription connected from Docker | 🟡 Codex is in the image, sign-in still to be tried with an account |
| Dedicated on-demand container to run the code of a Coding Space | ⬜ today code runs in the person's container |
| Postgres on a VPS | ⬜ SQLite everywhere today |
| Online Store | ⬜ |
| Desktop application, with its Rust engine | ✅ since January 2027 |
| Mobile | ⬜ |
| Remove the old backend (`apps/demo/server`) and the NestJS skeleton (`apps/backend`) | ⬜ still in the repository, no longer used by Docker |
