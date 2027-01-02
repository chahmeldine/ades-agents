---
title: "Overview"
---

# What is ADES SYSTEM?

![The overview of a project: its Spaces as linked cubes, and the conversation with TWO](./produit/assets/ensemble.webp)

**ADES SYSTEM is an agentic OS.** You describe a project, its orchestration engine coordinates AI agents in their Spaces, and you approve the important decisions. You install it yourself, with your own models and keys.

Behind ADES SYSTEM is a philosophy: **[EnginOps](/architecture/enginops-spirale)**, engineer the process and not just the product, and its cycle **S.P.I.R.A.L.E**: Specification, Prescription, Iteration, Review, Application, Lookout, Evolution. Its principles: clarity before execution, explicit change, progress without regression, repeatability and recovery, evidence before approval, automation with accountability, continuous observation and adaptation.

This documentation is written for anyone: a newcomer to the project, a recruiter, a developer or an AI agent. The application's interface and the agents' messages are in French.

## The whole logic in one picture

![The ADES SYSTEM logic: one ONE agent, one TWO per project, one THREE per Space, FOURTH, FIVE and SIX agents in each Space](./architecture/assets/ades-logique.webp)

Just count the eyes:

| In the picture | Agent | Looks after | In a company, this would be |
|---|---|---|---|
| 1 eye, at the top | **ONE** | all your projects | the advisor |
| 2 eyes, a large box | **TWO** | one project | the project director |
| 3 eyes, a box inside the box | **THREE** | one Space (code, design, documents…) | the head of department |
| 4 eyes | **FOURTH** | one precise task | the person who does the work |
| 5 eyes | **FIVE** | judging a result, with evidence | the inspector |
| 6 eyes | **SIX** | collecting and checking, with no AI model | the testing machine |

A **large box** is a project. A **small box** is a Space, a work area of that project. An agent never leaves its box: that is what makes the system readable, and what makes it safe.

## The problem

A single AI agent can produce. Once ten of them work on a real project, four questions have no answer.

- **Who did what?** Conversations get mixed up and nobody keeps the trace.
- **Who may touch what?** Giving an agent a terminal means giving it the machine and the passwords.
- **Who reviewed it?** An agent judging its own work agrees with itself.
- **What does it cost?** The biggest model ends up renaming files.

## How ADES SYSTEM works

ADES SYSTEM is the agentic system; EnginOps is its philosophy, S.P.I.R.A.L.E its operational framework, DreamOrb its proving ground.

The diagram below is the **target**. What is built today is stated component by component, further down. The six levels are detailed in [The agents](/architecture/les-agents).

```mermaid
flowchart TD
  U["You"] --> ONE["ONE<br/>interface and intent"]
  ONE --> TWO["TWO<br/>project plan"]
  TWO --> C["Charon<br/>dispatch"]
  C --> THREE["THREE<br/>supervises the Space"]
  THREE --> FOUR["FOURTH<br/>candidate production"]
  FOUR --> T["Tartaros<br/>execution"]
  T --> M["Minos<br/>review"]
  M --> EA["Éaque · SIX<br/>deterministic tests"]
  M --> RH["Rhadamanthe · FIVE<br/>assessment"]
  EA --> V{"Verdict"}
  RH --> V
  V -->|FAIL| FOUR
  V -->|INCONCLUSIVE| Q["Missing evidence or detail"]
  Q --> THREE
  V -->|PASS| H{"Approval required?"}
  H -->|yes| HUM["You approve"]
  H -->|no| A["Authorised application"]
  HUM --> A
  A --> MEM["Mnemosys<br/>artefact and evidence"]
  ST["Styx<br/>messages and events"] -.-> C
  SEC["Cerberus<br/>identity, access, policy"] -.-> T
  SEC -.-> MEM
```

### The components

