---
title: "The harness"
group: "How it is designed"
order: 4
---

# The harness

A language model only returns text. What makes it an agent is what surrounds it: its role, its tools, its limits, and what is done with its answer. In ADES SYSTEM that surrounding is called the **harness**, one per level, nested as in [the diagram](/architecture/les-agents).

## What each level receives

| Level | Context given | Tools | What it must return |
|---|---|---|---|
| ONE | an analysis report of the project (file names, stack, key names) | none | JSON: questions, or Brief + Spaces |
| TWO | the project Brief | `delegate`, `request_validation`, `check_site`, `get_missions` | an answer in French |
| THREE | the mission + the delivery to judge | read | `{ ok, reason, hours }` |
| FOURTH | the mission + the Brief + approved documents | files, **in its folder only** | the deliverable |

FIVE receives the criteria with no measurement and read-only file tools. SIX is code, not a model.

## A Space mission, step by step

```mermaid
flowchart TD
  A["TWO calls delegate"] --> B["Create the mission<br/>worker + verifier"]
  B --> C{"Coding, and document<br/>not approved?"}
  C -->|yes| X["Blocked<br/>without calling a model"]
  C -->|no| D["Coding: git worktree<br/>branch acrom/mission"]
  D --> E["FOURTH produces"]
  E --> F{"Checks in code<br/>file changed?<br/>nothing sensitive touched?"}
  F -->|fail| R{"Already 2 redos?"}
  F -->|ok| G["THREE reviews the diff<br/>or the document"]
  G -->|refusal + reason| R
  R -->|no| E
  R -->|yes| Y["Blocked<br/>back to the human"]
  G -->|accepted| H["Commit on the branch<br/>artefact 'to approve'"]
  H --> I["TWO shows<br/>Valider / Refuser"]
```

Order matters: **deterministic checks run before the verifying model.** If no file changed or a `.env` was touched, there is no need to pay a model to find out.

## Changing model without changing agent

The harness is a one-method interface:

```ts
interface Harness {
  run(cfg: HarnessConfig, input: string): Promise<HarnessResult>;
}
```

Three implementations exist:

| Implementation | Used for |
|---|---|
| `ClaudeAgentHarness` | Claude models, through the Claude Agent SDK |
| `LoopHarness` | any model reachable by subscription, API key or aggregator |
| `FakeHarness` | running the whole journey with no key and no network, in tests |

`FakeHarness` lets CI check the TWO → THREE → FOURTH chain on every push, for free.

## The limits set

- No terminal tool, at any level.
- File tools check every path before acting: outside the working folder or `.env`, it is refused.
- An agent's process starts with an environment reduced to the strict minimum.
- Only one agent turn at a time per project.
- Two redos at most per mission.
