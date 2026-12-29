# ADÈS desktop application

A native application for Windows, macOS and Linux, written in Rust (Tauri 2). No terminal, no Docker, no Python.

- `../engine`: the engine (axum). It listens on `127.0.0.1` only and serves the interface and the API.
- `src/main.rs`: starts the engine and opens the window. The page has no access to native functions.

## Status

The engine is being ported from `../api` (Python). Ported: the project list, and subscription detection
(Claude Code, Codex, Antigravity). **Every other route answers 501**: agents, missions, Spaces, Vault and
history do not work in the desktop application yet. The Docker version still runs the Python engine.

## Build

The interface is embedded in the program, so it must be built first.

```bash
cd apps/demo && npm ci && npx nuxt generate
```

```bash
cd apps && cargo test -p ades-engine
```

```bash
cd apps/desktop && npx @tauri-apps/cli@2 build
```

Installers land in `apps/target/release/bundle/`. Linux needs the WebKitGTK 4.1 development packages.
The `Desktop application` workflow builds all three systems. Installers are not signed: Windows and macOS
warn on first opening.
