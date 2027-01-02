---
title: "Features"
order: -1
---

# Features

Every ADES SYSTEM feature, always with the same four questions:

- **What it is for**: what the person can do.
- **Why**: the problem it solves.
- **How to check**: what you must observe to say "it works".
- **Automated test**: whether there is one (details in [Tests](/architecture/tests)).

The interface is in French; button names are given as they appear, with their meaning.

## Overview

```mermaid
flowchart LR
  subgraph P["Start"]
    a["Describe a project to ONE"]
    b["Import a folder"]
    c["Paste a GitHub repository"]
  end
  subgraph W["Work"]
    d["Talk to TWO"]
    e["Spaces: code, design, documents"]
    f["Edit by hand"]
  end
  subgraph C["Control"]
    g["History"]
    h["Stats and tokens"]
    i["Vault"]
  end
  subgraph S["Ship"]
    j["GitHub"]
    k["Site online"]
  end
  P --> W --> C --> S
```

## Starting a project

### Create by talking

**What it is for.** Describe an idea to ONE. It asks its questions, then prepares the project: Brief, starting documents, design system, desktop and mobile mock-ups, a first site and a small API.

**Why.** The blank page is where people give up. Correcting a first version is easier than inventing one.

**How to check.**
- After "Créer le projet" (Create the project), it appears in Projects with its Spaces.
- The folder `~/Acrom/<Project>/` exists on disk, with its `BRIEF.md`.
- The Design Space opens on the mock-ups.

**Automated test.** No, checked by hand with a real model.

### Import an existing project

**What it is for.** Give a folder path, a zip or a GitHub link. ADES SYSTEM reads the project, files the content into the right Spaces and fills the Brief.

**Why.** Nobody starts from zero. A tool that only works on projects created inside it is useless on day one.

**How to check.**
- The original folder is not modified: ADES SYSTEM works on a copy.
- No `.env`, key or `node_modules` was copied.
- A Brief field with no source in the files stays empty instead of being made up.

**Automated test.** Partly: reading GitHub and GitLab addresses (and refusing other hosts), and the analysis only extracting key names.

## Working

### Talk to TWO

**What it is for.** One conversation per project. You ask, TWO hands to the right Space and reports back. You can attach files, paste images or dictate.

**Why.** You should not need to know which agent to call. You talk to the project lead.

**How to check.**
- A text request goes to the documents Space, a code request to the Coding Space.
- The mission appears in History with the agent's name.

**Automated test.** Yes, with a simulated model: the journey TWO → Legal → approval → Coding is played in full.

### OneBot: speak, and it does

**What it is for.** Give an order aloud or by keyboard and see it executed in ADES SYSTEM: write a note, open a file, correct a value, ask TWO something.

**Why.** A project is driven faster by saying it than by clicking. But an assistant that acts must stay under control: you turn it on, you cut it, and you approve anything that cannot be undone.

| Mode | What it does |
|---|---|
| Act | executes what is reversible, prepares the rest |
| Simulate | says what it would do, touches nothing |
| Guide | shows where to click, touches nothing |

**How to check.**
- Ask "delete the note": OneBot does not delete, it proposes, and the file goes to the bin only after your **Valider** (Approve).
- The **Arrêt** (Stop) button is visible while it is on. After stopping, no command goes through.
- OneBot sees only the ADES SYSTEM list of Spaces, files and facts, never the computer screen or a secret.
- Every command is a mission in History.

**Automated test.** Yes, with a simulated model: target missing from the map or changed in between, repeated command, approval, emergency stop, simulation and guide modes. Not yet tried with a real language model.

### Restore points

**What it is for.** Go back to an earlier state of the whole project or of a single Space.

**When a point is taken.** When OneBot is turned on, before a deletion, every week (adjustable), and when you click **Sauvegarder maintenant** (Save now).

**How to check.**
- Restoring first takes a "before restore" point: a restore can be undone.
- A sent email or a release cannot be undone: the panel says so.
- `.env` files and keys are neither copied nor overwritten.

**Automated test.** Yes. How long old points are kept: not decided yet, nothing is deleted.

### Project memory

**What it is for.** TWO and THREE know the whole project: what is in the files, confirmed facts, decisions. Spaces pass data to each other by reference, without copies.

**Why.** If a logo or a price changes in one place, the invoices, site and signatures referring to it follow. You declare nothing: the values are read in the documents.

**How to check.**
- Write `Price: €129` in a document: within a minute, the fact is in its "Facts" tab.
- Change that price: the files an agent made from it get the new value by themselves, without a token when they had copied it. When a sentence has to be rewritten, a task is created.
- A value an agent adds itself, without it being in a document, stays "to confirm".
- Remove a fact: its references appear broken.
- Write an invoice with its number, client and total: its "Facts" tab shows the invoice and the client, each with its identifier.
- Write a second invoice for a client with the same name and nothing else in common: "To review" asks whether it is the same one.

