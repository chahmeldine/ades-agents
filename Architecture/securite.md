---
title: "Security and secrets"
group: "Under the hood"
order: 20
---

# Security and secrets

The starting question: how to let an agent deploy a site without ever giving it the deployment key?

## A right to use, not the value

```mermaid
sequenceDiagram
    participant A as Agent
    participant H as Human
    participant B as Broker (code, no LLM)
    participant V as Vault
    participant S as External service
    A->>H: "ready to publish"
    H->>B: approves
    B->>V: reads the key
    B->>S: runs with the key
    S-->>B: response
    B-->>A: result, key masked
```

The model never sees the value. It goes neither into a prompt, a log, the database nor the front end.

## The guard rails

| Risk | Answer |
|---|---|
| An agent reads a `.env` | Refused by the file tools (tested) |
| An agent leaves the project folder | Paths confined to the project (tested) |
| A secret comes back in a command output | Masked before going back (tested) |
| An agent breaks the code | It works on an `acrom/<mission>` branch, not on `main` (tested) |
| An irreversible action | Human approval in the interface |
| A secret goes into git | gitleaks scan before every commit |

## What is not done yet

- No container per Space: in self-hosting, isolation is per person and per team (see [Self-hosting](/architecture/installer-chez-soi)).
- Without Docker (backend started by hand), no account or password: local use, one person.
