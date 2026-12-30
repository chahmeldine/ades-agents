---
title: "Decision history"
order: 2
---

# Decision history

The [Changelog](/produit/changelog) says what changed. This page says why, and what was ruled out. It is there so the same debate is not held twice.

## The name ADÈS

ADÈS is an agentic OS. The six names of the [component list](/architecture/nomenclature) identify responsibilities and describe how they fit together. Technical options are decided by what the architecture needs.

## The main stages

```mermaid
timeline
  title ADÈS, from idea to today
  section April - November 2026
    Design : Concept : Agent architecture : Memory and Store : Interactive mock-up
  section 9 - 10 December
    The full loop : Agent harness : Real Spaces : Vault : Project import : First release online
  section 11 December
    Comfort : Voice : Images in the discussion : One model per weight : Mock-up export
  section 13 - 14 December
    Transparency : Tokens per mission : Stats on real missions
  section 16 December
    Opening up : GitHub and CI : Documentation online
```

## Product decisions

### Local first, Cloudflare for the site and storage

*18 December 2026.* **The situation.** We wanted to open ADÈS to others without paying for a server. Cloudflare has a free offer (Pages, DNS, HTTPS, R2 with a quota), but its free Workers limit processor time to 10 ms per call, and Cloudflare Containers has no free tier (Workers Paid plan, $5 a month, plus usage). One Docker container per person needs a machine with Docker.

**The decision.** ADÈS runs locally with `docker compose`, with no server to pay for. Cloudflare hosts the site, documentation, demo, domain name and R2 storage. The hosted SaaS waits for users or budget.

**Why.** The only zero-cost path that already works. R2 is file storage: it holds files, media and backups, but live databases (SQLite, OpenBao, Qdrant, Meilisearch) stay on a real disk.

**Ruled out.** A VPS right away (no budget wanted). Rebuilding the backend "serverless" in Workers: a heavy rewrite, with no guarantee of staying free in use.

**Hidden storage and Vault.** Each ADÈS account gets, with nothing to do, an OpenBao space for its secrets and an isolated R2 space (folder and key limited to it) for its files. Cloudflare only creates accounts for others under a partner contract: isolation therefore comes from limited keys inside a single Cloudflare account, the operator's. With no Cloudflare configured (local use), files stay on disk. A person can connect their own secret manager by hand (Infisical, done) or their own storage source (Google Drive, local folder, another S3).

**Not built yet.** Hidden R2 storage, manual choice of source, a synchronised local folder in the Google Drive way (desktop app, conflict rule to be set), and for the SaaS: OpenBao unsealing by cloud KMS, backups, server.

### Every task has a duration, attempts and a total

*18 December 2026.* **The decision.** A task keeps its creation date and time, every state change to the second, and its tokens **per attempt** then in total, from creation to approval. A task redone three times at 2,000 tokens shows 6,000 tokens, with the detail of each attempt. Durations read in hours, not days.

**Why.** To see what was expensive and how long it takes.

