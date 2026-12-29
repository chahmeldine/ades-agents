# ADÈS desktop application

A native application for Windows, macOS and Linux, written in Rust (Tauri 2). No terminal, no Docker, no Python.

- `../engine`: the engine (axum). It listens on `127.0.0.1` only and serves the interface and the API.
- `src/main.rs`: starts the engine and opens the window. The page has no access to native functions.

## Status

The engine is being ported from `../api` (Python). The Docker version still runs the Python engine.

| Ported | Not ported yet (those routes answer 501) |
|---|---|
| Projects list, subscription detection | Skills |
| ONE: talk, create a project, brief, import a folder or GitHub repository | Memory, learning, skills, TWO multi-step plans |
| Spaces, files, versions, trash, upload | Lookout, Styx, knowledge, snapshots |
| Models: Claude Code, Codex, API key from the Vault. Model store, tool connections, Vault (local, Infisical, OpenBao) | Voice, sync, publishing, terminal |
| Agents: TWO, THREE, FOURTH, verification, FIVE judge, resume after restart | Preview, table view, reading PDF, Word and Excel |
| Missions history, facts, links, "stable" validation, protection | |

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
