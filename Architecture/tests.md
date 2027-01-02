---
title: "Tests"
group: "Quality"
order: 20
---

# Tests

How we know ADES SYSTEM works, and also what is not tested yet.

## The engine

The active backend, `apps/api`, has its own pytest suite: 301 passed and 8 skipped on 23 December 2026. It covers the mission contract and verdicts (Minos), protections (Cerberus), events (Styx), resuming after a stop, and monitoring (Lookout).

```sh
cd apps/api
pip install -r requirements.txt pytest
pytest
```

## The four levels

```mermaid
flowchart TD
  A["1. Requests are validated<br/>invalid data is refused by the server"] --> B["2. Automated tests<br/>pytest, Vitest"]
  B --> C["3. CI<br/>GitHub Actions replays everything on every push, on Linux<br/>+ lint, dependency audit, secret search"]
  C --> D["4. Manual check<br/>open ADES SYSTEM and walk the journey, with a real model"]
```

## Testing agents without a model

A test that calls an AI is slow, costly, and never gives the same answer twice. So ADES SYSTEM has a **simulated harness**: same agents, same tools, same checks, with answers written in advance. It replays the most important journey on every push:

```mermaid
sequenceDiagram
  participant T as The test
  participant A as ADES SYSTEM
  participant G as Throwaway Git repository
  T->>A: "I need terms of sale"
  A->>A: TWO → THREE-Légal → FOURTH-Rédacteur
  A-->>T: a document "to approve"
  T->>A: approve
  A->>G: TWO → THREE-Coding → FOURTH-Codeur
  T->>G: does branch acrom/mission exist?
  G-->>T: yes ✓
  T->>G: did main move?
  G-->>T: no ✓
```

## What else is tested

| Suite | What it checks |
|---|---|
| `demo/tests/core.test.ts` | the Vault never returns a value, neither in a list nor in command output |
| | project analysis only extracts key **names** |
| | an agent cannot read `.env` nor leave its folder |
| | the full journey TWO → Legal → approval → Coding, with `main` intact |
| `demo/tests/canvas.test.ts` | an agent lays out mock-up boards with their content, and keeps an original copy |
| `demo/tests/xd.test.ts` | Adobe XD import: boards, shapes, texts, images, paths, refusal of a fake file |
| `demo/tests/figma.test.ts` | Figma import: boards, shapes, texts, paths, images, refusal of another file |
| `demo/tests/urls.test.ts` | GitHub and GitLab links are understood, any other host is refused |
| `backend` (Jest) | create a project, add Spaces, refuse an empty name, unknown type, unknown project |
| `web` (Vitest) | list, create, add a Space through the API; clean failure on a 404 |
| `agents` (pytest) | the service starts and answers |

## Kinds of cases

| Kind of case | Example |
|---|---|
| The normal case | a GitHub link is recognised |
| The forbidden case | an agent asks to read `.env` |
| The twisted case | a command prints the secret: the output must mask it |
| Invalid data | a file renamed to `.xd` that is not one |
| Non-regression | after an agent's work, `main` is identical |

## Running the interface tests

```sh
cd apps/demo
npm test
```

No key, account or network is needed.

## Seeing the results

Every push starts CI (`.github/workflows/ci.yml`), with one job per application. The run summary lists each test and its verdict. Nothing is merged unless it is green. On the current repository, GitHub Actions jobs do not start at the moment: the GitHub account has a billing issue to settle.

## Not yet tested automatically

| Gap | Consequence | What it would take |
|---|---|---|
| The interface | a broken button is only seen by opening ADES SYSTEM | end-to-end tests (Playwright) |
| Real model answers | a degraded prompt passes CI | an evaluation set, run on demand |
| GitHub / Vercel / Render publishing | may break unnoticed | a test against fake providers |
| The Store | a tool connection is not verified with the service | a control call at connection time |
| Voice | depends on the browser | a check on Chrome and Edge |
