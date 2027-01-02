---
title: "The Vault"
group: "How it is designed"
order: 5
---

# How the Vault is designed

The problem: putting a site online takes a key. But whatever you give a model goes to a provider, can end up in a log, and can be extracted from it by a booby-trapped web page.

The answer: **the agent is never given the key. It is given the result of what the key allows.**

## Three pieces

```mermaid
flowchart TB
  subgraph A["Agent side"]
    AG["Agent<br/>sees neither key nor vault"]
  end
  subgraph B["Server side, code with no AI"]
    BR["The broker<br/>picks the key, runs the action, masks the output"]
  end
  subgraph C["The vault"]
    INF["Infisical"]
    LOC["or an encrypted file<br/>AES-256-GCM"]
  end
  H["You"] -->|"1. yes, put it online"| BR
  AG -->|"0. it is ready"| H
  BR -->|"2. give me the Vercel key"| INF
  INF -->|"3. the key"| BR
  BR -->|"4. calls"| EXT["Vercel, GitHub…"]
  EXT -->|"5. response"| BR
  BR -->|"6. 'online: https://…'"| AG
```

1. **The vault** keeps the values. It is OpenBao, the API-driven central vault (each ADES SYSTEM account automatically gets an account, an isolated space and its token), the central Infisical, your own Infisical account if you connected it, or an encrypted file on the machine as long as it is not connected. Each ADES SYSTEM project is a **folder** in it; a project key takes precedence over the account key.
2. **The broker** is ordinary code. It alone reads a value, at the moment of using it.
3. **The agent** only knows the result.

## Who sees what

| | The key name | Its value |
|---|:---:|:---:|
| The interface | yes | no |
| The database | yes | no |
| The prompt sent to the model | no | **no** |
| The mission history | no | **no** |
| The broker | yes | yes, for the time of one action |
| The vault | yes | yes |

## Three scopes

A key is not valid everywhere. It is stored at one of three levels, and the broker always takes the most specific.

```mermaid
flowchart TD
  G["Global<br/>valid for everything: the model provider key"]
  G --> C["Account<br/>one precise account at a service: personal GitHub, client GitHub"]
  C --> P["Project<br/>valid for one project only: the Orbite database"]
```

This avoids the classic accident: deploying a client's project with another client's access.

## The moment the key exists

When an action needs a key in a command:

```mermaid
sequenceDiagram
  participant S as Broker
  participant V as Vault
  participant P as Started process
  S->>V: value of VERCEL_TOKEN, for this project
  V-->>S: the value
  S->>P: starts, with the value in its environment and almost nothing else
  P-->>S: command output
  Note over S: the value is searched for in the output<br/>and replaced by ***VERCEL_TOKEN***
  P--xP: the process closes, the value disappears with it
```

Three details that matter:

- The process gets an **empty environment**, plus the strict minimum to run, plus this key. It does not see the others.
- The command is **written by the server**. An agent chooses neither the program nor its arguments.
- The output is **masked before going back**, in case the program prints the key.

## Why an agent cannot get around it

| It tries to | What stops it |
|---|---|
| read the `.env` file | its file tools refuse that name |
| read the server variables | it has no shell |
| leave its folder | every path is checked before access |
| deploy on its own | it has no publishing tool: that is a button for the person |

## In the code

| File | What it holds |
|---|---|
| `apps/api/acrom/vault.py` | the three vaults (OpenBao, Infisical, local encrypted) and masking |
| `apps/api/acrom/human.py` | the actions a person starts with a key: publishing, checking an access |
| `apps/api/acrom/tools.py` | the tools given to agents and the paths forbidden to them |

## Current limits

- Masking looks for the exact value. A key re-encoded in base64 by a program would not be recognised.
- With the local vault, the encryption key is on the same machine as the encrypted file. That protects against a leak of the file, not against a compromised machine.
- The terminal of a Coding Space is a real shell: what the person types has their own rights. That is why, in a team, it is reserved for the ONE account.

## The central OpenBao

Infisical Cloud cannot create an account on someone's behalf (signing up requires the email). OpenBao, the free fork of Vault, is fully driven by API: it is the one that centralises.

On sign-up, the spawner creates on its own, asking nothing:

| Created | Detail |
|---|---|
| A **space** `acrom/<account>/` | one secret per project (`projet/<id>`) plus a global secret |
| A **token** | limited to that space, renewed automatically; the container reads it then removes it from its environment |
| A **sign-in account** | same email and password as ADES SYSTEM (identifier: the email with `_at_` instead of `@`, prefixed `u-`); the password is resynchronised when you change it |
| Three **policies** per space | everything (the container), edit and read (team members) |

A team has its own space; each member gets the *read* or *edit* policy on it according to their right, and loses it when removed. The OpenBao unseal keys stay in a volume only the spawner sees. No value goes through the logs. To enable it: `docker compose -f docker-compose.yml -f docker-compose.openbao.yml up -d`.

Pilot limits: Raft storage on a single node, automatic unsealing with a key kept in the spawner volume (for a public service, move to cloud KMS unsealing and back up the volume).