**Automated test.** Yes, with a simulated model. Search by meaning covers files only.

### Spaces

**What it is for.** Split a project into work areas, each with its tool.

![The Spaces of a sample project](./assets/spaces.webp)

| Space type | What you see | What agents do there | State |
|---|---|---|---|
| Office | Word, Excel, PDF, PowerPoint, Markdown | writing, legal, budget | built |
| Knowledge | the graph of the notes, then pages with links | keep the project knowledge, cite other Spaces | built: created with the project |
| Coding | the applications and the repository, then code editor, terminal and browser for each one | code on a dedicated branch per mission | built |
| Design | canvas: boards, layers, curves, shape merging, prototype, export; a separate editor for SVG files | mock-ups, illustrations, visual review | built |
| Image | rotate, flip, crop, light and colour, filters, layers, Photoshop files | visuals, retouching, generation with your image API | built; Photoshop masks and effects are not redrawn |
| 3D | model, sliders, materials, measures, code, export | Sculta scripts that give a model | built; no animation |
| Movie | media, player, timeline, titles, fades | cuts, order, titles, music | built |
| Audio | tracks, volume, left and right, effects, export | editing plans | built |
| Communication | mailbox: receive, write, reply, signatures, import | drafts and replies; an address you never gave waits for your yes | built; tried with fake mail servers only |
| Custom | a page to use as an interface, next to the browser | business tools | tailor-made widgets are not built |

Every Space opens on its **home page**: a summary counted on its real files, then the files to open. Knowledge opens on its graph and Communication on its mailbox. In Coding, Office and Custom the home page is a first tab that cannot be closed.

### The overview of a project

![The overview: ten Spaces as cubes, linked to Knowledge](./assets/ensemble.webp)

**What it is for.** See at a glance how the Spaces work together.

- Each Space is a cube, with Knowledge at the centre. Clicking a cube opens the Space.
- Each dot is a real mission. Inside a cube, it works in its own Space. Between two cubes, it has read files from another Space. White, it waits for you or is stuck.
- A violet link with an arrow is a real exchange of files, and its direction. Hovering a dot says which task, who, when, and where it read.

**Automated test.** Yes for the placement and the routes of the links.

### What the Spaces look like

| Office | Design |
|---|---|
| ![Folders and documents](./assets/office.webp) | ![Mock-ups of a shop](./assets/design.webp) |
| **Image** | **3D** |
| ![A photo being adjusted](./assets/image.webp) | ![A pair of headphones](./assets/3d.webp) |
| **Movie** | **Audio** |
| ![Video montage](./assets/movie.webp) | ![Tracks and effects](./assets/audio.webp) |
| **Communication** | **Custom** |
| ![The mailbox](./assets/communication.webp) | ![A shop next to its automation page](./assets/custom.webp) |

### Coding: one tab per application

![An application open with its editor, its terminal and its browser](./assets/coding.webp)

**What it is for.** See the applications of the Space, their type and the connected repository, then work on one at a time.

**How to check.**
- Clicking an application opens its tab: the explorer shows only its files, the terminal starts in its folder, and the browser shows only its page.
- Coming back to the tab brings back the file you had open.
- A Space has one connected repository, which can hold several applications.

**Automated test.** Yes for the tabs, the types and the starting folder of the terminal.

### Orpheus, the pilot mode, and dictation

**What it is for.** Click the head of TWO or THREE and speak: it drives the screen. Sending, publishing, deleting or approving waits for your yes, and one click stops it. [How Orpheus works, and on which tools](/architecture/orphee). `Ctrl + Shift + Space` dictates into any field.

**How to check.** Dictation works with the network off, once installed (about 200 MB, at the first use). On a Mac, the browser dictation is used instead.

**Automated test.** Yes for the rules; not tried with every model.

### The Knowledge Space

![The graph of the project notes](./assets/knowledge.webp)

**What it is for.** It is a Notion for the project, readable from ADES SYSTEM. It structures and gathers all the project information: design, software architecture, legal information, lore (with several sections if there are several), social networks and stats, changelog and history. There is only one per project, created with it. The project's "Documentation" menu opens it.

**How it fills.** It takes what the other Spaces know: their harness (goal, rules, files, approved values), their history and their stable files. It updates **by itself**: as soon as a Space finishes some work, and as soon as a file becomes stable. Nothing to click. It also takes the social links and stats given by Communication-type Spaces. Collection:
- THREE-Knowledge leads it, and it is the one writing in the Space.
- The work is done by a **SIX** agent, with no model: it reads and copies, it never judges.
- Each collection is a traced mission. The pages created are drafts: nothing becomes stable without you.