| Component | Role | Today |
|---|---|---|
| **Styx** | Messages and events between agents and Spaces | Built, inside the database |
| **Charon** | Dispatching missions, tracking and resuming them | Built into the orchestrator, resumes after a restart; no separate service |
| **Cerberus** | Who acts, on what, under which rules | Accounts and protections built; Identity, Access and Policy not yet formalised as three SIX agents |
| **Mnemosys** | Memory and knowledge: Project → Space → Artefact → Fact | Built; Qdrant and Meilisearch search still to be verified end to end |
| **Tartaros** | Execution isolation and restore | One container per account or team, restore; sandbox prototype on the Coding terminal |
| **Minos** | Evaluation and arbitration, backed by evidence | Built: contract, SIX, FIVE, three verdicts, evidence per attempt |

These are responsibilities, not six separate services. Details: [component names](/architecture/nomenclature).

### A mission follows the S.P.I.R.A.L.E cycle

| Stage | What happens | Who |
|---|---|---|
| **Specification** | State the trigger, the context and the need | ONE, TWO, THREE |
| **Prescription** | Initial state, desired state, invariants, proof method | THREE, Mnemosys |
| **Iteration** | Produce an attempt that can be retried or undone | FOURTH, Charon, Tartaros |
| **Review** | Compare the evidence with the prescription | Minos |
| **Application** | Correct, or apply what is approved | THREE, Charon, Cerberus |
| **Lookout** | Observe the applied result and any drift | Lookout, which raises triggers through Styx |
| **Evolution** | Qualify the signal and open a new cycle if needed | You, with TWO; an agent making this decision is not built |

## The goal

Not one more chatbot, and not a framework for developers: a tool "like Roblox or n8n, without the complexity", usable at 14 as well as at 65, that you host yourself.

```mermaid
flowchart LR
  subgraph now["Today, locally"]
    a["Create or import<br/>a project"] --> b["Have the agents<br/>produce it"] --> c["Review, edit,<br/>approve"] --> d["Publish<br/>code, site, API"]
  end
  subgraph next["Next"]
    e["Accounts<br/>and teams"] --> f["Project<br/>memory"] --> g["One-command<br/>install"] --> h["Agent<br/>marketplace"]
  end
  now --> next
```

## Who it is for

| | What they are looking for | What ADES SYSTEM gives them |
|---|---|---|
| **Someone alone with a project** | not doing everything themselves | a team of agents already organised |
| **A freelancer or small team** | running several projects at once | one box per project, never mixed |
| **A technical person** | keeping control of their models, keys and data | self-hosted and model-agnostic |

## The core features, and why they exist

| Feature | Purpose |
|---|---|
| Agent hierarchy | everyone has a scope, and a model sized to the task |
| Spaces | code, design and documents each get their own tool and permissions |
| Missions | every agent action leaves a trace: who, what, how much |
| Review, then approval | nothing is taken as true because an agent said so |
| Glass box | everything an agent produces can still be edited by hand |
| Vault | an agent can use an access without ever seeing the password |
| Store | choose your models, skills and tools without touching code |

Each one, with how to check that it works, is described in [Features](/produit/).

## The rules that are never broken

- **No secret value ever goes through an agent.** It has a right to use, never to read.
- **A coding agent works on its own Git branch**, `acrom/<mission>`, never on `main`.
- **Whoever produces is not whoever checks.**
- **Going live is a human decision.** No agent deploys on its own.

## Where the project stands

ADES SYSTEM has been under construction since 9 December 2026. A first complete end-to-end version runs locally: a desktop application in Rust (Tauri and its engine) with a Nuxt interface and SQLite, and a server version with FastAPI + LangGraph. The open source software it uses is [credited here](https://github.com/chahmeldine/ades-agents/blob/main/THIRD-PARTY.md). Anything not done yet is marked "planned" in this documentation.

## How to read this documentation

| I wonder… | I go to |
|---|---|
| What exactly does ADES SYSTEM do? | [Product](/produit/) |
| What changed recently? | [Changelog](/produit/changelog) |
| Why is it built this way? | [Decision history](/produit/historique) |
| What does it look like? | [Design](/design/) |
| How is it built? | [Architecture](/architecture/) |
| How does the interface talk to the server? | [API](/api/) |
| How do we know it works? | [Tests](/architecture/tests) |
| How do I install it? | [Self-hosting](/architecture/installer-chez-soi) |
