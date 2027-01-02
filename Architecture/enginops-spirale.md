---
title: "EnginOps and S.P.I.R.A.L.E"
group: "How it is designed"
order: -1
---

# EnginOps and S.P.I.R.A.L.E

**Engineer the process, not just the product.** ADES SYSTEM is not a bundle of agents: it is the implementation of a way of working.

| Level | What it is | Where |
|---|---|---|
| **EnginOps** | the philosophy | [EnginOps repository](https://github.com/chahmeldine/Enginops) |
| **S.P.I.R.A.L.E** | its operational cycle | [S.P.I.R.A.L.E repository](https://github.com/chahmeldine/Spirale-framework) |
| **ADES SYSTEM** | the agentic system that runs it; neither the philosophy nor the cycle requires it | this documentation |
| **DreamOrb** | the proving ground | — |

EnginOps is an **experimental proposal**, not a proven standard: its value has to be shown through documented cases, failures included.

## The philosophy

EnginOps (*Engineering + Operations*) designs and operates production systems that can understand a need, orchestrate change, validate the result, observe its effects and adapt. The engineer answers for the deliverable, **and for the process that produces, validates and maintains it**. It applies to software as much as to branding, email, video or in-store service.

| # | Principle | What it requires in ADES SYSTEM |
|---|---|---|
| 1 | **Clarity before execution** | TWO and THREE ask the missing question instead of guessing |
| 2 | **Explicit change** | Mission contract: initial state, desired state, criteria |
| 3 | **Progress without regression** | Invariants checked before and after production |
| 4 | **Repeatable and recoverable** | Numbered attempts, restorable versions, resume after a stop |
| 5 | **Evidence before approval** | Missing evidence gives `INCONCLUSIVE`, never `PASS` |
| 6 | **Automation with accountability** | Permissions per Space, human approval, cost and author traced |
| 7 | **Observe and adapt** | Lookout watches what is live and raises signals |

## The S.P.I.R.A.L.E cycle

```mermaid
flowchart TD
  H["A person"] --> T["Trigger<br/>request, incident, idea, measure"]
  SY["A system"] --> T
  T --> S["S · Specification"]
  S --> P["P · Prescription"]
  P --> I["I · Iteration"]
  I --> R["R · Review"]
  R --> A{"A · Application"}
  A -->|FAIL: correct| I
  A -->|INCONCLUSIVE: get the evidence| R
  A -->|PASS: apply and verify| L["L · Lookout"]
  L -->|significant signal| E["E · Evolution"]
  E -->|new qualified Trigger| T
  E -->|monitor or defer| L
```

| Stage | Rule | Produces | Carried in ADES SYSTEM by | State |
|---|---|---|---|---|
| **S**pecification | understand the need, separate the known from the assumed, choose no solution | a need put in context | ONE, TWO, THREE in discussion | in conversation, no imposed form |
| **P**rescription | state A, state B, delta, invariants, criteria and proof method | a versioned contract | THREE | built: `contract.py` |
| **I**teration | produce traceable candidates that can be retried | a candidate | FOURTH, Charon, Tartaros | built; Tartaros as a prototype |
| **R**eview | judge conformity to the prescription, on evidence | `PASS`, `FAIL` or `INCONCLUSIVE` | Minos: SIX, FIVE, THREE | built |
| **A**pplication | act on the verdict, apply the exact candidate | a decision and a verified effect | THREE, the person, Cerberus | built for promotion to stable and for publishing |
| **L**ookout | observe what is in place | observations and triggers | Lookout | built for software published from ADES SYSTEM |
| **E**volution | qualify the signal: monitor, defer, repair, or open a new cycle | a new Trigger | TWO, with Mnemosys | **not built**: the person decides |

### Two loops

- **Conformity**: Iteration → Review → Application → Iteration. It prevents accepting an unproven change.
- **Evolution**: Application → Lookout → Evolution → Trigger → Specification. It keeps the system in touch with reality. It is not yet closed in ADES SYSTEM.

### Three verdicts, three outcomes

| Verdict | Meaning | What ADES SYSTEM does |
|---|---|---|
| `PASS` | every mandatory criterion has sufficient evidence | moves to stable, or waits for your approval |
| `FAIL` | at least one criterion or invariant is not met | back to FOURTH with the reason, two redos at most, then a question |
| `INCONCLUSIVE` | evidence missing, insufficient or ambiguous | the work is not redone: THREE asks you what is missing |

A criterion observable only after release (`phase: lookout`) stays pending: it does not block the release and never becomes a `PASS` by itself.
