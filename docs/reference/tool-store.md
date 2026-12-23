# 🔧 Tool Store — Architecture & Sourcing

## 🎯 Objectif

Le **Tool Store** est la 4ème dimension du système Store d'Atta, aux côtés de l'Agent Store, du Skill Store et du Model Store.

Il catalogue toute **capacité déterministe** (pas de LLM impliqué dans l'exécution elle-même) qu'un agent peut invoquer : appel API, script, navigation web automatisée. Il comble un trou existant : aujourd'hui, les `integrations.mcp` / `integrations.cli` / `integrations.browser` d'un agent sont des strings ad hoc, sans fiche, sans compatibilité déclarée, sans résolution automatique.

```
Store
├── Agent Store    → catalogue d'agents (LLM-backed)
├── Skill Store     → catalogue de compétences (SKILL.md, instructions en langage naturel)
├── Model Store      → catalogue de modèles
└── Tool Store        → catalogue de fonctions déterministes (ce document)
```

---

## 🧩 Positionnement — Tool vs Skill vs Worker

Trois concepts déjà posés ailleurs, à ne pas confondre :

| | Nature | Consomme des tokens ? | Où c'est défini |
|---|---|---|---|
| **Skill** | Instructions en langage naturel, lues par un LLM | Oui (le LLM les interprète) | Skill_Store.md |
| **Tool** | Fonction/ressource déterministe, invocable | Non (l'exécution elle-même) | ce document |
| **Worker** | *Mode d'invocation* d'un Tool — planifié/cron, autonome | Non | Memoire.md, section "Agent vs Worker" |

👉 **Tool = la ressource catalogable. Worker = une façon de l'appeler** (l'autre façon étant `agent_invoked`, à la demande pendant le raisonnement d'un agent). Un même Tool peut être invoqué en mode Worker (sync horaire) ou en mode `agent_invoked` (appelé ponctuellement par un THREE) — c'est un champ de configuration, pas deux ressources différentes.

---

## 🗂️ Deux familles de Tools — pas une hiérarchie V1/V2/V3

La distinction structurante n'est pas "populaire vs marginal", c'est **où tourne le code** :

```
Tool Store
├── Remote tools    → MCP, CLI distant, browser
│                      (le code tourne ailleurs, Atta référence seulement)
└── Native tools     → scripts Python/JS/Bash exécutés par Atta lui-même
                        (le code est stocké et sandboxé chez Atta)
```

### Modes d'invocation

```yaml
invocation_mode:
  - mcp           # serveur MCP distant
  - cli            # binaire/CLI installable
  - browser         # session de navigation automatisée (Playwright-like)
  - native_script    # code exécuté et sandboxé par Atta
```

### Taxonomie (catégories, orthogonale au mode)

```yaml
categories:
  - dev_infra          # github, vercel, railway, docker
  - data_analytics       # google analytics, ahrefs, requêtes DuckDB
  - communication         # gmail, slack
  - finance              # stripe, comptabilité
  - legal_registry         # inpi, rcs (browser-only, pas d'API)
  - marketing_social        # instagram insights, meta ads, tiktok
  - search_retrieval         # web search, scraping
  - generic_compute           # calculs, transformations, parsing pur
```

---

## 📇 Fiches Tool (schémas par mode)

### MCP (remote)

```yaml
id: instagram-insights
category: marketing_social
invocation_mode: mcp

source:
  type: mcp_registry
  server_url: https://mcp.instagram.com/sse
  registry: smithery

auth_required:
  type: oauth2
  vault_ref: true

default_mode: worker              # worker | agent_invoked, override possible par agent

external_signal:
  verified_by_registry: true

vollen_signal:
  installs_count: 0
  rating: null
```

### Native script

```yaml
id: normalize-fulbe-text
category: generic_compute
invocation_mode: native_script

source:
  type: native_script
  runtime: python                 # python | node | bash
  entrypoint: main.py
  code_ref: /vault/tools/normalize-fulbe-text/   # stocké en dur, comme un Skill (MinIO)

interface:
  inputs:
    - {name: text, type: string}
  outputs:
    - {name: normalized_text, type: string}

execution:
  sandbox: docker_ephemeral
  timeout_seconds: 15
  network_access: false             # false par défaut, opt-in explicite sinon
  resource_limits: {cpu: "0.5", memory: "256Mi"}

author:
  source: vollen_native | community
```

### Lien avec le schéma Agent existant

```yaml
# Avant (ad hoc, sans catalogue)
integrations:
  mcp:
    - google-search-console

# Après (résolu depuis le Tool Store)
integrations:
  tools:
    - tool_id: google-search-console
      mode: worker
```

---

## 🏗️ Exécution — pourquoi le native exige une brique que MCP n'a pas

Un serveur MCP a déjà sa propre isolation (il tourne côté fournisseur). Un script natif, c'est du code arbitraire qu'Atta doit exécuter lui-même :

- **Runner sandboxé dédié** : micro-service qui reçoit `{tool_id, inputs}`, spawn un container éphémère, exécute, tue après timeout, retourne l'output. Indispensable pour exécuter du code communautaire sans faille de sécurité.
- **Pas de réseau/filesystem par défaut**, opt-in explicite — cohérent avec la règle déjà posée pour `browser` (jamais d'accès universel).
- **Dépendances déclarées** pour reproductibilité du container.

### Runner : build maison vs E2B

| | Docker Compose maison (déjà dans le stack) | E2B |
|---|---|---|
| Coût SaaS Atta | Infra à opérer soi-même | Hobby gratuit ($100 crédits one-time, sessions 1h) → Pro $150/mo + facturation à la seconde dès la prod |
| Coût self-hosted Atta | Quasi nul (VPS déjà utilisé pour les sandboxes de Space) | Self-hosting E2B possible (Apache-2.0) mais ~$1 250/mo de compute GCP minimum — n'a de sens qu'à gros volume |
| Verdict | **Self-hosted Atta** → réutiliser Docker Compose existant | **SaaS Atta** → E2B en dépendance externe, marge répercutée dans l'abonnement |

⚠️ Point de vigilance coût E2B : facturation à la seconde même en **idle**, pas seulement à l'exécution active — pertinent pour les Tools en mode Worker qui tournent en cron fréquent.

---

## 🌐 Où trouver les ressources — par mode

| Mode | Source d'agrégation | Fiabilité |
|---|---|---|
| **MCP** | Registre officiel (modelcontextprotocol.io), Smithery.ai, PulseMCP, Glama.ai | ✅ Forte — écosystème actif, crawlable |
| **Native script** | Interne (besoins propres aux projets Atta) + soumission communautaire (flux push, comme l'Agent Store) | 🟡 Pas d'écosystème externe à agréger — la V1 se remplit par vos propres besoins, pas par crawl |
| **CLI** | Pas de registre équivalent (npm/PyPI ne taguent pas "agent-friendly") | ❌ Faible — soumission communautaire uniquement |
| **Browser** | Aucun registre, chaque site = cas particulier | ❌ Nul — curation manuelle systématique |

### Stockage par mode

| Mode | Ce qui est stocké |
|---|---|
| MCP | Référence seule (URL serveur + métadonnées) — rien à dupliquer, le serveur tourne à distance |
| Native script | Code dupliqué (MinIO, comme les Skills) + config sandbox |
| CLI | Référence au binaire à installer |
| Browser | Config Vault (session/credentials), jamais catalogué globalement |

### Architecture d'ingestion MCP (seule partie automatisable)

```
Vollen Tool Aggregator (cron, quotidien)
   → interroge Registre officiel + Smithery + PulseMCP + Glama
   → dédup par server_url
   → mapping catégorie
   → Tool Store (Postgres — fiche structurée, pas un fichier portable,
     même logique de stockage que l'Agent Store)
```

Piste V2 : poser un standard type **TOOL.md** (frontmatter YAML `inputs`/`outputs`/`runtime` + code), pour permettre un jour un crawl communautaire façon SkillsMP — mais contrairement à SKILL.md, ce standard n'existe pas encore à l'échelle de l'écosystème ; le poser soi-même est un pari, pas un raccourci immédiat.

---

## 📍 Portée d'installation (compte, projet, Space)

Même logique que le Vault à trois niveaux. À l'installation, l'utilisateur choisit où l'outil (ou la compétence) est disponible :

| Portée | Disponible pour | Copié dans le harnais |
|---|---|---|
| Compte (ONE) | Tous les projets et leurs Spaces | ONE |
| Projet (TWO) | Les Spaces du projet | TWO |
| Space (THREE) | Ce Space seulement | THREE |

- **Un seul Store.** Ouvert depuis un projet ou un Space, il s'ouvre avec la portée de ce niveau ; la portée reste modifiable à l'installation.
- **L'héritage descend, jamais en remontant.**
- **Modification et suppression** réservées au niveau où l'élément a été installé et aux niveaux au-dessus.
- **Le plus restrictif gagne** : un outil installé au niveau compte reste soumis aux règles d'un Space protégé (Finance, Legal).
- **Les agents** s'installent dans un Space uniquement (une copie par installation, avec sa propre mémoire).
- Une boucle peut ajouter un outil à son harnais en cours de route, dans la portée de ce harnais.

## 💰 Implication pricing — Tool Store = 2ème coût variable

Le Model Store avait déjà posé la logique de marge sur les tokens premium. Le Tool Store introduit un **second compteur de coût variable**, distinct :

```
Coût variable réel par utilisateur
├── Tokens LLM (Model Store)      → marge sur l'usage premium
└── Compute sandbox (Tool Store)   → marge sur l'usage E2B/self-hosted
```

Chaque `job_run` devrait logger sa durée sandbox pour alimenter la facturation :

```yaml
job_run_id: job-a1b2c3
worker: normalize-fulbe-text
duration_sandbox_seconds: 4.2
cost_estimated: "$0.0004"
```

### Structure de pricing (2 coûts variables + license self-hosted)

| Tier | Inclus | Overage |
|---|---|---|
| Free (SaaS) | Modèles gratuits + X heures sandbox/mois | Bloqué au quota |
| Starter/Pro (SaaS) | Pool tokens + Y heures sandbox | Token + sandbox à la seconde, marge Atta |
| Self-hosted (core) | Gratuit, illimité — l'utilisateur paie ses propres clés + son propre compute | — |
| Self-hosted (Enterprise, façon n8n) | SSO, audit logs, RBAC avancé, multi-environnements | Licence payante collée sur l'instance |

👉 Le self-hosted core n'a pas à absorber le coût sandbox (l'utilisateur tourne sur son propre Docker Compose) — la licence self-hosted peut en revanche monétiser la **gouvernance**, pas la capacité brute (même logique que n8n Community vs Business).

---

## ⚠️ Points ouverts / à trancher plus tard

- Test de connectivité automatique au sync MCP (ping avant exposition dans le catalogue) vs fiabilité déclarative seule au départ
- Volume à partir duquel la curation manuelle CLI/Native devient un goulot d'étranglement, et si un standard TOOL.md doit être posé pour l'anticiper
- Runner sandbox natif : build maison définitif, ou garder E2B en option pour le SaaS à très gros volume malgré le coût idle-time ?
