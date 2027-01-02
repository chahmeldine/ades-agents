---
title: "V1 roadmap"
order: 1
---

# V1 roadmap

Decided on 29 December 2026. This page lists what V1 must do, and what already exists today.

**The core.** ADES SYSTEM is a work environment installed on your computer, where you connect your subscriptions and tools. Everything sits in one interface, reachable from computer, phone and tablet. Each project has its harness, Spaces, history, missions and Vault.

**V1** is entirely free, with no paid offer. Everyone installs it and plugs in their own models. It works from computer and phone. The cloud version comes later. A site presents the features.

## Where things stand

| # | Feature | Today |
|---|---|---|
| 1 | Desktop application | built, in Rust (Tauri and a Rust engine), for Windows, macOS and Linux; the packages are not signed |
| 2 | Subscription detection | in the desktop application: Claude Code and Codex; Antigravity is only reported as installed or not |
| 3 | Using subscriptions | partial: ChatGPT through Codex, API keys; no Claude Code, no Antigravity |
| 4 | Spend and tokens | partial: tokens and cost per mission and per project; no global page |
| 5 | Model selector | partial: a model per level and a choice in the conversation; no per-agent setting |
| 6 | ADES Connect | partial: access through a Cloudflare tunnel, tried with a fake tunnel only; no end-to-end encryption |
| 7 | Local models and rented compute | partial: Ollama; no rented GPU |
| 8 | Node workflow | built; tried with a fake model only |
| 9 | Browser in Spaces | built: a real Chrome or Edge that the agent can drive |
| 10 | Browser passwords | built: read directly on Mac and Linux, from the exported file on Windows and Firefox |

## 1. Desktop application

First delivery: an application installed directly on the computer, for Windows, Linux and macOS.

## 2. Subscription detection

On the very first visit, before any project:

1. ADES SYSTEM detects the installed tools: Claude Code, Codex, Antigravity.
2. It shows the state of each: connected, not connected or not installed.
3. You choose which ones ADES SYSTEM may use.

## 3. Using your subscriptions

All subscriptions are gathered in one interface. A connected subscription shows all the models it includes, and you pick the model for the task, within your plan limits.

| Tool | Connection |
|---|---|
| Claude | official Claude Code, with your own sign-in |
| Codex | your plan |
| Antigravity | the unmodified tool |
| DeepSeek and others | API key |

Rules:

- The request goes through the official tool, with the chosen model.
- ADES SYSTEM does not modify official tools.
- ADES SYSTEM neither reads nor stores their sign-in tokens.
- ADES SYSTEM does not offer the Claude sign-in itself.
- No sharing or resale of a subscription.

## 4. Spend and tokens

One global summary page of spend and tokens, for APIs and subscriptions.

## 5. Model selector

A small overlay window to change model without leaving your work, from the conversation with the AI or from an agent, whose model is shown and editable.

Every model of every subscription has a weight. Each agent gets a default model matching its own, editable agent by agent.

| Agent | Weight |
|---|---|
| ONE | MAX |
| TWO | XL |
| THREE | L |
| FOURTH | M |
| FIVE | S |
| SIX | no model (code) |

Your choice stays until you change it. An agent never moves on its own to a more expensive model.

## 6. ADES Connect

Access to your installation from anywhere, from V1, iOS and Android included.

Connecting: create an account, scan a QR code, approve the device on the computer.

- The ADES SYSTEM server stays on your machine, switched on.
- Transport through an outbound Cloudflare tunnel.
- A service hosted by ADES SYSTEM manages accounts and devices.
- Your server checks every device.

Security: end-to-end encryption from V1, passkey, one revocable key per device, confirmation for sensitive actions (secrets, deployment, deletion), Tailscale as an option for advanced users.

## 7. Local models and rented compute

Models running locally on the machine, or rented compute (GPU, RAM) paid by use. Pluggable models: private API, local, open weight on a VPS, rented GPU.

## 8. Node workflow

Creating by connecting nodes (image, video), as fluid as ComfyUI or Figma Weave and simple to use, without copying their code. THREE helps build the workflow; FOURTH agents specialise by node type.

## 9. Browser in Spaces

A browser can be added to a Space. You or an agent browse in it. The agent prepares, you approve sensitive actions.

## 10. Browser passwords

The first time the browser opens, ADES SYSTEM offers **Import my passwords**. A non-coder, even a 7-year-old, can follow it.

1. ADES SYSTEM detects the previous browsers.
2. You pick one and click **Import**.
3. The passwords arrive in the **Browser passwords** category of the Vault.

| Computer | Import |
|---|---|
| macOS | direct, after allowing keychain access |
| Linux | direct |
| Windows, from Chrome | guided: ADES SYSTEM opens the export page, you confirm, ADES SYSTEM imports then deletes the file |

Rules:

- ADES SYSTEM does not get around Chrome's protection.
- A password is filled only on its own site.
- The agent signs you in without seeing the password.
- Human approval for sensitive sites (bank, taxes).
- Passkeys are not transferred by the export file.
