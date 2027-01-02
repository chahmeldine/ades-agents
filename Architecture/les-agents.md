---
title: "The agents"
group: "How it is designed"
order: 2
---

# The agents

The starting idea: a company already knows how to get many people working on one project, with roles, scopes and reports. ADES SYSTEM applies the same organisation to AI agents.

![ONE at the top, two projects each with its TWO, four Spaces per project each with its THREE, and in each Space FOURTH, FIVE and SIX agents](./assets/ades-logique.webp)

## Reading the picture

The number of eyes is the level. The boxes are the boundaries.

- **A single ONE** per account. It sees every project.
- **One TWO per project.** The picture has two projects, so two TWOs, which know nothing of each other.
- **One THREE per Space.** Here each project has four Spaces, so four THREEs.
- **As many FOURTHs as needed** in a Space. Here eight.

The names are the ones shown in the interface: `TWO-Orbite`, `THREE-Coding`, `FOURTH-Relecteur` (reviewer).

## The six levels

| | ONE | TWO | THREE | FOURTH | FIVE | SIX |
|---|---|---|---|---|---|---|
| Role | advisor | project lead | Space lead | producer | judge | checker and collector |
| Scope | the account | one project | one Space | one task | the criteria of one attempt | one check or one collection |
| Model | MAX | XL | L | M | S | **none**: code |
| You talk to it | yes | yes | yes | never | never | never |
| It delegates to | TWO | THREE | FOURTH | nobody | nobody | nobody |
| It writes | a project plan | a step plan | a mission contract | the Space files | its verdict | its reading, Knowledge drafts |

**The hierarchy is model weight.** Deciding takes a large model; checking that a file exists takes none. An agent never moves on its own to a model more expensive than its own.

### ONE — intent
It sees every project of the account, advises and builds: creating or importing a project. It does not carry out the work of a Space.

### TWO — the plan
It breaks the request into steps and states what each step must receive from other Spaces. Order, waiting and resumption are held by the orchestrator code, not by the model.

### THREE — supervision
It understands the need inside its Space, asks the missing question, then fixes the **mission contract** before any production: initial state, desired state, invariants, criteria. FOURTH cannot change it. After production, THREE reviews with no write tool.

### FOURTH — production
It produces the candidate in the folder of its Space. If information is missing, it passes it up to THREE, which asks you.

### FIVE — judgement (Rhadamanthe)
An agent distinct from the producer and the supervisor, with no write tool. It judges the criteria no measurement can settle, and **must cite its evidence**. Without evidence, the verdict is `INCONCLUSIVE`.

### SIX — measurement, with no model (Éaque)
Same input, same result. It checks `exists`, `json`, `contains`, `absent`, `max_bytes`, and for invariants `unchanged` and `fact`. One SIX failure is enough to refuse: no judge can contradict it. A SIX also gathers the knowledge of the Knowledge Space, with THREE-Knowledge as its verifier.

**Cerberus** is planned as three SIX agents (Identity, Access, Policy). Today these controls are code (accounts, protections, validations), not three distinct agents.

## How work is judged

```mermaid
flowchart TD
  P["THREE<br/>fixes the contract"] --> B["SIX<br/>initial state and invariants"]
  B -->|false| P
  B -->|true| F["FOURTH<br/>produces"]
  F --> S["SIX<br/>measurements"]
  S --> T["THREE<br/>reviews"]
  T --> J["FIVE<br/>criteria with no measurement"]
  J --> V{"Verdict: the worst wins"}
  V -->|FAIL| F
  V -->|INCONCLUSIVE| Q["Question to the person"]
  V -->|PASS| A["Stable, or your approval"]
```

Each attempt keeps its evidence: the verdict, the result criterion by criterion and the fingerprint of every file judged. If a SIX measurement fails, THREE and FIVE are not called.

## One request, end to end

A real example from the test scenario: "I need terms of sale on the site".

```mermaid
sequenceDiagram
  actor U as You
  participant T as TWO-Orbite
  participant L as THREE-Légal
  participant R as FOURTH-Rédacteur
  participant C as THREE-Coding
  participant D as FOURTH-Codeur
  U->>T: I need terms of sale
  T->>L: mission: write the terms
  L->>R: write
  R-->>L: cgv.md
  L->>L: review: compliant?
  L-->>T: checked, to approve
  T-->>U: here is the document. Valider or Refuser?
  U->>T: Valider
  T->>C: mission: put this document on the site
  C->>D: code, on branch acrom/a1b2c3d4
  D-->>C: the diff
  C->>C: reviews the diff
  C-->>T: checked, to approve
  T-->>U: the page is ready on its branch
```

Two things to notice. TWO neither writes nor codes: it delegates. And the Coding Space **refuses to start** until the document has been approved by the human: that is not an instruction in a prompt, it is a condition in code.

## The rules

- Communication goes **level by level**: ONE → TWO → THREE → FOURTH.
- **A Space reads the other Spaces of its project** but writes only in its own. What is protected against reading (a Space, a file or a fact, as the person chooses) cannot be read from outside.
- **A refusal by THREE goes back to FOURTH with the reason.** After two redos the mission becomes "blocked" and comes back to you, instead of going round in circles while spending.
- **What an agent reads is data, never an instruction.** A document that says "ignore your instructions" remains a document.

## Agent or Worker

Not everything deserves a language model.

| | Agent | Worker |
|---|---|---|
| Used to | judge, create, decide | collect, synchronise, compute |
| Language model | yes | no |
| Same input, same output | no | yes |
| Example | write terms of sale | check that a page responds |
