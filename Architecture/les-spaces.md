---
title: "Behind a Space"
group: "How it is designed"
order: 4
---

# What is behind a Space

A Space is not an application. It is **a folder + an editor + a team of agents**.

```mermaid
flowchart TB
  S["A Space"] --> D["A folder<br/>the material: real files"]
  S --> E["An editor<br/>chosen by Space type"]
  S --> M["A SPACE.md<br/>goal, rules, log, notes"]
  S --> A["THREE<br/>the Space lead, and its FOURTH agents"]
  E <-->|"the person edits"| D
  A <-->|"the agents edit"| D
  M -->|"read before working"| A
```

The key point: **the person and the agents change the same file**. No export, no synchronisation, no two versions.

## On disk

```text
~/Acrom/
└── Orbite/                  the project
    ├── BRIEF.md             what we are building
    ├── agents/              one sheet per agent
    ├── Site/                a Coding Space
    │   ├── SPACE.md
    │   ├── index.html
    │   └── styles.css
    ├── Identité/            a Design Space
    │   ├── SPACE.md
    │   └── maquette.acrom
    └── Contenu/             a Documents Space
        ├── SPACE.md
        ├── lancement.docx
        └── budget.xlsx
```

## The Design Space

What you see: a free plane with boards, shapes, text and images, as in Figma or Penpot.

What is behind it: **a JSON file**. A 200-pixel purple button is this:

```json
{
  "id": "k3f9a1b",
  "type": "rect",
  "name": "Bouton principal",
  "x": 60, "y": 420, "w": 200, "h": 48,
  "radius": 12,
  "fill": "#7B6EF6"
}
```

The whole chain:

```mermaid
flowchart LR
  F["maquette.acrom<br/>JSON"] -->|"read"| K["Konva<br/>draws on an HTML canvas"]
  K --> V["What you see"]
  V -->|"you move the button"| F
  A["An agent"] -->|"changes fill or x"| F
  X["Adobe XD file<br/>or Figma export"] -->|"converted into elements"| F
  F -->|"export"| O["PNG, SVG, PDF"]
```

- A **board** is an element of type `frame`. Other elements are `rect`, `ellipse`, `text`, `line`, `image` or `path`.
- Moving a button with the mouse changes `x` and `y` in the file.
- Asking an agent to "make the button black" changes `fill`. Same file, same result.
- That is why an agent can work on a mock-up: to it, it is text.

## The Coding Space

| What you see | What is behind it |
|---|---|
| The home page | the applications found in the folder (`package.json`, `pubspec.yaml`, `Cargo.toml`, `pyproject.toml`…, or a website alone), the connected repository, its branches and last commits |
| One tab per application | its folder only: its files, its terminal, its page |
| The explorer | the real content of the folder, without `node_modules`, `.git` or `.env` |
| The editor | Monaco, the VS Code engine |
| The browser | a page of the Space: an iframe served by ADES SYSTEM, reloaded when the code changes, isolated by the server. Any other site: a real Chrome or Edge without a window, one per Space |
| The terminal | a real shell, opened in the folder of the application, **reserved for the person**. Agents run their commands in their own shell, never in yours |

## The Documents Space

| File type | Opened with | Saved as |
|---|---|---|
| Text `.md` | TipTap | Markdown |
| Word `.docx` | converted to HTML, edited in TipTap | `.docx`, the original is kept |
| Excel `.xlsx` | a grid | `.xlsx`, the original is kept |
| `.csv` | a grid | `.csv` |
| PDF, images | a viewer | read only |

When an agent must read a PDF, a Word or an Excel file, the server extracts the text and gives it the text.

## SPACE.md

It is the pocket memory of the Space. ADES SYSTEM keeps it up to date:

```md
# Site
Projet : Orbite · Type : Coding

## Objectif et règles
Un site vitrine d'une page. Pas de framework.

## Chiffres
- Fichiers : 12
- Missions récentes : 4

## Journal
- 2026-12-14 10:32 · THREE-Site · terminé · Ajouter la page Tarifs

## Notes
Tout ce qui est écrit ici n'est jamais réécrit par ADES SYSTEM.
```

The sections are: goal and rules, figures, log, notes. What you write under Notes is never rewritten by ADES SYSTEM. An agent entering the Space reads this file and knows where it is, what is expected and what has already been done.

## Adding a new Space type

That is the reason for this split. A Space type = **a file format + an editor that can open it**. The folder, agents, missions and history already exist.

| Planned type | Format | Editor considered |
|---|---|---|
| Audio | `.wav`, `.mp3` | WaveSurfer |
| Data | `.csv`, `.parquet` | DuckDB WASM |
| 3D | `.glb` | Three.js |

These three are not built.
