---
title: "Changelog"
order: 3
---

# Changelog

What changed, in user words. Newest first. The reasons are in the [decision history](/produit/historique).

## January 2027

### 2 January — Version 0.6.4: clients, invoices and quotes
- **Real things**: an invoice, a quote, an insurance and a client now have their own sheet, with a stable identifier such as `client_north-street-records`. It is made from your documents, or written by you in JSON or Markdown.
- **No duplicates**: a client is recognised by company number or email. If only the name matches, TWO asks you.
- **States and dates**: the state, the sending date and the end date are values like the others. An invoice that has been sent no longer changes.
- **ONE**: it reads an exact value in any project, without disturbing an agent.
- **Documentation**: [real things](/architecture/memoire#real-things-a-client-an-invoice-a-quote).

### 2 January — Version 0.6.3: facts find themselves
- **Facts**: nothing to fill in any more. ADES SYSTEM reads the values in your documents and keeps them in a hidden sheet next to each one.
- **Exact reading**: an agent gets a value by its identifier, without asking another agent.
- **Updates**: when a value changes, the files that copied it are corrected without spending a token. Otherwise a task is created.
- **Fix**: in 0.6.2, the interface could fail to display when the history held a task of TWO from a removed project.
- **Documentation**: [how facts work](/architecture/memoire#facts-and-hidden-sheets) and [how Orpheus works](/architecture/orphee).

### 2 January — Version 0.6.2: Orpheus, and a real installer
- **Orpheus**: the pilot mode has a name. Click the head of TWO or THREE, speak, and Orpheus drives the screen for you.
- **Windows installer**: it carries the ADES look, in English and in French, with the ADES icon.
- **History**: a task led by TWO is now shown under the name of TWO.
- **Licence**: ADES SYSTEM is free software under the GNU AGPL-3.0.
- **Website**: it opens in English; the diagrams build from ONE downwards, the history is the real screen, and the site and this documentation have their icon.

### 2 January — The interface in English, a real photo editor
- **English**: on a computer that is not set to French, the interface is now in English. What you and the agents write is left as it is. A few messages from the engine are still in French.
- **Image**: icons instead of words to rotate, flip and crop. A panel to adjust light, colour, white balance and texture, on the whole picture or on one area, with automatic adjustment, nine filters and a before/after comparison.
- **Office**: folders open in the side panel as they do in Knowledge, with a breadcrumb above the document and folder cards on the home page.
- **Custom**: a page opens as an interface you can use, next to the browser. One click shows its code.
- **Screenshots**: a new example project, Luciole, on the website and in this documentation.

### 2 January — Real screens, real technologies, sources credited
- **Documentation**: the old mock-up pictures are replaced by screenshots of the application, one per Space.
- **Technologies**: the pages now say that the desktop application and its engine are in Rust. Python, FastAPI and LangGraph are the server version.
- **Open source software**: every project ADES SYSTEM uses is [credited with its licence](https://github.com/chahmeldine/ades-system/blob/main/THIRD-PARTY.md). The next installers will carry the full licence texts.

### 2 January — Version 0.6.1: the product is called ADES SYSTEM
- **New name**: ADES SYSTEM replaces ADÈS in the application, the installers, the website and this documentation. Your projects and settings stay where they are.
- **Website**: it presents the application with real screenshots and offers the installers for Windows, macOS and Linux.

### 2 January — Version 0.6.0: every Space has its real tool
- **Overview of a project**: the Spaces are linked cubes with Knowledge at the centre. Each dot is a real mission; a violet arrow shows a real exchange of files.
- **Every Space opens on a home page**: what it contains, counted on its real files. In Coding, each application has its card with its type (Nuxt, Python, website…) and opens in its own tab, with its editor, its terminal and its browser.
- **Design**: curves, shape merging, gradients, non-destructive crop and eraser, keyboard shortcuts. SVG files open in their own editor. Figma projects come in from their link.
- **Image**: Photoshop files open with their layers.
- **Movie**: an editing studio with media, player and timeline. **Audio**: tracks, volume, left and right, effects, export.
- **3D**: a script gives a model, and its numbers become sliders.
- **Communication**: a full mailbox with signatures, and import from Thunderbird, `.eml` or `.mbox`.
- **Knowledge**: the graph is the home screen; pages are filed by themselves (Tech, Design, Office, Media, Characters), with a breadcrumb and a preview in place.
- **Coding**: one Git branch per mission. Agents never write on `main`.
- **Browser widget**: a real Chrome or Edge window inside the Space, which the agent can drive. Sending a form waits for your yes.
- **Pilot mode**: click the head of TWO or THREE, speak, and it drives the screen. **Dictation** runs on your computer (Windows and Linux).
- **Agents page**: the hierarchy of each Space, with a sheet per agent to change its model and its skills.
- **Vault**: two squares, secrets and logins.
- Creating a project by hand is removed from the screen for now: a project is created with ONE.

## December 2026

### 23 December — One-command install and documentation in English
- ADÈS installs with one command: see [Self-hosting](/architecture/installer-chez-soi).
- The documentation and the README are now in English. The application stays in French.

### 23 December — Sandboxed terminal (prototype)
- Optionally, the terminal of a Coding Space runs each command in a **throwaway sandbox** (Tartaros): no network access except the domains you allow, with limited memory and duration. Changed files come back into the Space. Off by default: see [component names](/architecture/nomenclature).

### 20 December — The Knowledge Space and the FIVE and SIX levels
- Every new project has a **Knowledge Space**, a Notion for the project, replacing the Office-type "Documentation" Space. The project's **Documentation** menu opens it.
- **It fills itself from the other Spaces**, as soon as a Space finishes some work or a file becomes stable. It gathers their harnesses, the history, the changelog, the brand charter, the interface contract, and the social links and stats of Communication Spaces, filed by section. Spaces protected against reading are never in it.
- **It can be published**: the "Publier la documentation" (Publish the documentation) button asks where: at **the ADÈS address** (ADÈS serves the documentation itself) or on **Vercel** (VitePress site). An address to share with outside people. The gate lets only this address through without sign-in.
- A Markdown editor with **`[[…]]` links**, incoming and outgoing links, files still to create and a **graph**.
- **SIX** exists: the agent with no model that does the collecting, with THREE-Knowledge as lead and verifier. **FIVE** appears in the Store levels and can be given a model, but no agent uses it yet.
- This change adds a band under the Knowledge Space editor (Publish button, links, graph), a FIVE line in the Store levels, and changes the Documentation menu and the Space list of a new project.

### 19 December — Ten Space types and protection of your choice
- **Ten types** to choose from for a new Space: Office, Knowledge, Coding, Design, Image, 3D, Movie, Audio, Communication, Custom. "Administratif" becomes Office, "Graphic" becomes Design, "Mail" becomes Communication; existing projects still open. Image, 3D, Movie, Audio, Knowledge, Communication and Custom do not have their visual tool yet: their agents work on files.
- **No more Legal or Finance type**: they are Office-type Spaces. Protection no longer depends on the type: **any Space, file or value** can be protected against reading, writing, or both. Specs tab for a Space, Protection button for a file and its values. An old Legal or Finance Space stays protected until you untick it.
- This change adds ten choices to the "New Space" menu, two checkboxes in the Specs tab and a Protection button in the file bar.

### 19 December — OneBot, restore points and voice
- **OneBot**: a button at the bottom right. You turn it on yourself, choosing **Act**, **Simulate** (it says what it would do) or **Guide** (it shows, touches nothing). It writes, reads, opens a file or asks TWO, inside the ADÈS window only. Deleting, sending or touching a protected Space waits for your agreement. The **Stop** button cuts everything, at any time (Escape twice too). This change adds a button to the mock-up.
- **Restore points**: the whole project, or a single Space. A point is taken when you turn OneBot on, before every deletion, once a week, and when you ask. Restoring first takes a "before restore" point: you can undo a restore. Keys and `.env` files are never copied.
- **Voice**: the microphone sends your voice to the recognition model the administrator chose, for instance Whisper installed on their computer; otherwise it is the browser dictation. The panel says whether sound stays on the computer.

### 19 December — Project memory and references
- **TWO and THREE find what is in the project**: files, facts, decisions. Values spotted in files you give TWO become facts "to confirm".
- **A fact is a fact only once confirmed**: by you, or by an agent that did not write it. A different value proposed for a confirmed fact waits for your decision.
- **Live references**: <code v-pre>{{path#fact}}</code> in a document shows today's value. If the logo or a price changes, everything referring to it follows.
- **"To review"**: when a source changes, what depends on it is flagged, with no arbitrary delay. A button lists what is waiting for you in the Space. This change adds states and a button to the artefact bar.
- Independent steps of one request run in parallel; a task similar to one already running is not redone.

### 18 December — Detailed history of a task
- The arrow of a task in History opens its **sheet** (clicking the line still opens the output): timeline with date and time to the second, one line per attempt (duration, tokens, verdict), task total with all redos and sub-missions. This change adds a block to the mock-up sheet.

### 18 December — OpenBao vault and idle spaces
- **One ADÈS account created = one OpenBao account, space and token created automatically.** Same email, same password (resynchronised on change). A team has its space; its members have the right to read or edit it, removed with them. Enable: `docker-compose.openbao.yml`.
- **Idle spaces stop** (30 minutes by default, `ACROM_IDLE_MIN`) and restart on the next visit, losing no data. A resting space weighs about 72 MB.

### 17 December — Autonomous by default, Vault per project, ONE talks to TWO
- **ADÈS works on its own**: what THREE has checked becomes stable without your click. You approve only if you asked to ("show me first"), in protected Spaces, or with `ACROM_VALIDATION=manual`.
- **Agents ask you a question** when information is missing or they are stuck, instead of guessing or giving up. Your answer restarts the mission where it stopped.
- **One ADÈS account created = one Infisical vault created automatically** in the ADÈS central vault, with no action. Connecting your own Infisical account remains possible. **Each project is a folder** in the vault; a project key takes precedence over the account key.
- **ONE sends work to the TWO of an existing project** from the home chat, and knows where your projects stand.

### 17 December — ADÈS moves to FastAPI
- The backend is entirely in Python (FastAPI), agents are orchestrated by LangGraph. The interface does not change.
- A mission survives a restart and waits for your approval as long as needed.
- Lighter install: Infisical no longer starts by default. Infisical Cloud, self-hosted Infisical or local encrypted vault, as you choose.
- New page: [How it works](/architecture/comment-ca-marche).
- In teams: a member is read-only or can edit. Terminal and keys stay with the ONE account. History says who did what.
- TWO no longer reads protected Spaces (Finance, Legal).

### 16 December — ADÈS on GitHub, documented
- The code is on GitHub, with CI running the tests of the four applications on every push.
- This documentation is online and updates on every push.

### 14 December — Token total
- History shows the total of tokens consumed, split into read / written.
- ADÈS has its icon in the browser tab.

### 13 December — See what a task costs
- New "Tokens" column in History: tokens read, written and model used, detailed per agent.
- The Stats page counts real missions: per day, per Space, per agent, per model.
- A Space can have several working folders. THREE works in the one that is open.

### 11 December — Voice, images, models
- You can dictate your request and listen to the agent's answer.
- Several images in one message, pasted or added.
- Model choice directly in the discussion.
- One model per agent weight: the largest for ONE, lighter as you go down.
- Three agents in a Design Space: Producer, Illustrator, Observer.
- Drop a zip on TWO: it files the content into the right Spaces.
- Export a mock-up to PNG, JPG, SVG or PDF.
- Full-screen Design Space, simplified toolbars.

### 10 December — The first version working end to end
- **Create a project by talking to ONE**: Brief, documents, mock-ups, site and API.
- **Import a project** from a folder or a GitHub link, with a pre-filled Brief.
- **Real Spaces**: code editor, terminal, browser, design canvas, Word and Excel documents.
- **TWO delegates, THREE reviews, FOURTH produces**, and every mission is traced.
- **Vault**: agents use keys without seeing them.
- **History**: one click on a task opens the file at the changed line.
- **Go live** from the conversation: GitHub, Vercel and Render.
- **Adobe XD and Figma import.**
- **Store**: models, skills and tools.
- Project Settings page: name, description, logo.

### 9 December — The starting point
- Repository created from a home template: Nuxt, NestJS, FastAPI.
- Interactive mock-up and design documents added.

## Before

April to November 2026: product design. Agent hierarchy, memory, Store, interface mock-up.