**For later: the Lab.** Replay a finished task with a cheaper model and compare cost and number of attempts, to know whether the lighter model is enough. Not built: it needs restoring the state before the task (possible for versioned artefacts, not for everything) and a reliable quality judgement (THREE's check can be the base).

### A hierarchy rather than a swarm of agents

**The situation.** Most multi-agent systems let agents talk to each other freely.

**The decision.** Four levels, and communication only from one level to the next.

**Why.** You can then answer "who decided this?", give each level a model of its size, and stop one branch without stopping the rest.

**Ruled out.** The swarm where everyone talks to everyone: impossible to explain to a non-technical person, and costly.

*Since 20 December, two more levels exist, FIVE (judge) and SIX (no model): see [The agents](/architecture/les-agents).*

### ONE advises, it does not execute

**The decision.** The most powerful agent is also the one with no tool to act on projects. TWO runs each project.

**Why.** ONE sees every project. Also giving it the right to act would make it the single point of failure of the whole account.

### Whoever produces does not review itself

**The decision.** Every Space mission has a worker (FOURTH) and a verifier (THREE), then human approval.

**Ruled out.** Self-assessment by the same agent: it costs nothing and proves nothing.

### "Token", not "jeton"

*14 December 2026.* **The decision.** The French interface says "token" for model tokens. "Jeton" remains for access tokens (GitHub, Hugging Face).

**Why.** It is the word people see on their invoices and at their providers.

### Count the tokens of every task

*13 December 2026.* **The situation.** With a subscription, the cost in euros is 0. The euro no longer said anything about what an agent consumes.

**The decision.** Each agent records tokens read, tokens written, model and tools, per mission.

**What it opens.** Replaying a task later with a lighter model, to see if it manages.

**Ruled out.** A "cost per day" chart in euros: it would be flat.

## Security decisions

### Agents have no terminal

*10 December 2026.* **The situation.** The simplest way was to give agents a shell and filter what it prints.

**The decision.** No shell. They have file tools locked inside their Space folder. The interface terminal is reserved for the human.

**Why.** A free command can print a secret encoded, in base64 for instance, and pass through any masking.

**What we lost.** A coding agent does not run the project tests itself. THREE reviews the diff.

### One branch per mission

**The decision.** The coding agent works in a `git worktree`, a second working copy of the repository, on branch `acrom/<mission>`.

**Why.** The user's folder is never touched, and refusing work amounts to not merging a branch.

### Deploying is a human button

**The decision.** No agent has a deployment tool. "Deploy" is handled by the server, after a Yes from the person.

**Ruled out.** Exposing to agents a "run with these secrets" tool.

### A single knowledge Space per project
At first a project could have several Knowledge Spaces. Ruled out: Cherif wants one single place for all the project information. It does not replace the Spaces that produce: the logo stays in Design, the contract in Office. Knowledge cites them.

### Protection follows the Space, not its type
At first Legal and Finance were Space types protected by default. Ruled out: a rule tied to a type name covers neither a contract filed in a documents Space nor a price in a code Space. Protection is now a setting the person chooses, on a Space, a file or a fact, against reading, writing or both. The ten types describe a work environment, not rights.

### OneBot acts only if you asked
OneBot is ONE, shown as an assistant that acts. It never turns on by itself, sees only the ADÈS window, and its guard rails are in code rather than in the instruction given to the model: a command whose target changed is not executed, anything leaving ADÈS or not reversible waits for your agreement, restoring stays a human gesture. Ruled out: seeing the computer screen, driving mouse and keyboard, a system-level voice (other scope, other risks). Wispr Flow is not used: paid and closed. Voice goes through a recognition model of choice, which leaves local Whisper as an option.

### Restore points before the irreversible
A deletion by an agent should not be final. Each point is taken before the action, per Project or per Space, and a restore can itself be undone. Secrets are not included.

## Technical decisions

### A vertical demo on SQLite before the target architecture

*10 December 2026.* **The situation.** The decided architecture was NestJS + FastAPI + Postgres. We needed to know quickly whether the product stands up.

**The decision.** A full slice in Nuxt + Nitro + SQLite, with the model, Vault and database behind replaceable interfaces.

**Why.** You learn more from a whole journey that works than from three half-connected services.

**The price.** Migration will be needed. It is accepted, and that is why the interfaces exist.

### Spaces are real folders

*10 December 2026.* **The decision.** `~/Acrom/<Project>/<Space>/`, with a `SPACE.md`.

**Why.** If ADÈS disappears, the files remain, readable with any software.

**Ruled out.** Storing files in the database.

### A plug-in for Figma

*10 December 2026.* **The situation.** The `.fig` format is closed.

**The decision.** A small plug-in running inside Figma, with no network, writing a file ADÈS can read.

### Docs and CI rather than Grafana

*16 December 2026.* **The situation.** Tests had to be made visible.

**The decision.** Each test shows in the GitHub Actions summary, and the [Tests page](/architecture/tests) explains what is covered.

**Ruled out.** Grafana Cloud: a production monitoring tool, with one more account, to show information CI already has.
