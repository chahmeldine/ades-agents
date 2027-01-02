---
title: "The layers"
group: "How it is designed"
order: 0
---

# How the layers work

ADES SYSTEM is a stack of five layers. Each one talks only to its neighbour, and each one can be replaced without touching the others.

```mermaid
flowchart TB
  subgraph C1["1. What you see"]
    UI["The Spaces: code editor, canvas, documents"]
  end
  subgraph C2["2. What decides"]
    API["The server: routes, permissions, validations, allowed paths"]
  end
  subgraph C3["3. What thinks"]
    AG["The agents: ONE to SIX"]
  end
  subgraph C4["4. What acts"]
    OUT["File tools"]
    V["The Vault"]
  end
  subgraph C5["5. What remains"]
    F["Folders on disk"]
    G["Git"]
    DB["SQLite: missions, tokens, discussions"]
  end
  UI -->|"a request"| API
  API -->|"a mission"| AG
  AG -->|"read, write in its folder"| OUT
  API -->|"a human-approved action"| V
  OUT --> F
  OUT --> G
  API --> DB
```

## The role of each layer

| Layer | It does | It never does | Today | Could be replaced by |
|---|---|---|---|---|
| 1. Interface | display, allow editing by hand | decide a permission | Nuxt 3, Monaco, Konva, TipTap | a desktop or mobile app |
| 2. Server | check every request, apply the rules | trust a model | Rust (desktop), FastAPI (server) | the same |
| 3. Agents | understand, plan, write, delegate | touch the disk or the keys directly | Claude Agent SDK, Codex, or another model | any provider |
| 4. Tools and Vault | execute a precise action | improvise | TypeScript code, Infisical | other tools, another vault |
| 5. Data | keep | depend on ADES SYSTEM to be read | folders, Git, SQLite | Postgres, S3 storage |

## One request, end to end

Example: "Add a Pricing page to the site."

```mermaid
sequenceDiagram
  actor U as You
  participant UI as 1. Interface
  participant S as 2. Server
  participant T as 3. TWO, project lead
  participant C as 3. THREE, Coding Space lead
  participant O as 4. File tools
  participant D as 5. Project folder
  U->>UI: "Add a Pricing page"
  UI->>S: the sentence, and the open project
  S->>T: new mission
  T->>C: delegates to the Coding Space
  C->>O: write tarifs.html
  O->>S: is this path inside the Space?
  S-->>O: yes
  O->>D: the file is written
  C-->>T: done, here is what
  T-->>S: report, tokens, cost
  S-->>UI: the file appears in the editor
  U->>UI: reads, edits by hand or approves
```

## Why this split

Layer 3 is the only one that can be wrong in unpredictable ways: it is a model. So it is **sandwiched**. Above, the server decides what it may ask for. Below, the tools decide what it may touch.

As a result you can change model, plug in a cheaper or weaker one, without the security rules changing. They are not written in a prompt, they are written in code.

Further reading: [what is behind a Space](/architecture/les-spaces) and [how the Vault is designed](/architecture/le-vault).
