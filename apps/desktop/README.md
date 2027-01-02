# ADES SYSTEM desktop application

A native application for Windows, macOS and Linux, written in Rust (Tauri 2). No terminal, no Docker, no Python.

- `../engine`: the engine (axum). It listens on `127.0.0.1` only and serves the interface and the API.
- `src/main.rs`: starts the engine and opens the window. The page has no access to native functions.

## Status

The engine is being ported from `../api` (Python). The Docker version still runs the Python engine.

| Ported | Not ported yet (those routes answer 501) |
|---|---|
| Projects list, subscription detection | Self-hosted sync |
| ONE and OneBot: talk, act, create a project, brief, import a folder or GitHub repository | Lookout |
| Spaces, files, versions, trash, upload, restore points | |
| Models: Claude Code, Codex, API key from the Vault. Model store, tool connections, skills, Vault (local, Infisical, OpenBao) | Images sent to Claude Code, semantic search (Qdrant, Meilisearch), Tartaros sandbox |
| Agents: TWO, THREE, FOURTH, verification, FIVE judge, project memory, learning, resume after restart | |
| Missions history, facts, links, "stable" validation, protection, review | |
| Preview, table view, reading and writing Word and Excel, reading PDF, terminal, voice | |
| Knowledge pages, their links, publishing the docs (Vercel, or a local address) | |
| Publishing a code Space online (GitHub, Vercel, Render) | |
| TWO multi-step plans between Spaces, events (Styx), "to review" when a source changes | |

Word documents rewritten by the Rust engine keep titles, paragraphs, bold, italic, underline, lists and tables, not images. The first original is kept in `.originaux`.

Images attached to a message are not sent to Claude Code yet. Only the subscriptions chosen on the first
screen are used.

## Build

The interface is embedded in the program, so it must be built first.

```bash
cd apps/demo && npm ci && npx nuxt generate
```

```bash
cd apps && cargo test -p ades-engine
```

Compare both engines on the same requests, agents included (a fake Codex answers, no real model):

```bash
cd apps && <python with apps/api requirements> engine/parity.py
```

```bash
cd apps/desktop && npx @tauri-apps/cli@2 build
```

Installers land in `apps/target/release/bundle/`. Linux needs the WebKitGTK 4.1 development packages.
The `Desktop application` workflow builds all three systems. Installers are not signed: Windows and macOS
warn on first opening.
