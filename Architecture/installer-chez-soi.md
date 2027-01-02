---
title: "Self-hosting"
group: "Start here"
order: 1
---

# Self-hosting ADES SYSTEM

You need Docker and git. One command (macOS, Linux, or Windows with WSL):

```sh
curl -fsSL https://raw.githubusercontent.com/chahmeldine/ades-agents/main/install.sh | ADES_SERVEUR=1 sh
```

It downloads ADES SYSTEM into `~/ades`, builds it and starts it. Running it again updates. [Reading the script](../install.sh) before running it is a good habit. The script and the application speak French.

The same by hand:

```sh
git clone https://github.com/chahmeldine/ades-agents.git
cd ades-agents
docker compose up -d
```

Open `http://127.0.0.1:3000`. ADES SYSTEM has you create the first account: it is the administrator. The first launch builds the image, allow 5 to 10 minutes; later ones take a few seconds.

## What runs

```mermaid
flowchart TB
  N["Browser"] -->|"email + password"| P["The gate<br/>accounts and sessions"]
  P -->|"relays to YOUR container"| A["Alice's container<br/>projects, Vault, terminal, agents"]
  P -->|"relays to YOUR container"| B["Bob's container<br/>projects, Vault, terminal, agents"]
  P -.->|"'start Bob's container'"| L["The spawner<br/>the only one talking to Docker"]
  L -.-> A
  L -.-> B
```

- **The gate** checks the password (Better Auth) then relays to the signed-in person's container.
- **Each person has their own container** and volume: their projects, keys, terminal, agents. The container runs without root, read-only outside its data, with a memory limit.
- **The spawner** creates these containers. It alone sees Docker, and only the gate can talk to it.

## Accounts and levels

The first account is **level 1 · ONE**: full access, it adds people and creates teams. Nobody can sign up on their own.

Everything happens on `http://127.0.0.1:3000/compte` (account page, or the button at the top right of ADES SYSTEM): add a person, remove access, change your password, sign out.

## Working together

Everyone has a private personal space. To collaborate, you create a **team**: one more space, shared.

1. On `/compte`, the ONE account creates a team and adds members.
2. Each member clicks **Ouvrir** (Open) next to the team.
3. They see the same projects, Spaces, files, agents and Vault. A project created by one appears for the other within seconds.

Each person is sole master of their personal space: nobody else sees it, not even other members. In a team, the ONE account gives each member a right:

| In a team | Read only | Can edit | ONE account |
|---|:---:|:---:|:---:|
| See projects, files, history | ✅ | ✅ | ✅ |
| Edit files, approve an artefact | ❌ | ✅ | ✅ |
| Make the agents work | ❌ | ✅ | ✅ |
| Terminal, Vault keys, models, subscription, publishing | ❌ | ❌ | ✅ |

The history signs every change with the person's name. Removing someone from a team cuts their access on the next request.

## Plugging in a model

The agents need one to work.

| You have | How |
|---|---|
| A ChatGPT subscription | On `/compte`: **Connecter mon abonnement ChatGPT** (Connect my subscription), open the link shown, enter the code. It applies to the open space (yours, or a team: all its members use it) |
| An API key (OpenAI, Anthropic, Mistral, OpenRouter…) | Each person puts theirs in **their** Vault, then picks the model in the Store |
| An Anthropic key for the administrator account | `ANTHROPIC_API_KEY` in a `.env` file next to `docker-compose.yml` |
| Ollama on the machine | Nothing to do. Other address: `ACROM_OLLAMA_URL` |

## Settings

All optional, in a `.env` file next to `docker-compose.yml`.

| Variable | Role | Default |
|---|---|---|
| `ACROM_PORT` | Application port | `3000` |
| `ACROM_BIND` | Listening interface. `0.0.0.0` to open to the network | `127.0.0.1` |
| `ACROM_HOSTS` | Accepted domain names or IPs, comma separated | `localhost` only |
| `ACROM_HTTPS` | `1` behind an HTTPS proxy (secure cookies) | `0` |
| `ACROM_USER_MEMORY_MB` | Maximum memory per person | `2048` |

## On a server

Put an HTTPS proxy in front (Caddy, Traefik, nginx), leave ADES SYSTEM on `127.0.0.1`, and add to `.env`:

```sh
ACROM_HOSTS=ades.mydomain.com
ACROM_HTTPS=1
```

::: warning Before you open it
Create the administrator account **before** making the address public: the first to arrive on an empty installation becomes administrator. And only invite people you trust: containers isolate people from each other, they do not replace a dedicated machine per client.
:::

## Day to day

| To | Command |
|---|---|
| Stop | `docker compose down` |
| Start again | `docker compose up -d` |
| Update | `git pull` then `docker compose up -d --build` |
| See what is happening | `docker compose logs -f` |

Accounts are in the `porte` volume, each person's data in an `acrom-user-…` volume. `docker compose down` does not delete them.

## The Vault

With nothing configured, everyone has a local encrypted vault.

**Central OpenBao (the simplest, all local or on your server).** One command adds OpenBao: each account and team gets its isolated space, and each person a sign-in account with the same email and password as ADES SYSTEM.

```powershell
docker compose -f docker-compose.yml -f docker-compose.openbao.yml up -d
```

**Idle spaces.** A space with no activity for `ACROM_IDLE_MIN` minutes (30 by default, `0` for never) is stopped, unless an agent or the terminal is working. Its data stays; it restarts on the next visit. A resting space weighs about 72 MB.

**Central Infisical for secrets (nothing to do for users).** An Infisical Cloud organisation, yours, acts as the central vault: create a machine identity with the *Admin* role (Universal Auth) there, then add to `.env`:

```sh
ACROM_INFISICAL_ADMIN_CLIENT_ID=
ACROM_INFISICAL_ADMIN_CLIENT_SECRET=
ACROM_INFISICAL_ORG_ID=
```

**Each ADES SYSTEM account (and team) then gets its vault when created**: an Infisical project and a machine identity that sees only it. No action from the person. Infisical does not allow creating a real sign-in account on someone's behalf (signing up requires their email): the vault is therefore isolated by project and identity, and the person does not need to sign in to Infisical. Mind your plan: each vault consumes one machine identity.

**Option: your own Infisical account.** To keep your secrets with you rather than in the central vault, you can connect your account from your account page ("Mon Vault", My Vault), once, in two minutes:

1. Create your free account on app.infisical.com.
2. Create an "ADES SYSTEM" project and copy its **Project ID**.
3. In that project, add a machine identity (role *Member*), open Universal Auth, copy the **Client ID** and create a **Client Secret**.
4. Paste the three values into "Mon Vault". ADES SYSTEM checks, copies the keys already entered locally, then files everything in your account.

**Each ADES SYSTEM project is a folder in that same Infisical account** (`project-name--identifier`), created automatically. A key stored at the root applies to all your projects; a key in a project folder takes precedence over the root one for that project only. A team has its own Infisical account, connected by the ONE account.

To **host Infisical yourself**, with one vault per person and per team:

```sh
docker compose -f docker-compose.yml -f docker-compose.infisical.yml up -d
```

## Developing without Docker

This is the server version. You need Python 3.12 and Node 24. Build the interface once, then the backend serves it.

```sh
cd ades-agents/apps/demo
npm install
npx nuxt generate

cd ../api
python -m venv .venv
. .venv/bin/activate              # Windows: .venv\Scripts\activate
pip install -r requirements.txt
ACROM_WEB=../demo/.output/public uvicorn acrom.main:app --port 3000
```

No account or password, for one person, on `127.0.0.1`. Backend tests: `pytest` in `apps/api`.

## Not done yet

- In a team, rights apply to the whole team. The finer levels of the mock-up (a single project, some Spaces) are not applied.
- No simultaneous editing of one file in the Google Docs way: the last to save wins.
- Postgres and object storage (SeaweedFS) instead of SQLite and the disk.
- File storage: as a hosted service, an isolated R2 (Cloudflare) space created for each account with nothing to do; locally, the disk. People will be able to connect their own source by hand (Google Drive, local folder, another S3). Not built yet. Live databases (SQLite, OpenBao, Qdrant, Meilisearch) stay on disk.
- A hosted service for other people: needs a server with Docker, OpenBao unsealing by cloud KMS, and backups. Postponed (see the decision history).