Pages created, filed by section (a folder):
| Page | Content |
|---|---|
| `Spaces/<name>.md` | The harness of each Space |
| `Réseaux et stats/<name>.md` | The harness of Communication Spaces: social links, stats |
| `Historique.md` | The missions of TWO and the Space leads |
| `Changelog.md` | What became stable, day by day |
| `Design/Charte-de-marque.md` | The brand charter, if a Space keeps one (it cites the file, so it stays up to date) |
| `Interfaces/Contrat-d-interface.md` | The routes of the project's OpenAPI description, if there is one |

What you write below the automatic block of a page is never erased. If you take a page over by removing the block, collection no longer touches it. You create your own sections by creating folders (for instance `Lore/`).

**The editor.** A Markdown editor. To link two files, write `[[file name]]` (or `[[name|shown text]]`). Ctrl+click a link to open the target. Under the editor: what the file cites, what cites it, what is still to create (one click creates it), and the link graph. A file can also cite a value of another Space with <code v-pre>{{space:file#fact}}</code>: it always shows today's value.

**Publishing.** The **Publier la documentation** (Publish the documentation) button asks where to put it online, then gives you the address to share with people outside ADES SYSTEM. ADES SYSTEM collects first, so the documentation is up to date. `[[…]]` links become page links, sections become menu groups. Your action is the approval: nothing leaves by itself.
- **ADES SYSTEM address**: ADES SYSTEM serves the documentation itself, read-only, at a secret address of your instance. Nothing to configure, but the address is reachable from outside only if your instance is. Republishing keeps the same address. It is the only address the gate lets through without sign-in.
- **Vercel**: ADES SYSTEM sends the sources of a VitePress site to Vercel with the Vault key, and Vercel builds it.

**What is not published.** A Space, file or value protected against reading is neither collected nor published. A value that cannot be resolved becomes "[non publié]" (not published). A secret pasted in a file is masked.

**How to check.** Have another Space finish some work: the pages appear in the sections, and the SIX mission and its THREE mission appear in History. If there is nothing new, no mission is created. Protect a Space against reading: its page, charter and history and changelog lines leave Knowledge immediately, and are not published. What you had written by hand in those pages stays, but does not go out. Write `[[other]]` in a file: "Cite" (Cites) shows it, and in the other file "Cité par" (Cited by) does too.

**Not yet.** Vercel has not been tried with a real account (tested with a simulated response). The ADES SYSTEM address is tested server side, but not end to end behind the Docker gate. No way to withdraw a published documentation. Documentation already published before a protection stays online until you republish. When a project is created, ONE still writes the first documents (specifications, technologies, deployment) in the Knowledge Space: not settled. No file suggestions when typing `[[`.

There is no "Legal" or "Finance" type: they are Office-type Spaces that you set as you wish (see Protecting).

### Protecting a Space, a file or a value

**What it is for.** Hide or lock what must not move. Any Space, file or fact can be protected **against reading**, **against writing**, or both.

| Protection | Effect |
|---|---|
| Read | other Spaces do not see it: no search, no reference, no TWO plan |
| Write | nothing becomes stable without you; an agent wanting to change a protected fact proposes it, the value does not move before your decision; OneBot asks for your approval |

**Where to set it.** For a whole Space: Specs tab, two checkboxes. For a file or its values: the **Protection** button in the file bar. Only the person sets protection, from the interface: an agent cannot lift its own. The most restrictive wins: a protected value in an open Space stays protected.

**How to check.**
- Protect a file against reading: from another Space, search no longer finds it.
- Protect a fact against writing: an agent proposing another value sees it put on hold.
- An old Legal or Finance Space stays protected until you untick the boxes.

**Automated test.** Yes, with a simulated model. This change adds two checkboxes to the Specs tab, a button to the file bar and ten types to choose for a new Space.

**Why.** A lawyer and a developer have neither the same tools nor the same rights. Neither do their agents.

**How to check.**
- Each Space is a real folder: what you see in ADES SYSTEM is what is on disk.
- A Design agent cannot modify a file of the Coding Space.

**Automated test.** Partly: confinement of file tools, and canvas tools.

### Editing by hand (the glass box)

**What it is for.** Open what an agent produced and change it yourself: text, code, a spreadsheet cell, a mock-up layer.

**Why.** If the only way to fix a comma is to ask an AI again, the tool becomes a prison.

**How to check.** Change a file produced by an agent, reload the page: the change is there, and it is the same as on disk.

**Automated test.** No, checked by hand.

### Taking over a Figma or Adobe XD mock-up

**What it is for.** Import an `.xd`, or a Figma project through a small provided plug-in. Boards, shapes, texts and images arrive on the ADES SYSTEM canvas.

**Why.** Mock-ups already exist elsewhere, sometimes for years.

**How to check.** The boards have the same number and dimensions as in the original file. Tried on a real mock-up of 74 boards.

**Automated test.** Yes: XD import and Figma export, including refusing a file that is not one.

### Agents that draw

**What it is for.** In a Design Space, three agents share the work: a Producer (texts, mock-ups), an Illustrator (images) and an Observer (who looks at the result).

**Why.** Generating an image and judging an image are neither the same job nor the same model.

**How to check.** Ask "tidy up the boards": they are aligned with their content, and an original copy is kept.

**Automated test.** Yes for the canvas tools. No for image generation.

## Controlling

### Approve or refuse

**What it is for.** When work needs your agreement, it shows in the conversation with two buttons.

**Why.** The agent prepares, the person decides. That is the difference between delegating and submitting.

**How to check.**
- While the document is not approved, the Coding Space refuses to integrate it.
- After a coding agent's work, the `main` branch has not moved.

**Automated test.** Yes.

### History

**What it is for.** Find every mission again: request, agent, model, tokens read and written, tools called, result. One click opens the file at the changed line, or the mock-up on the changed element.

![The History of a project: each mission, its agent and who asked for it](./assets/historique.webp)

The **En direct** (Live) page shows the same mission while it runs, from the request to your approval:

![A mission step by step: request, distribution, production, check, your approval](./assets/en-direct.webp)

**Why.** "What did it do while I was away, and what did it cost me?"

**The task sheet.** Clicking a line opens what the task produced (artefact or fact), in its Space. The arrow at the right of the line opens its sheet (the "Ouvrir dans le Space" (Open in the Space) button also leads to the output). It shows:
- the **timeline**: each step with date and time to the second (created, submitted for check, refused, redone, checked, approved) and elapsed time since the start, in hours, minutes and seconds;
- one line per **attempt**: start, end, duration, tokens read and written, verdict (refused with its reason, or approved);
- the **task total**: duration, tokens and cost, all attempts and sub-missions (ONE, TWO, THREE, FOURTH) added up; the number of times the person answered a question.

Times are recorded in UTC to the millisecond and shown in local time.

**How to check.** Make a request, open History: the line is there with its tokens. Click: you arrive on the right file.

**Automated test.** No, checked by hand.

### Stats

**What it is for.** See per project the tokens consumed, models actually called, tasks per day, per Space and per agent, average duration.

**Why.** To know which task could go to a lighter model.

**How to check.** The totals match the sum of the History missions. Sample projects with no real mission still show the mock-up figures.

**Automated test.** No, checked by hand.

### The Vault

**What it is for.** Store keys and passwords, at account or project level. ADES SYSTEM uses them for you; agents never see them.

**Why.** Anything a model reads can come out in its answer. The only sure way not to leak a key is not to give it.

**How to check.**
- The Vault list shows names, never values.
- A command that would print the secret shows it masked: `***NAME***`.

**Automated test.** Yes, on Linux and Windows.

## Choosing your tools

### The Store

**What it is for.** Add models (subscription, API key, aggregator), skills (`SKILL.md` files, from a catalogue or a GitHub address) and tools (MCP server, API key).

**Why.** The best model changes every three months. ADES SYSTEM must depend on none.

**How to check.** Assign another model to an agent level, make a request: History shows the new model.

**Automated test.** No. A tool connection is not yet tested with the service.

## Shipping

### Going live

**What it is for.** Write "déploie" (deploy). ADES SYSTEM asks for confirmation, then pushes the code to GitHub (private repository), puts the site on Vercel and the API on Render, and files the addresses in Links.

**Why.** A project that stays on a computer is not finished. But going live is irreversible: so it is always a person who decides.

**How to check.** The three addresses respond. Every use of a key is logged.

**Automated test.** No. Tried for real on 10 December on a bakery project.

## Planned

The features decided for V1, with their current state, are in the [V1 roadmap](/produit/roadmap).

| Feature | State |
|---|---|
| Fine-grained roles (TWO on a project, THREE on Spaces) | planned: self-hosting already has accounts, the ONE level and shared teams |
| Search by meaning over the whole project (Qdrant, Meilisearch) | specified; project memory exists without these services |
| OneBot: create or delete a Space, use a secret, hands-free mode | not built |
| Decision model to judge the risk of a OneBot command | not wired: an offline rule decides |
| Mail Space, custom Spaces | in the mock-up, not wired |
| Agent marketplace | later |
