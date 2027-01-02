<div align="center">

<img src="design/logo/acrom-logo.svg" alt="ADES SYSTEM" width="84" />

# ADES SYSTEM

**The agentic OS for putting AI agents to work on your projects, under your approval.**

*Engineer the process, not just the product.*

ADES SYSTEM has an orchestration engine that coordinates agents, Spaces and missions.

![Rust](https://img.shields.io/badge/Rust-7B6EF6) ![Tauri](https://img.shields.io/badge/Tauri-7B6EF6) ![SQLite](https://img.shields.io/badge/SQLite-7B6EF6) ![Nuxt](https://img.shields.io/badge/Nuxt-7B6EF6) ![TypeScript](https://img.shields.io/badge/TypeScript-7B6EF6) ![FastAPI](https://img.shields.io/badge/FastAPI-7B6EF6) ![LangGraph](https://img.shields.io/badge/LangGraph-7B6EF6)

[Website](https://ades-system.pages.dev) · [Documentation](https://ades-system-docs.vercel.app) · [Self-hosting](https://ades-system-docs.vercel.app/architecture/installer-chez-soi) · [Changelog](https://ades-system-docs.vercel.app/produit/changelog)

</div>

![The overview of a project in ADES SYSTEM](Produit/assets/ensemble.webp)

## Install with one command

macOS and Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/chahmeldine/ades-agents/main/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/chahmeldine/ades-agents/main/install.ps1 | iex
```

Both install the desktop application from the latest [published release](https://github.com/chahmeldine/ades-agents/releases). Until a release is published, or with `ADES_SERVEUR=1`, `install.sh` installs the server version with Docker and git into `~/ades` and opens it on `http://127.0.0.1:3000`. The packages are not signed yet. The application interface is in French. [Read the script](install.sh) · [Settings and server](Architecture/installer-chez-soi.md)

## What ADES SYSTEM is

You describe a project; agents split it into Spaces, produce, review each other; you approve. A single agent can produce. With ten of them on a real project, you need to know who did what, who may touch what, who reviewed it and what it costs. ADES SYSTEM answers with an organisation and a process.

## The philosophy: EnginOps and S.P.I.R.A.L.E

[EnginOps](https://github.com/chahmeldine/Enginops) designs the process that produces, validates and maintains the deliverable. [S.P.I.R.A.L.E](https://github.com/chahmeldine/Spirale-framework) is its cycle. ADES SYSTEM is the agentic system that runs it.

**S**pecification → **P**rescription → **I**teration → **R**eview → **A**pplication → **L**ookout → **E**volution

Seven principles: understand before executing, make change explicit, progress without regressing, be able to redo and go back, prove before approving, automate while staying accountable, observe in order to adapt. Details: [EnginOps in ADES SYSTEM](Architecture/enginops-spirale.md).

## The six agents

| Agent | Role | Scope | Model |
|---|---|---|---|
| **ONE** | advises, creates projects | the account | MAX |
| **TWO** | plans and distributes | one project | XL |
| **THREE** | fixes the mission contract and supervises | one Space | L |
| **FOURTH** | produces | one task | M |
| **FIVE** | judges, with evidence | the criteria with no measurement | S |
| **SIX** | measures and collects | one check | none: code |

Each agent has as many eyes as its level. Details: [The agents](Architecture/les-agents.md).

## One mission, end to end

This diagram is the **target**; what is built is in the next table.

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
  M --> RH["Rhadamanthe · FIVE<br/>evaluation"]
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
  ST["Styx<br/>exchanges and events"] -.-> C
  SEC["Cerberus<br/>identity, access, rules"] -.-> T
  SEC -.-> MEM
```

## The components

| Component | Role | Today |
|---|---|---|
| **Styx** | Exchanges and events between agents and Spaces | Built, internal to the database |
| **Charon** | Mission dispatch, tracking, retries | Built in the orchestrator, with resume after a stop; no separate service |
| **Cerberus** | Who acts, on what, under which rules | Accounts and protections built; Identity, Access and Policy not yet formalised as three SIX |
| **Mnemosys** | Memory and knowledge: Project → Space → Artefact → Fact | Built; Qdrant and Meilisearch search to be verified end to end |
| **Tartaros** | Execution isolation and restore | Container per account or team, restore; sandbox prototype on the Coding terminal |
| **Minos** | Evaluation and arbitration, with evidence | Built: contract, SIX, FIVE, three verdicts, evidence per attempt |

Details: [component names](Architecture/nomenclature.md).

## What the agents and you can do in a Space

Everything below works by hand and through the agents, on the same files.

| Area | By hand and by agents |
|---|---|
| Office | Excel, CSV, Word; create PDF and PowerPoint; extract, remove, rotate and merge PDF pages; edit slide text in a copy |
| Design | Mock-ups with boards, curves, shape merging and prototype; SVG files; import from Figma and Adobe XD |
| Images | Compose visuals, retouch, open Photoshop files with their layers, generate (with your image API) |
| 3D | A script gives a model; its numbers become sliders; export to `.glb`, `.stl`, `.3mf`, `.step`, `.obj`, `.usdz` |
| Video and audio | Montage: cuts, order, titles, fades, music (ADES SYSTEM downloads ffmpeg by itself at first launch if the machine has none) |
| Mail | Receive, read, write, reply, attach, send; automations on new mail or on a schedule |
| Workflows | Node canvas with lists, a judge that sends work back, agents chained across Spaces, scheduled runs |
| Coding | One tab per application with editor, terminal and a real browser; one Git branch per mission |
| Knowledge | The project's notes filed by themselves, with links, graph and online publication |

Agents ask for your yes before: signing in to a sensitive site (bank, taxes), mailing an address you never gave or wrote to, and commands that delete, publish or reach the network. This command check is a list of known patterns, not a sandbox.

Video titles, composed visuals and PDF creation also need Chrome, Edge or Chromium.

## Not done yet

- **Evolution**: no agent decides yet what follows a signal raised by Lookout.
- **Cerberus**: Identity, Access and Policy are not yet three SIX agents.
- **Tartaros**: FOURTH writes directly into the Space folder; only the terminal has a sandbox.
- **Phone access** (ADES Connect) goes through a Cloudflare tunnel: no passkey or end-to-end encryption yet, and it was only tried with a fake tunnel.
- **Rented GPUs** and **team accounts and rights** are not built.
- Mail, image generation, workflows and phone access were tried against fake services and a fake model only.
- Some screens still show the dummy data of the prototype ([details](Produit/Fonctionnalites.md)).

## Screenshots

All taken in the application, on a sample project.

| Live: a mission, step by step | History: every mission is traced |
|---|---|
| ![A mission from the request to your approval](Produit/assets/en-direct.webp) | ![Mission history](Produit/assets/historique.webp) |
| **Coding** | **Design** |
| ![Coding Space: editor, terminal and browser](Produit/assets/coding.webp) | ![Design Space: mock-ups of a shop](Produit/assets/design.webp) |
| **3D** | **Office** |
| ![3D Space: a city square](Produit/assets/3d.webp) | ![Office Space: a quarterly budget](Produit/assets/office.webp) |
| **Movie** | **Knowledge** |
| ![Movie Space: video montage](Produit/assets/movie.webp) | ![Knowledge Space: the graph of the notes](Produit/assets/knowledge.webp) |

## What it is built with

ADES SYSTEM has one interface and two engines. The desktop application is entirely in Rust: no Python, Node.js or Docker to install.

| Part | Technology | Folder |
|---|---|---|
| Desktop application | **Rust**, Tauri 2 | `apps/desktop` |
| Desktop engine: API, agents, missions, files, Vault | **Rust**, axum, tokio, SQLite (rusqlite) | `apps/engine` |
| Interface, shared by both | Nuxt 3, Vue, TypeScript | `apps/demo` |
| Server engine, with Docker | Python, FastAPI, LangGraph, SQLite | `apps/api` |
| Server accounts and search | Better Auth, Qdrant, Meilisearch | `docker/` |
| Website | Vue, esbuild | `apps/site` |

ADES SYSTEM is free software under the [GNU AGPL-3.0](LICENSE). Anyone may use it, change it and share it. Whoever distributes a modified version, or offers it as an online service, must publish its source code under the same licence.

ADES SYSTEM stands on many open source projects. They are credited in [THIRD-PARTY.md](THIRD-PARTY.md), with their licences.

## Documentation

**Online: https://ades-system-docs.vercel.app**

- [Overview](Spec.md) · [Features](Produit/Fonctionnalites.md) · [Changelog](Produit/Changelog.md)
- [How it works](Architecture/comment-ca-marche.md) · [Architecture](Architecture/Architecture.md) · [Decision history](Produit/Historique.md) · [Design](design/Design.system.md)
- [Tests and CI](Architecture/tests.md)

## Developing

On Windows, `tester.cmd` (double-click) updates the clone, builds without any installer and opens ADES SYSTEM in your browser. It needs Git, Node.js and Rust.

Python 3.12 and Node 24, without Docker: [how to](Architecture/installer-chez-soi.md#developing-without-docker). Engine tests: `cargo test -p ades-engine` in `apps` (Rust), `pytest` in `apps/api` (Python).

## Quality

- Tests on the four applications, run on every push; the result shows test by test in the **Actions** tab.
- Clean Architecture boundaries checked in CI (`dependency-cruiser`).
- Dependency audit in CI, secret scan (gitleaks) before every commit.

## Method

Project designed and led by Chérif Diallo, developed with coding agents. The rules given to the agents are in [AGENTS.md](AGENTS.md), the decisions and their reasons in [WORKLOG.md](WORKLOG.md) (both in French).
