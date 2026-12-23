# 🐜 Vollen — Architecture complète

> Document consolidé — assemble l'ensemble des spécifications validées. Chaque section reste éditable individuellement dans son fichier source (`Model_Store.md`, `Skill_Store.md`, etc.) ; ce fichier est une vue de lecture globale, régénérable à la demande.
>
> Note de passation : « Vollen » et « Atta » sont d'anciens noms d'ADÈS. La section Onboarding de ce document consolidé est remplacée par `onboarding.md` (version plus récente, avec l'ontologie du projet) et n'est donc pas recopiée ici.

## Sommaire

1. Agent Store
2. Skill Store
3. Model Store
4. Missions — Architecture & Traçabilité
5. Mémoire — Architecture & RAG
6. Space — Expérience & Intégration technique
7. OPS Spaces — Legal, Finance, Marketing, Comms

---

# 🤖 Agent Store — Architecture

## 🎯 Objectif

L'**Agent Store** est la 1ère dimension du système Store de Vollen, aux côtés du Skill Store et du Model Store.

Il permet de :
- cataloguer des agents prêts à l'emploi, installables en un clic
- garantir que chaque agent reste cohérent avec la pyramide hiérarchique de Vollen
- résoudre automatiquement sa dépendance au Model Store, sans configuration
- afficher un premier niveau de fiabilité (auteur, popularité) dès le jour 1

```
Store
├── Agent Store    → catalogue d'agents (ce document)
├── Skill Store     → catalogue de capacités
└── Model Store      → catalogue de modèles
```

---

## 🧩 Deux chemins de création d'agent

### 1. Agents natifs (créés par ONE)

Générés automatiquement par ONE selon les besoins détectés du projet, à la volée. L'utilisateur ne les "installe" pas depuis un catalogue — ils émergent du contexte, structurés directement selon la pyramide hiérarchique et les Spaces créés.

### 2. Agents du Marketplace (Agent Store)

Pour les utilisateurs qui savent déjà ce qu'ils veulent. Chaque agent est affiché avec :
- un titre
- une catégorie
- une description (peut être auto-générée à partir du rôle et des skills installés)

👉 Les deux chemins produisent des agents au **même schéma** — la seule différence est l'origine (généré par ONE vs pioché dans le Store).

---

## 🏗️ La hiérarchie EST le poids du modèle

Principe déjà posé dans "Memoire_graph" et "Store model logic" : la position d'un agent dans la pyramide **n'est pas une donnée séparée** de son poids de modèle. Ce sont la même chose.

```
MAX  = ONE (Macro-brain)
XL   = Projet (Main-brain)
L    = Space (Sub-brain)
M/S  = Agent (Micro-brain / Micro-agents)
```

👉 Un agent ne "choisit" pas son weight — il hérite de son weight selon où il se situe dans l'arbre. Pas de champ `hierarchy_level` séparé : `weight` fait ce travail seul.

---

## 📐 Règle du domaine unique

Un agent a un **domain unique** (pas multi-domaine). Si un agent semble avoir besoin de plusieurs domaines, c'est le signe qu'il fait plusieurs métiers à la fois — la bonne réponse est de le **scinder** en agents mono-domaine chaînés input/output, pas d'enrichir son schéma.

### Exemple : ce qui ressemblait à un agent "SEO" devient deux agents

```yaml
id: seo-analyst
domain: reasoning          # planifie, analyse mots-clés, structure la stratégie
weight: L

model_requirements:
  min_score: 75
  budget: auto

skills:
  installed:
    - keyword_research
    - competitor_analysis
```

```yaml
id: seo-writer
domain: generation_text     # rédige selon les inputs de seo-analyst
weight: M

model_requirements:
  min_score: 70
  budget: auto

skills:
  installed:
    - seo_writing
    - tone_adaptation
```

### Pourquoi c'est meilleur qu'un agent multi-domaine

1. **Respecte la règle d'or de la hiérarchie** — l'analyse (reasoning) a besoin de plus de capacité que la rédaction (generation_text) ; un seul agent "SEO" forcerait un compromis de weight
2. **Chaque agent reste swappable indépendamment** dans le Model Store
3. **Cohérent avec la logique des Skills** — un agent = un domaine + un jeu de skills cohérent, pas un patchwork de capacités disparates

### Exception : `requires_capability`

Certaines capacités (`agentic` pour le tool-use, `vision` pour la lecture d'image/document) ne sont pas un second domaine à arbitrer — elles s'exercent **dans** le domaine principal, pas à côté. Elles deviennent un filtre additionnel, pas un champ pondéré :

```yaml
id: seo-analyst-with-tools
domain: reasoning
weight: L
requires_capability: agentic    # filtre additionnel sur les candidats du Model Store

model_requirements:
  min_score: 75
  budget: auto

skills:
  installed:
    - keyword_research
    - api_search_tool
```

Le gateway filtre en plus par `domain_scores[agentic] >= seuil` avant de résoudre le modèle — garantit que le modèle attribué sait réellement faire du tool-use, sans compliquer le matching pour les agents qui n'en ont pas besoin.

---

## 🔌 Ce qui pilote un agent : Skills vs Intégrations externes

Un agent est **alimenté** par un model (résolu via le Model Store), et **piloté** par deux mécanismes distincts :

```yaml
id: seo-analyst
domain: reasoning
weight: L

model_requirements:
  min_score: 75
  budget: auto

skills:                        # pilotage interne — compétences (SKILL.md, voir Skill Store)
  installed:
    - keyword_research
    - competitor_analysis

integrations:                  # pilotage externe — connexions à des outils tiers
  mcp:
    - google-search-console
  cli:
    - ahrefs-cli
```

- **Skills** = compétences internes structurées (format SKILL.md, cf. Skill_Store.md)
- **MCP / CLI** = connexions externes à des services tiers, référencées depuis le Vault (clés API, tokens d'accès)

### Troisième mécanisme : navigation web autonome (`browser`)

Pour les services sans API structurée (MCP) ni CLI — ex: vérifier un dépôt de marque sur l'INPI, un statut sur un registre, un référencement sur un annuaire — un agent peut recevoir une capacité de navigation automatisée (moteur type Playwright, même principe que "Claude in Chrome") :

```yaml
id: registry-checker
domain: agentic
weight: S
requires_capability: browsing

skills:
  installed:
    - navigate_and_extract

integrations:
  mcp: []
  cli: []
  browser: true
```

**Jamais un accès universel** — chaque site a sa propre session/authentification, stockée individuellement dans le Vault :

```yaml
# Vault du Space (ex: Legal)
integrations:
  browser_sessions:
    - site: inpi.fr
      credentials_ref: vault://legal/inpi-session
    - site: registre-commerce.fr
      credentials_ref: vault://legal/rcs-session
```

**Distinction lecture vs action, critique pour l'autonomie accordée**

| Type de tâche | Exemple | Autonomie |
|---|---|---|
| Vérification (lecture) | Checker si une marque est déposée, si un domaine est pris | Agent autonome, résultat remonté directement à THREE |
| Action (écriture) | Soumettre un dossier, valider un formulaire | Agent prépare/remplit, mais la confirmation finale passe par validation humaine explicite — jamais d'action légale/financière irréversible en autonomie complète |

```
Agent FOURTH navigue et remplit le formulaire de dépôt
      ↓
Mission passe en statut "en attente de validation utilisateur"
      ↓
Validation humaine → soumission effective
   ou modification → l'agent ajuste
```

---

## 🔐 Scope dynamique — pas une propriété figée

Le `scope` d'un agent (vault global vs Space précis) **n'est pas déclaré dans sa fiche Agent Store**. C'est un état qui se détermine au moment du placement.

### Fonctionnement

1. Un agent pris dans le **vault principal** (Agent Store global) n'a **aucun contexte** au départ
2. L'agent du projet (Main-brain) peut le récupérer et le placer dans un Space, selon le besoin et le poids de l'agent
3. **Une fois intégré dans ce Space**, l'agent se connecte au `memory_scope` du Space (son SUB-BRAIN) — le contexte s'active à ce moment-là, pas avant

```yaml
# Dans le Store (pas encore de contexte)
id: seo-analyst
display_name: "SEO Analyst"
category: "SEO"
description: "Analyse les mots-clés et structure la stratégie SEO."
domain: reasoning
weight: L

model_requirements:
  min_score: 75
  budget: auto

skills:
  installed:
    - keyword_research
    - competitor_analysis

# --- une fois installé/placé dans un Space, ces champs s'activent ---
placement:
  space_id: null          # rempli au moment de l'install
  reports_to: null         # sub-brain du Space qui l'orchestre
  memory_scope: null       # se connecte au SUB-BRAIN du Space où il atterrit
```

---

## 💾 Stockage — donnée structurée, pas fichier

Contrairement aux Skills (fichiers SKILL.md portables, lus par plusieurs outils hors de Vollen), un Agent Vollen n'a **aucun format externe équivalent**. Son schéma (`domain`, `weight`, `model_requirements`, `placement`...) n'a de sens que dans la taxonomie propre à Vollen.

### Comparaison avec l'existant (Claude Platform)

Le modèle le plus proche de ce que fait Vollen est celui de la **Managed Agents API** de Claude Platform : un agent y est une **configuration réutilisable et versionnée** — regroupant modèle, system prompt, tools, MCP servers, skills — créée une fois puis référencée par un ID à chaque session, plutôt que manipulée comme un fichier.

👉 C'est différent de Claude Code (outil dev local), où les sub-agents sont des fichiers Markdown + YAML frontmatter sur disque, pensés pour être versionnés avec git et édités à la main.

### Conséquence pour Vollen

| | Skills | Agents |
|---|---|---|
| Format | Standard ouvert (SKILL.md), portable hors Vollen | Schéma propriétaire Vollen |
| Stockage | Fichiers dupliqués (MinIO) | Enregistrement structuré en base de données (Postgres) |
| Référencement | Chemin de fichier (`skill_ref`) | `id` unique, versionné |
| Source | Agrégé depuis GitHub (crawl automatique via SkillsMP) | Créé nativement (par ONE ou un créateur) — **pas de crawl GitHub** |

### Publication communautaire — flux push, pas pull

Un créateur peut publier son agent (JSON/YAML) dans l'Agent Store via un flux de **soumission volontaire** (comme publier un package npm), pas via un scan automatique de GitHub comme pour les Skills. Il peut, s'il le souhaite, versionner sa définition dans un repo public pour la transparence — Vollen l'importe alors une fois, à la publication, pas en crawl continu.

---

## 🧬 Template vs Instance

Une fiche dans l'Agent Store n'est **jamais un agent actif** — c'est un **template**, réutilisable à l'infini. Chaque installation dans un Space crée une **instance** séparée, avec son propre `memory_scope` isolé.

### Pourquoi un agent ne peut pas être partagé entre plusieurs Spaces simultanément

Le `memory_scope` d'un agent se connecte au SUB-BRAIN du Space où il est placé — un seul à la fois (cf. section "Scope dynamique"). Partager la même instance entre deux Spaces impliquerait de lire/écrire dans deux contextes différents en parallèle, ce qui casse l'isolation mémoire par Space.

### La bonne réponse : dupliquer, pas partager

```yaml
# Dans le Store — définition (template), réutilisable à l'infini
id: seo-analyst
domain: reasoning
weight: L
model_requirements:
  min_score: 75
skills:
  installed: [keyword_research, competitor_analysis]
```

```yaml
# Instance 1 — placée dans le Space "Write"
instance_id: seo-analyst-a1b2
template_id: seo-analyst
placement:
  space_id: space_write_042
  memory_scope: sub-brain-write-042

# Instance 2 — placée dans le Space "Marketing" (même template, contexte différent)
instance_id: seo-analyst-c3d4
template_id: seo-analyst
placement:
  space_id: space_marketing_017
  memory_scope: sub-brain-marketing-017
```

- ❌ Un agent ne peut pas être **partagé** entre deux Spaces simultanément (violerait le memory_scope unique)
- ✅ Un agent peut être **dupliqué** — le même template installé plusieurs fois, chaque instance avec son contexte isolé

👉 Même logique que les Vaults : une définition partagée (template / vault global), mais un état isolé par instance (instance / vault projet).

---

## 🔁 Communication hiérarchique stricte

Règle non-négociable de l'orchestration Vollen : **communication uniquement niveau par niveau**.

```
ONE (Macro-brain)
    ↕
Main-brain (Projet)
    ↕
Sub-brain (Space)
    ↕
Micro-brain / Micro-agents
```

- **Jamais de saut direct** vers un Micro-agent — seul le niveau juste au-dessus (qui a l'accès technique complet) peut l'interroger
- **ONE** a une portée cross-projets : une demande globale redescend la chaîne (ONE → agent projet → agent Space → agent exécutant)
- **Le Main-brain (projet)** a accès direct à ses propres Spaces, mais peut aussi communiquer avec des agents d'autres Spaces selon le besoin — il n'est pas strictement cloisonné
- **Les Micro-agents** (niveau le plus bas) ne sont interrogeables que par leur Micro-brain — jamais par un utilisateur ou un niveau supérieur directement

Ça élimine la possibilité de court-circuiter la chaîne pour aller taper directement dans l'exécution fine, et garantit que chaque décision reste alignée avec le contexte du niveau qui la porte.

---

## 📇 Fiche Agent Store (schéma complet)

```yaml
id: seo-analyst
display_name: "SEO Analyst"
category: "SEO"
description: "Analyse les mots-clés et structure la stratégie SEO."   # peut être auto-générée

domain: reasoning
weight: L
requires_capability: null        # optionnel : agentic, vision...

model_requirements:
  min_score: 75
  fallback_weight: M
  budget: auto

skills:
  installed:
    - keyword_research
    - competitor_analysis

integrations:
  mcp: []
  cli: []

author:
  name: "creator-handle"
  source: vollen_native | community | skillsmp_import

external_signal:                  # si applicable (import externe)
  stars: null
  last_updated: null

vollen_signal:                     # natif Vollen — dispo dès V1 (Store = service en ligne)
  rating: null
  installs_count: 0
  reviews_count: 0
  comments: []

placement:                          # état dynamique, vide dans le Store
  space_id: null
  reports_to: null
  memory_scope: null
```

---

## 🎨 UX — Ce que voit l'utilisateur

- L'utilisateur du Marketplace voit un **titre + catégorie + description**, jamais le détail technique (`domain_scores`, `weight` brut, algorithme de résolution)
- L'installation reste **un clic** : le `model_requirements` est résolu automatiquement par le gateway (cf. Model_Store.md), aucune configuration de modèle à faire
- Le `scope` (où l'agent atterrit) est décidé par l'agent projet au moment du placement, pas par l'utilisateur en configurant une fiche

---

## ⚠️ Points ouverts / à trancher plus tard

- Modalités exactes du signal de fiabilité pour les agents créés par la communauté (pas tous issus de GitHub public comme les Skills — quelle source pour `external_signal` dans ce cas ?)
- Faut-il un filtre de sécurité/review avant publication d'un agent communautaire dans le Store, comme envisagé pour le Skill Store ?
- Génération automatique de la `description` : à partir des skills installés uniquement, ou aussi du comportement observé une fois l'agent en usage ?
- Modalités exactes du flux de soumission communautaire (validation manuelle, review automatisée, publication immédiate ?)

---

# 🔧 Skill Store — Architecture & Agrégation

## 🎯 Objectif

Le **Skill Store** est la 2ème dimension du système Store de Vollen, aux côtés de l'Agent Store et du Model Store.

Il permet de :
- cataloguer un maximum de Skills sans tout construire soi-même
- s'appuyer sur un format ouvert, déjà standard dans l'écosystème IA
- garantir la disponibilité même si la source externe change ou tombe
- afficher un premier niveau de fiabilité (auteur, popularité) dès le jour 1

```
Store
├── Agent Store    → catalogue d'agents
├── Skill Store     → catalogue de capacités (ce document)
└── Model Store      → catalogue de modèles
```

---

## 📄 Le format SKILL.md — standard ouvert, pas propriétaire

Un Skill n'est **pas** une invention Vollen : c'est un standard ouvert (agentskills.io), déjà lu par Claude, Cursor, Codex CLI, Gemini CLI, OpenCode et 20+ autres agents.

### Structure d'un Skill

```
mon-skill/
├── SKILL.md          # obligatoire : frontmatter YAML + instructions markdown
├── scripts/           # optionnel : code exécutable
├── references/        # optionnel : documentation annexe
└── assets/             # optionnel : templates, ressources
```

- **Frontmatter YAML** → métadonnées machine-readable (nom, description, déclencheur)
- **Corps markdown** → instructions en langage naturel, lues par l'agent

### Pourquoi adopter ce standard plutôt qu'un format custom Vollen

- Compatibilité immédiate avec tout l'écosystème existant (pas de format propriétaire à faire adopter)
- Un skill écrit une fois fonctionne partout, y compris hors de Vollen
- Vollen n'a pas besoin d'imposer un nouveau format aux créateurs de skills

---

## 🔗 Stratégie V1 — Agréger plutôt que produire

### Pourquoi ne pas tout construire soi-même

Un écosystème d'indexation existe déjà et scanne en continu GitHub à la recherche de fichiers `SKILL.md`. Autant s'y brancher plutôt que dupliquer l'effort.

### Source principale : SkillsMP

- 2,3M+ SKILL.md indexés depuis des dépôts GitHub publics
- API REST avec recherche par mot-clé, catégorie, occupation
- Tri disponible par `stars` (popularité) ou `recent` (fraîcheur)

### ⚠️ Contrainte critique — rate limit

| | Sans clé API | Avec clé API |
|---|---|---|
| Requêtes/jour | 50 | 500 |
| Requêtes/min | 10 | 30 |

👉 **Ces limites interdisent tout appel direct utilisateur → SkillsMP.** Avec seulement quelques centaines d'utilisateurs actifs cherchant dans le Store, le quota journalier serait épuisé en quelques heures.

---

## 🏗️ Architecture d'ingestion

```
┌─────────────────────────────────────────┐
│   Vollen Skill Aggregator (cron)         │
│   fréquence : quotidien ou hebdomadaire  │
└─────────────┬─────────────────────────────┘
              │
              ▼
   Appel SkillsMP API (quelques requêtes
   par run, jamais par utilisateur final)
              │
              ▼
   Pour chaque skill nouveau/modifié :
   → télécharge le dossier SKILL.md complet
     depuis le repo GitHub source
              │
              ▼
   Stockage local Vollen
   ├── MinIO         → fichiers bruts (SKILL.md + scripts/references/assets)
   └── Meilisearch    → index de recherche (nom, description, catégorie)
```

### Logique de synchronisation (diff par date)

```
1. Vollen Aggregator interroge SkillsMP par lot (paginé, sortBy=recent)
2. Compare la date de dernière mise à jour connue vs celle retournée
3. Si identique → skip, aucun re-téléchargement
4. Si différente → télécharge uniquement le(s) skill(s) modifié(s)
```

Ça garde le nombre de requêtes sous le quota même à fréquence quotidienne, puisque c'est un run planifié qui vérifie l'ensemble du catalogue par lot, jamais une requête par utilisateur.

### Pourquoi dupliquer le contenu complet, pas juste l'indexer

Les fichiers SKILL.md sont légers (texte + éventuels scripts/templates) — dupliquer plutôt que simplement référencer apporte :

1. **Résilience** — si SkillsMP change ses conditions d'accès ou disparaît, le Skill Store Vollen continue de fonctionner
2. **Latence d'install** — l'utilisateur installe depuis le stockage Vollen (MinIO), pas depuis GitHub en direct
3. **Curation possible** — le contenu peut être inspecté/filtré avant d'être exposé aux utilisateurs

---

## 📇 Fiche Skill (schéma)

```yaml
id: seo-writing
source: skillsmp
source_url: github.com/author/repo

author:
  name: "author-handle"
  source_profile: github.com/author

external_signal:                # importé au sync, lecture seule
  stars: 1240
  last_updated: 2026-07-14

vollen_signal:                   # natif Vollen — V2
  rating: null
  reviews_count: 0
  comments: []

skill_ref: /vault/skills/seo-writing/SKILL.md   # copie locale MinIO
```

### Pourquoi séparer `external_signal` et `vollen_signal`

- **`external_signal`** donne une fiabilité de départ dès le jour 1 (stars GitHub via SkillsMP), sans attendre que Vollen ait une communauté
- **`vollen_signal`** se construit avec le temps, alimenté par l'usage réel dans les projets Vollen — devient à terme plus pertinent que la popularité GitHub générale

---

## 🗺️ Roadmap

| Phase | Contenu |
|---|---|
| **V1** | Sync automatique SkillsMP, stockage MinIO + index Meilisearch, auteur + stars affichés (`external_signal`) |
| **V2** | Système de notation natif Vollen (étoiles + commentaires), alimenté par les installs réels (`vollen_signal`) |
| **V3 (optionnel)** | Score composite = mix signal externe + signal natif, pondéré selon le volume de données Vollen disponible — même logique que l'agrégation multi-source du Model Store |

---

## ⚠️ Points ouverts / à trancher plus tard

- Filtre de sécurité automatique au sync (scan des scripts avant stockage) vs modération différée en V2 — SkillsMP n'indexe que des dépôts publics, sans garantir la fiabilité de chaque skill
- Application de la même logique auteur/fiabilité à l'Agent Store (sources différentes, pas toutes issues de GitHub public)
- Agrégation équivalente côté MCP (serveurs), potentiellement via un répertoire tiers séparé
- Modalités exactes de curation/pondération V3 (poids relatif signal externe vs signal natif selon l'ancienneté du skill sur Vollen)

---

# 🧠 Model Store — Architecture & Scoring

## 🎯 Objectif

Le **Model Store** est la 3ème dimension du système Store de Vollen, aux côtés de l'Agent Store et du Skill Store.

Il permet de :
- cataloguer tous les modèles disponibles (gratuits, open-weight, premium)
- les classer selon une taxonomie **domaine × poids**
- résoudre automatiquement la dépendance **Agent → Model**, sans friction pour l'utilisateur
- maintenir un scoring toujours à jour via agrégation de sources externes

```
Store
├── Agent Store    → catalogue d'agents
├── Skill Store     → catalogue de capacités
└── Model Store      → catalogue de modèles (gratuits + premium)
```

---

## 🏗️ Positionnement SaaS / Self-hosted

Vollen fonctionne sur le modèle n8n : **SaaS géré** + **self-hosted libre**.

### En SaaS (Vollen hébergé)
- LiteLLM pointe par défaut vers le **Vollen Gateway**
- Catalogue mixte : modèles gratuits agrégés (pool temporaire) + modèles premium facturés au token avec marge
- Sélection du modèle par Space/Agent directement dans l'UI, sans configuration

### En self-hosted
- L'utilisateur connecte ses propres providers via LiteLLM : clés API perso ou modèles locaux (Ollama, llama.cpp, LM Studio)
- Le Vollen Gateway reste disponible comme provider **optionnel** dans la config LiteLLM, pour qui préfère la simplicité à la gestion de multiples clés

---

## 🧩 Taxonomie des modèles

### Axe 1 — Domaine (spécialité)

```yaml
domains:
  - reasoning         # raisonnement complexe, planification, décision
  - code               # génération/analyse de code
  - generation_text    # rédaction, contenu long-form
  - generation_image   # images, illustrations
  - generation_video   # vidéo, montage assisté
  - generation_audio   # voix, musique, son
  - vision             # analyse d'image/document (multimodal input)
  - embedding          # recherche sémantique, retrieval
  - agentic            # tool-use, function calling, orchestration
```

### Axe 2 — Poids (S / M / L / XL / MAX)

Le poids reflète capacité, coût et latence réels sur le marché — pas juste la taille en paramètres.

| Poids | Usage typique | Latence | Coût | Niveau hiérarchie associé |
|---|---|---|---|---|
| **S** | tâches simples, parsing, formatage | très faible | très faible | MICRO-AGENTS |
| **M** | exécution standard, tâches ciblées | faible | faible-moyen | MICRO-BRAIN |
| **L** | raisonnement modéré, synthèse | moyenne | moyen | SUB-BRAIN |
| **XL** | raisonnement complexe, contexte large | élevée | élevé | MAIN-BRAIN |
| **MAX** | arbitrage stratégique, cas rares | très élevée | très élevé | MACRO-BRAIN |

👉 Chaque niveau de la hiérarchie d'agents hérite d'un poids par défaut selon sa position dans l'arbre — aucune configuration requise de la part de l'utilisateur.

---

## 📇 Fiche modèle (schéma)

Chaque modèle est scoré **par domaine**, pas classé dans une seule catégorie. Un modèle généraliste aura des scores répartis ; un modèle spécialisé aura un score élevé sur un seul domaine et faible ailleurs.

```yaml
id: sonnet-5
provider: anthropic
weight: XL

domain_scores:
  reasoning: 90
  code: 75
  generation_text: 70
  generation_image: 0
  vision: 65
  agentic: 85
  embedding: 0

cost:
  input_per_1M: "$X"
  output_per_1M: "$Y"
context_window: 200k
latency_profile: medium
availability: [saas_gateway, self_hosted_byok]
```

```yaml
id: deepseek-v4-flash-free
provider: deepseek
weight: M

domain_scores:
  reasoning: 55
  code: 80
  generation_text: 40
  generation_image: 0
  vision: 0
  agentic: 45
  embedding: 0

cost:
  input_per_1M: "$0"
  output_per_1M: "$0"
context_window: 64k
latency_profile: low
availability: [saas_gateway_free_pool]
```

---

## 🔗 Résolution Agent ↔ Model

### Principe : l'agent ne pin jamais un modèle nommé

L'Agent déclare un besoin abstrait (domaine + poids), jamais un vendor. Le modèle reste swappable après coup sans réinstaller l'agent.

```yaml
id: content-agent
type: writer

model_requirements:
  domain: code
  weight: L
  min_score: 70          # seuil minimum acceptable sur le domaine demandé
  fallback_weight: M      # dégradation si L indisponible/hors budget
  budget: auto             # gratuit d'abord, premium si nécessaire/configuré

skills:
  installed:
    - seo_writing
    - tone_adaptation
```

### Algorithme de résolution (gateway)

```
1. Filtrer les modèles par domain_scores[domain] >= min_score
2. Filtrer par weight == weight demandé (ou fallback_weight)
3. Filtrer par availability (gratuit pool / provider connecté / gateway premium)
4. Trier les candidats restants par :
   a. domain_score décroissant (qualité)
   b. cost croissant (à score égal, le moins cher gagne)
5. Sélectionner le meilleur candidat
6. Si aucun candidat → dégrader min_score ou weight, réessayer
```

### Cas de friction (rares, gérés proprement)

| Situation | Résolution |
|---|---|
| SaaS, modèle du tier demandé disponible | Attribution automatique, un clic |
| SaaS, aucun modèle configuré | Fallback automatique vers pool gratuit du tier correspondant |
| Self-hosted, provider déjà configuré | Attribution automatique |
| Self-hosted, aucun provider configuré | Seul vrai cas de friction — limité à l'onboarding initial |

---

## 🔄 Scoring — Agrégation multi-source

### Pourquoi pas de curation manuelle continue

Un écosystème de leaderboards externes tourne déjà en continu (benchmarks + usage réel). Vollen agrège ces sources plutôt que de produire ses propres benchmarks.

### Sources exploitables

| Source | Ce qu'elle mesure | Usage pour Vollen |
|---|---|---|
| **Artificial Analysis** | Intelligence, vitesse, prix | Source primaire, données structurées |
| **BenchLM** | 369 benchmarks pondérés sur 8 catégories | Scoring composite multi-domaine |
| **LMArena** | Classement par vote humain (ELO) | Signal qualitatif pour `generation_text` |
| **Kilo Leaderboard** | Classement basé sur l'usage réel développeurs, mis à jour en continu | Référence forte pour `code` |
| **SWE-Bench Verified** | Résolution de vraies issues GitHub | Référence standard `code` |
| **GPQA Diamond** | Raisonnement niveau doctorat | Référence standard `reasoning` |

### Architecture d'ingestion

```
┌─────────────────────────────────────────┐
│   Vollen Score Aggregator (cron job)     │
│   fréquence : quotidien ou hebdomadaire   │
└─────────────┬─────────────────────────────┘
              │
    ┌─────────┼─────────┬──────────────┐
    ▼         ▼         ▼              ▼
Artificial  BenchLM   Kilo         LMArena
Analysis    API       (usage réel)  (votes humains)
    │         │         │              │
    └─────────┴─────────┴──────────────┘
              │
              ▼
      Mapping vers taxonomie Vollen
      (domain_scores + weight)
              │
              ▼
      Model Store (base de données)
```

### Coût d'exécution

Ces plateformes exposent des tables complètes, pas des endpoints par modèle. Un run = 3-4 requêtes HTTP (une par source) + un job de mapping local. Coût négligeable même à fréquence quotidienne.

### Règle de mapping (config, pas donnée en dur)

```yaml
domain_mapping:
  reasoning:
    sources: [gpqa_diamond, humanitys_last_exam, artificial_analysis_intelligence]
    weight_in_composite: 0.4
  code:
    sources: [swe_bench_verified, kilo_usage_rank, livecodebench]
    weight_in_composite: 0.5
  generation_text:
    sources: [lmarena_elo, mmlu_pro]
    weight_in_composite: 0.3
```

Le score final par domaine = moyenne pondérée normalisée des sources disponibles. Un modèle absent d'un benchmark donné n'est pas pénalisé artificiellement : le poids se redistribue sur les sources disponibles.

### Fréquence de rafraîchissement

- Run automatique **hebdomadaire** par défaut (suffisant, la plupart des leaderboards sources se mettent à jour quotidiennement ou en continu)
- Refresh manuel possible à la sortie d'un modèle majeur (nouvelle version Claude/GPT/Gemini)

---

## 🧭 Synthèse — hébergement, classement, routage et coûts

*Ajout du 13 déc. 2026, décidé avec Alex. Les points marqués « à examiner » ne sont pas des décisions.*

### Principe

Un agent ne choisit jamais un fournisseur : il exprime un besoin (type, domaine, poids, budget) et le routeur trouve le modèle.

### Trois modes d'hébergement

| Mode | Exemples | Ajout |
|---|---|---|
| Fournisseur | Anthropic, OpenAI, DeepSeek, Fal, WaveSpeed, Higgsfield | clé API (rangée dans le Vault) ou abonnement |
| Serveur d'inférence | Ollama, vLLM, LM Studio, ComfyUI, GPU loué | URL du serveur, modèles découverts automatiquement |
| Full local | tout sur la machine, aucune sortie réseau | politique de projet |

Les deux derniers modes dépassent la règle actuelle « clé API ou abonnement uniquement » : hors V1 tant qu'ils ne sont pas rattachés à une tranche.

**À examiner : un agrégateur.** Un agrégateur de modèles (OpenRouter par exemple) pourrait être un fournisseur de plus : une seule clé dans le Vault donne accès à de nombreux modèles, sans ajouter un adaptateur par éditeur. La démo l'utilise déjà comme passerelle optionnelle. Reste à trancher : en faire un fournisseur de premier rang, ou le garder en secours quand aucun appel direct n'existe.

### Classement

| Axe | Valeurs |
|---|---|
| Type | conversationnel, décision, diffusion, vision, embedding (proposé) |
| Domaine | reasoning, code, génération texte / image / vidéo / audio / 3D, vision, embedding, decision |
| Poids | S, M, L, XL, MAX. ONE = MAX, TWO = XL, THREE = L, FOURTH = M/S |
| Coût | tokens (€ / 1 M en entrée et en sortie) pour conversationnel, vision, embedding ; entrée seule pour décision ; image, seconde ou minute pour la diffusion |

Le type décide de l'adaptateur, du mode d'appel et de l'unité de coût. Le domaine sert à choisir le modèle.

### Routage

1. Filtrer par type et par politique du projet.
2. Filtrer par score de domaine et par poids.
3. Filtrer par disponibilité.
4. Trier par qualité, puis par coût croissant.
5. Si rien ne convient, dégrader. En « full local », s'arrêter et demander plutôt que sortir en silence.

**Le défaut de l'agent est un plafond (décidé).** Un agent ne passe jamais de lui-même à un modèle plus cher que son défaut. Le tri par qualité ne joue qu'en dessous de ce plafond ; monter au-dessus exige une décision humaine.

### Politique et coûts

- Politique de modèles : hébergements autorisés par projet, restreignable à un Space. La règle la plus restrictive gagne.
- Estimation avant, coût réel après. Une génération payante exige la validation d'un humain.
- Modèle local : 0 € de token. L'Historique le montre sans fausser la valeur TJM.

### Tokens par mission dans l'Historique (décidé, construit dans la démo)

Chaque mission montre ce qu'elle a consommé : **tokens lus et tokens écrits**, le **modèle** utilisé, et le détail **par agent** (THREE puis FOURTH) avec les **outils appelés**. La mission reste liée au fichier qu'elle a touché. Ces chiffres sont réels dans la démo ; les missions antérieures à l'enregistrement affichent « — ».

Les compétences et les connecteurs MCP utilisés par l'agent se rattachent à la même ligne dès qu'ils existent dans le produit.

### Évaluer un modèle plus léger (plus tard, hors V1)

Comme chaque tâche garde son agent, son modèle, ses outils et ses tokens, on pourra la rejouer avec un modèle plus léger et comparer le résultat et le coût pour savoir si ce modèle suffit. Rien n'est construit pour l'instant.

### Architecture

Interface `ModelProvider`. LiteLLM gère le texte, la vision, les embeddings et les serveurs compatibles OpenAI. Des adaptateurs médias asynchrones gèrent Fal, WaveSpeed, Higgsfield et ComfyUI.

---

## 🎨 UX — Ce que voit l'utilisateur

Le scoring détaillé (domain_scores, algorithme de résolution) reste **entièrement interne au gateway**. L'utilisateur ne voit jamais de note brute type "75/100".

Piste UX pour le Model Store en tant que produit visible :
- badges simples type **"🥇 Best for code"**, **"⚡ Fastest"**, **"💰 Cheapest"**
- pas de configuration requise pour un usage standard — le matching automatique fait le travail
- possibilité d'override manuel pour les utilisateurs avancés (choisir un modèle nommé plutôt que laisser le gateway résoudre)

---

## ⚠️ Points ouverts / à trancher plus tard

- Méthode exacte de normalisation des scores entre sources hétérogènes (échelles différentes selon les benchmarks)
- Gestion du cold-start pour un domaine sans benchmark standard (ex: `generation_video`)
- Format exact des badges UX (liste fermée vs génération dynamique selon les scores du moment)
- Historique des scores (garder un versioning pour audit / rollback si une source de données devient peu fiable)

---

# 🎯 Missions — Architecture & Traçabilité

## 🎯 Objectif

Le système de Missions donne à Vollen un **historique traçable** de toute action effectuée par un agent, à n'importe quel niveau de la hiérarchie. Il permet de :
- savoir précisément qui a fait quoi, quand, et pour le compte de quelle mission parente
- remonter la chaîne complète en cas de blocage ("d'où vient le problème ?")
- déterminer automatiquement, sans jugement arbitraire d'un agent, si une sous-tâche est critique ou non pour la mission qui la porte

---

## 🏗️ L'arbre des missions calque l'arbre des agents

```
Mission niveau 1 (ONE)          → "Créer le projet Toto : jeu mobile, avec Spaces Design/Dev/..."
    └─ Mission niveau 2 (TWO)     → "Le projet doit avoir une identité visuelle cohérente"
         └─ Mission niveau 3 (THREE)  → "Le Space Design doit produire logo + charte + palette"
              └─ Mission niveau 4 (FOURTH) → "Exporter le logo en SVG/PNG/favicon"
```

Chaque mission enfant référence sa mission parente (`parent_mission_id`) — ça donne une chaîne remontable de bout en bout : si un Micro-agent échoue, on remonte directement jusqu'à la mission niveau 1 dont ça découle.

---

## 📇 Schéma d'une mission

```yaml
mission_id: mission-a1b2c3
level: 4                          # 1=ONE, 2=TWO, 3=THREE, 4=FOURTH
parent_mission_id: mission-x9y8z7  # chaîne de traçabilité complète

assigned_to: agent-fourth-exporter
space_id: space-design
project_id: project-toto

title: "Exporter le logo en SVG/PNG/favicon"
description: "Format attendu pour intégration WebFront"

created_at: 2026-07-28T10:15:00Z
status: in_progress               # created | not_started | in_progress | blocked | cancelled | completed
progress_percent: 60

history:                            # chaque changement d'état, horodaté, attribué
  - timestamp: 2026-07-28T10:15:00Z
    event: created
    by: agent-three-design
  - timestamp: 2026-07-28T10:20:00Z
    event: status_changed
    from: not_started
    to: in_progress
    by: agent-fourth-exporter
  - timestamp: 2026-07-28T11:02:00Z
    event: blocked
    by: agent-fourth-exporter
    reason: "Fichier source introuvable dans published/"
```

### Pourquoi `history` en plus de `status`

Le `status` seul dit *où on en est*. Le `history` dit *ce qui s'est passé et qui en est responsable* — c'est ce qui permet, en cas de souci, de savoir précisément à quel moment et par quel agent le blocage est apparu, plutôt que de juste voir "blocked" sans contexte.

---

## 🔗 Dépendance input → output → input

Une mission ne déclare pas arbitrairement quelles sous-missions sont "bloquantes" — elle déclare son **output attendu**. Le caractère bloquant ou non d'une sous-mission se déduit ensuite automatiquement : bloquante si elle produit un composant requis de cet output, non-bloquante sinon.

```yaml
mission_id: mission-design-identity      # niveau 3
output_schema:
  required:                                # sans ça, pas de livraison possible
    - logo.svg
    - palette.yaml
    - favicon.ico
  optional:                                 # nice-to-have, ne bloque rien
    - dark-mode-variant.svg

sub_missions:                               # niveau 4
  - mission_id: mission-export-svg
    produces: [logo.svg, favicon.ico]
  - mission_id: mission-palette-couleurs
    produces: [palette.yaml]
  - mission_id: mission-variante-dark
    produces: [dark-mode-variant.svg]
```

### Calcul du statut — entièrement déterministe

```
mission complétée  ⟺  chaque élément de output_schema.required
                        a été produit par une sous-mission au statut "completed"

mission bloquée    ⟺  une sous-mission qui produit un élément required
                        est elle-même bloquée, sans alternative

variante dark bloquée → aucun impact, elle n'apparaît pas dans required
```

Plus besoin qu'un agent "décide" si une tâche est critique — c'est mécaniquement vérifiable en comparant `output_schema.required` à l'ensemble des `produces` déjà `completed`. C'est un point de **déterminisme garanti** dans le système (cf. principe général : déterminisme aux points critiques, probabilisme accepté ailleurs comme le RAG sémantique).

---

## ✅ Validation avant promotion — pattern producteur/validateur

Une mission niveau 4 n'est pas `completed` par simple auto-déclaration de l'agent qui l'exécute. Chaque production destinée à devenir `stable/` (cf. Memoire.md) passe par un **agent validateur dédié**, distinct de l'agent producteur.

### Pourquoi un agent séparé, pas une auto-validation

Un agent qui vérifie son propre travail a un biais structurel — s'il s'est trompé sur le format, il risque de se tromper aussi en le validant. Et un validateur générique (qui vérifierait tous les types d'outputs d'un Space) violerait la règle du domaine unique déjà posée (cf. Agent_Store.md) : moins précis, plus de bruit contextuel, moins performant qu'un agent mono-tâche dédié.

```yaml
id: svg-exporter                    # produit le résultat
domain: generation_image
weight: S

id: svg-validator                    # vérifie le résultat, agent séparé
domain: vision
weight: S
requires_capability: vision
skills:
  installed:
    - validate_svg_dimensions
    - validate_svg_format
```

Chaque paire producteur/validateur reste mono-domaine et isolée dans son propre couloir — même logique que l'exemple `seo-analyst` / `seo-writer` déjà posé.

### Le cycle avec boucle de correction

```
Agent FOURTH Exporter
      produit logo.svg
            ↓
Agent FOURTH Validator
      vérifie contre output_schema (format, dimensions, conformité)
            ↓
      ┌─────┴─────┐
      ▼             ▼
   ✅ conforme    ❌ non conforme
      ↓             ↓
promoted_to_stable   retour à Exporter
                       avec le motif de rejet
                       → nouvelle tentative
```

Les deux agents FOURTH restent sous l'autorité du même agent THREE — c'est lui qui orchestre le cycle produit → valide → boucle si besoin, jamais de communication FOURTH↔FOURTH directe (cohérent avec la communication hiérarchique stricte : jamais de saut, seul le niveau au-dessus interroge).

### Trace dans l'historique

```yaml
mission_id: mission-export-svg
produces: [logo.svg]
assigned_to: agent-fourth-svg-exporter
validated_by: agent-fourth-svg-validator   # peut aussi référencer un worker déterministe
                                             # si le contrôle est mécanique (format, dimensions)
                                             # plutôt que qualitatif — cf. Memoire.md, section Agent vs Worker

history:
  - timestamp: 2026-07-28T10:20:00Z
    event: submitted_for_validation
    by: agent-fourth-svg-exporter
  - timestamp: 2026-07-28T10:22:00Z
    event: validation_failed
    by: agent-fourth-svg-validator
    reason: "Dimensions incorrectes : 512x512 attendu, 256x256 produit"
  - timestamp: 2026-07-28T10:24:00Z
    event: retry
    by: agent-fourth-svg-exporter
  - timestamp: 2026-07-28T10:27:00Z
    event: validation_passed
    by: agent-fourth-svg-validator
  - timestamp: 2026-07-28T10:27:05Z
    event: promoted_to_stable
    node: logo.svg
```

👉 La promotion `en-cours → stable` (cf. Memoire.md) devient donc conditionnée à `validation_passed`, jamais automatique sur simple complétion — ça sécurise le déterminisme du système contre une info erronée qui deviendrait source de vérité sans contrôle.

---

## 🔁 Le même schéma sert la dépendance entre Spaces

Le `output_schema` d'une mission niveau 3, c'est exactement ce que le Space produit pour les autres Spaces. Le même schéma sert donc à la fois pour :
1. Le déterminisme interne (quelles sous-missions bloquent la mission de ce Space)
2. La déclaration de dépendance d'un autre Space (WebFront référence directement `mission-design-identity.output_schema.required`, pas un vague "j'ai besoin de Design")

```
Space Design                          Space WebFront
output_schema.required:                required_info:
  - logo.svg          ←────────────────  from: design
  - palette.yaml                          needs: [logo.svg, palette.yaml]
  - favicon.ico
```

Ça donne une chaîne input→output→input traçable et vérifiable de bout en bout — l'esprit `INPUT → PROCESS → OUTPUT` déjà posé dans "concept de Vollen", avec un schéma exploitable programmatiquement plutôt qu'un concept abstrait.

---

## 💾 Stockage

Comme pour les Agents (pas de format externe standard équivalent), les missions vivent en **base de données** — ça permet de requêter facilement "toutes les missions bloquées du projet Toto", "temps moyen de complétion niveau 4", etc.

Le **worklog** (fichier markdown par Space) reste le journal narratif lisible humainement / par d'autres outils IA — les deux se complètent : le worklog raconte, la mission structurée en base est ce qui se requête et se calcule.

---

## ⚠️ Points ouverts / à trancher plus tard

- Qui a l'autorité de créer une mission à un niveau donné : uniquement le niveau juste au-dessus (cohérent avec la communication hiérarchique stricte), ou aussi ONE/TWO peuvent créer directement une mission niveau 4 dans un cas exceptionnel ?
- Gestion du cas où une sous-mission `required` échoue définitivement (pas juste bloquée temporairement) — la mission parente est-elle automatiquement `cancelled`, ou reste-t-elle `blocked` en attente d'une intervention ?
- Faut-il une limite de profondeur ou de nombre de sous-missions par mission pour éviter l'éclatement excessif d'une tâche ?

---

# 🧠 Mémoire — Architecture & RAG

## 🎯 Objectif

Le système de mémoire est le système nerveux central de Vollen. Il permet à chaque agent, à n'importe quel niveau, d'accéder au contexte dont il a besoin — ni trop (bruit, coût), ni trop peu (incohérence, décisions désalignées du reste du projet).

---

## 🏗️ Structure du graph — calque la hiérarchie

```
Project
├── Space
│   ├── Agent
│   │   ├── Task
│   │   ├── Document
│   │   └── Decision
│   └── Assets
```

Chaque niveau de la pyramide d'agents (ONE / TWO / THREE / FOURTH, cf. Agent_Store.md) a un scope mémoire correspondant :

| Agent | Scope mémoire | Portée |
|---|---|---|
| ONE (Macro-brain) | cross-projets | vue globale de tout Vollen |
| TWO (Main-brain) | Project | vision, KPIs, objectifs, historique de tout le projet |
| THREE (Sub-brain) | Space | contexte spécifique du Space, source de vérité de son domaine |
| FOURTH (Micro-brain/agent) | Task | mémoire individuelle, spécialisation, historique d'exécution |

---

## 🔐 Isolation au niveau Projet — pas entre Spaces

La barrière de confidentialité réelle n'est **pas entre Spaces d'un même projet**, mais entre projets. Comme dans une entreprise, les services d'une même boîte voient ce qui se passe chez leurs collègues — la frontière, c'est l'extérieur (un autre projet, un autre client).

```
Projet Toto = l'entreprise (frontière d'isolation réelle)
    ├── Space Design    ┐
    ├── Space WebFront    ├── tous visibles entre eux, comme des collègues
    └── Space Data        ┘

Projet Autre = une autre entreprise, totalement invisible depuis Toto
```

Même logique que les Vaults (Vollen_concept.md) : isolation au niveau Projet, référencement libre à l'intérieur.

### Maturité du contenu — en-cours vs stable, pas privé vs publié

Le vrai besoin n'est pas de cacher du contenu aux autres Spaces, mais de distinguer un contenu **encore mouvant** (brouillon, pas validé) d'un contenu **stabilisé** (source de vérité). Les deux restent visibles et consultables dans le projet — la différence porte sur leur poids dans le re-ranking du RAG : le contenu stable remonte en priorité, le contenu en-cours reste accessible mais signalé comme non-définitif.

```
space-design/
├── worklog.md              # journal d'activité, toujours visible dans le projet
├── en-cours/                 # brouillons, encore mouvants
│   └── logo-v3-draft.svg
└── stable/                    # source de vérité, priorisé dans le Context Pack
    ├── logo-final.svg
    └── charte-graphique.md
```

### Ce que ça permet

Un Space (ex: Writer) peut retrouver directement une info stable d'un autre Space (ex: la charte graphique de Design) via RAG classique, **sans avoir à interroger l'agent Design en direct à chaque fois**. La communication Space↔Space directe (cf. Agent_Store.md — communication hiérarchique + horizontale entre pairs) reste nécessaire uniquement pour ce qui n'est **pas encore stabilisé** (une tâche à produire, pas une info déjà fiable).

### Versioning via l'historique des missions

Le passage `en-cours → stable` n'est pas un mécanisme séparé — c'est un **événement de mission**, tracé dans le `history` défini dans Missions.md. Ce passage n'est **jamais automatique sur simple complétion** : il est conditionné à la validation par un agent validateur dédié, distinct de l'agent producteur (cf. Missions.md — pattern producteur/validateur, boucle de correction).

```yaml
history:
  - timestamp: 2026-07-28T10:27:00Z
    event: validation_passed
    by: agent-fourth-svg-validator
  - timestamp: 2026-07-28T10:27:05Z
    event: promoted_to_stable
    node: logo-final.svg
    by: agent-three-design
    mission_id: mission-export-svg
```

Ça donne gratuitement un historique de versioning : on sait exactement quand, par quel agent, et après quelle validation un contenu est passé de brouillon à source de vérité, sans système parallèle à maintenir.

### Qui écrit la mémoire, à chaque niveau

Chaque niveau d'agent est propriétaire de l'écriture à son propre niveau — pas d'écriture directe en cascade :

| Niveau | Écrit dans | Portée |
|---|---|---|
| ONE | mémoire cross-projets | vue globale |
| TWO | `agent-toto.md`, `project.md` | mémoire du projet |
| THREE | fichiers du Space (`worklog.md`, `stable/`, `en-cours/`) | mémoire du Space |
| FOURTH | ne écrit pas directement — remonte à THREE | cohérent avec la communication hiérarchique stricte |

Un Micro-agent (FOURTH) termine sa tâche → le résultat remonte à l'agent THREE, qui met à jour le worklog et décide si le résultat passe en `stable/`. Ça évite que plusieurs Micro-agents écrivent en parallèle dans le même fichier sans coordination.

### Mise à jour d'une info stable — pas de mécanisme séparé

Une info stable qui devient obsolète n'a pas besoin d'un mécanisme de rollback dédié : la mettre à jour, c'est simplement créer une **nouvelle mission** qui produit une nouvelle version du même nœud, suivant le même cycle que toute autre production (produit → validé par l'agent validateur dédié → `promoted_to_stable`, cf. Missions.md). Le `history` du nœud garde la trace chronologique complète de toutes les versions — pas de système parallèle de versioning à construire.

### Visibilité des blocages — acquise par construction

Un Micro-agent (FOURTH) bloqué le signale dans le `history` de sa mission. Comme THREE lui a assigné cette mission et met à jour le worklog du Space en continu, il est **nécessairement informé**. TWO, en lisant les worklogs de tous ses Spaces, a la même visibilité au niveau projet — aucun mécanisme de notification séparé n'est requis, c'est une conséquence directe du modèle d'écriture mémoire par niveau déjà posé.

```
Besoin d'info stable/déjà connue  → RAG sur le graph global (rapide, pas de latence agent)
Besoin d'une tâche/production      → Communication directe Space↔Space
                                       → résultat → stabilisé → devient RAG la prochaine fois
```

---

## ⚙️ Pipeline de retrieval — où le RAG intervient

RAG (Retrieval-Augmented Generation) n'est pas un composant isolé chez Vollen — c'est la combinaison de plusieurs étapes du pipeline :

```
User Query (ex: Writer cherche "la charte graphique")
        ↓
Filtrage du scope (Memgraph)
   → quels Spaces/nœuds sont légitimement accessibles
        ↓
Recherche parallèle, uniquement dans ce scope filtré :
   ├── Graph (Memgraph)        → relations structurelles
   ├── Vector search (Qdrant)   → similarité sémantique (le sens)
   └── Lexical search (Meilisearch) → correspondance mot-clé exacte
        ↓
Re-ranking (fusion des 3 résultats)
        ↓
Context Pack (5-10 nœuds max)
        ↓
Agent SLM répond
```

### Règle de sélection (re-ranking)

```
Score final =
  Scope
  + Graph (relations)
  + Sémantique (vector)
  + Lexical
  + Fraîcheur
  + Importance
```

---

## 🎯 Déterminisme aux points critiques

Le retrieval sémantique (Qdrant) est **probabiliste par nature** — c'est voulu, ça permet de retrouver du contenu par le sens sans connaître le nom exact du fichier. Mais rien ne garantit qu'une info structurellement nécessaire remonte dans le top du Context Pack si la question posée est trop vague.

### Principe général

```
Points critiques → toujours déterministes
Points ouverts    → probabilistes, acceptés

Déterministes :
  - Résolution Agent → Model (Model_Store.md)
  - Communication hiérarchique (qui parle à qui)
  - Context obligatoire (required_info / output_schema)
  - Placement/scope d'un agent au moment de l'install

Probabilistes (acceptés) :
  - Découverte de contenu (RAG sémantique)
  - Scoring de qualité (modèles, skills)
  - Recommandations du Store
```

### Le mécanisme : `required_info`, porté par la mission du Space

Plutôt qu'un flag arbitraire posé agent par agent, la dépendance obligatoire est déclarée au niveau de la **mission** du Space (cf. Missions.md) — elle s'appuie directement sur l'`output_schema.required` de la mission dont dépend l'info :

```yaml
# space-webfront/mission.md
space_id: webfront

required_info:                          # déterministe, hors scoring RAG
  - from_space: design
    what: [logo, palette-couleurs, charte-graphique]
    source: mission-design-identity.output_schema.required
```

Ces références sont **toujours injectées** dans le Context Pack, indépendamment du score de pertinence calculé par le RAG — elles occupent des slots garantis, le reste du pack étant rempli par la recherche classique selon la question posée.

### Exemple concret : ligne éditoriale conditionnée au statut légal

```yaml
# space-legal/stable/statut-marques.yaml
personnages:
  - nom: "Mascotte A"
    statut: protected           # not_filed | filed_pending | protected
    date_depot: 2026-06-15
    numero_depot: "FR4812345"
  - nom: "Mascotte B"
    statut: filed_pending        # en cours, pas encore de SIRET
  - nom: "Mascotte C"
    statut: not_filed
```

```yaml
# space-write/mission.md ou space-marketing/mission.md
required_info:
  - from_space: legal
    what: [statut-marques]
    reason: "la ligne éditoriale dépend du statut de protection de chaque personnage"
```

N'importe quel agent Write/Marketing qui décide s'il peut publier du contenu sur "Mascotte B" a automatiquement ce statut injecté dans son Context Pack — jamais soumis au hasard du RAG sémantique.

Les infos globales au projet (forme juridique, SIRET) vivent au niveau **TWO** (`project.md`), pas dans un `required_info` explicite — TWO a déjà une portée cross-Spaces par défaut :

```yaml
# project.md
identity:
  forme_juridique: null           # "en cours d'immatriculation" tant que pas de SIRET
  siret: null
```

### Snapshots — réduction du bruit pour les SLM

- résumé projet
- résumé Space
- résumé feature

👉 utilisés en priorité, réduisent le bruit, optimisent les performances des SLM aux niveaux bas de la hiérarchie (FOURTH notamment).

---

## ⚙️ Agent vs Worker — tout ne doit pas consommer des tokens

Le déterminisme aux points critiques ne suffit pas si l'exécution elle-même est confiée à un LLM quand ce n'est pas nécessaire. Toute tâche de **collecte, calcul ou synchronisation** qui ne demande aucun jugement n'a pas besoin d'un agent.

```
AGENT (LLM-backed)                    WORKER (déterministe, sans LLM)
  - domain, weight,                     - simple code/cron/script
    model_requirements                  - zéro token, zéro modèle
  - consomme des tokens                 - vitesse native, coût quasi nul
  - création, raisonnement,             - récupération de données,
    interprétation, stratégie,            calculs, agrégations,
    décision                              appels MCP bruts
```

### Où vit un Worker : un mode d'intégration, pas un agent installable

Pas de fiche Agent Store séparée — un Worker est un **mode d'utilisation** d'une intégration MCP déjà présente dans le Vault :

```yaml
# Vault du Space Marketing
integrations:
  mcp:
    - id: instagram-insights
      mode: worker                    # synchronisation planifiée, déterministe
      frequency: hourly
      writes_to: stable/marketing/instagram-stats.json

    - id: gmail
      mode: agent_invoked              # appelé à la demande PAR un agent
```

### Ce que produit un Worker : un `job_run`, plus léger qu'une Mission

Un Worker n'appartient à aucune hiérarchie d'agents — pas de `parent_mission_id`, pas d'`assigned_to`, puisqu'aucune décision n'a été prise :

```yaml
job_run_id: job-a1b2c3
worker: instagram-insights-sync
space_id: space-marketing
started_at: 2026-07-28T14:00:00Z
finished_at: 2026-07-28T14:00:04Z
status: success                   # success | failed
output_node: stable/marketing/instagram-stats.json
```

Le Worker écrit **directement** en `stable/` — pas de cycle producteur/validateur (rien à juger dans une donnée brute correctement récupérée), juste un check technique intégré au Worker lui-même (réponse API valide, format correct).

### `validated_by` devient polymorphe (cf. Missions.md)

```yaml
validated_by: worker-format-check      # mécanique (dimensions, format) → Worker, gratuit
# vs
validated_by: agent-fourth-brand-check  # qualitatif (respect de l'identité de marque) → Agent, coûte des tokens
```

### Règle par défaut

Collecte de données périodiques (analytics, stats, mails entrants) → **Worker**. Action ponctuelle décidée dans l'instant (rédiger, publier, répondre) → **Agent** (`agent_invoked`).

---

## ⚠️ Règles critiques

### ❌ À éviter
- envoyer toute la mémoire d'un Space à un agent externe
- utiliser uniquement le graph (relations sans le sens)
- utiliser uniquement les embeddings (le sens sans les relations structurelles)
- LLM partout, même pour des tâches simples

### ✅ À faire
- limiter le Context Pack à 5–10 nœuds
- structurer les données (JSON / résumé), jamais de texte brut non structuré
- prioriser : décisions, tâches actives, docs clés, `required_info`

---

## 🎯 Règle d'or (héritée de Memoire_graph)

👉 Plus tu descends dans la hiérarchie → plus c'est simple et rapide (SLM, mémoire restreinte au Task)
👉 Plus tu montes → plus c'est intelligent et rare (LLM, mémoire élargie au Project/cross-projets)

---

## 🔄 required_info — évolutif, pas figé

Le `required_info` d'un Space (cf. Missions.md) n'est pas figé à sa création. Un Space peut découvrir en cours de projet une dépendance non anticipée (ex: WebFront réalise qu'il a aussi besoin d'infos du Space Data) — figer la liste bloquerait ce cas réel. Seuls TWO ou THREE peuvent l'ajouter, jamais un FOURTH, cohérent avec la communication hiérarchique stricte.

---

# 🖥️ Space — Expérience & Intégration technique

## 🎯 Objectif

Ce document couvre deux aspects complémentaires d'un Space :
1. **L'expérience (UX)** — comment on navigue dans un Space, ce qu'on y voit
2. **L'intégration technique** — comment les outils (Konva, Monaco, Penpot...) sont réellement embarqués sans alourdir l'application

---

## 🧭 Navigation d'un Space — sidebar + zone centrale

```
┌──────┬─────────────────────────────────┐
│  🗨️   │                                   │
│  🎨   │        ZONE CENTRALE              │
│  📋   │   (contenu selon l'onglet actif)  │
│  📊   │                                   │
│  🔐   │                                   │
└──────┴─────────────────────────────────┘
```

### 1. Chat (par défaut)
Conversation avec l'agent THREE (chef du Space), façon Perplexity — champ de saisie central, historique de conversation. C'est l'entrée principale : on dicte, l'agent THREE orchestre ses FOURTH en coulisses.

### 2. Canvas / Output
L'élément graphique produit lui-même (Konva/Monaco/WaveSurfer selon le type de Space, cf. section Intégration technique). C'est ici que le travail des agents est visible **en direct**, et que l'utilisateur édite **directement dans le même state** que les agents — pas deux systèmes à réconcilier.

Ce n'est pas un écran plat : c'est toujours "je choisis quoi regarder" puis "je le regarde/édite" — un **sélecteur d'assets** en amont du viewport principal, dont la forme change selon le type de Space :

```
Onglet Canvas/Output
    ├── Sélecteur d'assets (liste, arbre, ou galerie selon le Space)
    └── Viewport actif (l'outil spécialisé, affiche ce qui est sélectionné)
```

| Space | Forme du sélecteur | Viewport |
|---|---|---|
| Design | Galerie spatiale (canvas infini, plusieurs frames côte à côte, façon Figma) | Le canvas lui-même sert aussi de sélecteur — pas de liste séparée |
| Coding | Arbre de fichiers classique (paradigme VS Code natif) | Monaco |
| Audio | Liste de clips/pistes (media bin) | WaveSurfer, une waveform à la fois |
| Movie | Media bin (sources : clips bruts + assets importés d'autres Spaces) + timeline de montage active | Timeline multi-piste |
| Data | Liste de datasets/tables | Grille DuckDB |
| Write | Liste de documents façon Notion | Éditeur TipTap |

Les statuts `en-cours/` et `stable/` (cf. Memoire.md) apparaissent tous les deux dans le sélecteur, distingués par un badge visuel ("brouillon" vs "validé") plutôt que deux dossiers séparés — cohérent avec le fait que les deux restent visibles dans le projet, seule leur priorité de re-ranking diffère.

Sous-vue **Fichiers** (façon Finder) : pour les Spaces où le sélecteur est déjà une liste/arbre (Coding, Audio, Data, Write), cette sous-vue *est* le sélecteur lui-même — pas une vue distincte à maintenir en plus.

### 3. Missions
Deux vues sur la même donnée sous-jacente (missions filtrées par `space_id` de ce Space uniquement, cf. Missions.md) :
- **Timeline** — liste chronologique : mission créée à Xh, terminée à Yh, par quel agent
- **Board** — colonnes `not_started / in_progress / blocked / completed`, vue d'ensemble rapide

### 4. Stats
Dashboard agrégé du Space : missions actives, taux de complétion, missions bloquées, temps moyen d'exécution. Lecture agrégée des mêmes missions que l'onglet précédent, orientée métriques.

### 5. Vault
Agents installés dans ce Space, Skills, MCP/CLI connectés, secrets/clés — référencées depuis le vault projet (modèle hybride déjà validé : global référencé + secrets propres au Space si besoin).

---

## 🏢 Scope des Missions : Space vs Projet

Chaque mission a déjà un `space_id` (cf. Missions.md) — le scope "propre à chaque Space" existe nativement dans le schéma, pas besoin d'un mécanisme séparé.

```
Vue Space (THREE)                Vue Projet (TWO)
   ↓                                   ↓
Missions filtrées                  Missions agrégées
par space_id = ce Space              de TOUS les Spaces
   ↓                                   ↓
Timeline/Board détaillé,           Vue synthétique :
propre à ce Space                   "Design: 3 bloquées,
                                      WebFront: 12 en cours..."
```

Au niveau Projet, l'agent TWO expose cette vue agrégée sans dupliquer la donnée — même base de missions, juste une requête différente (filtrée vs groupée par Space).

---

## ⚙️ Intégration technique des outils

### Deux catégories, deux stratégies

| | Librairies JS légères | Applications complètes |
|---|---|---|
| Exemples | Monaco, TipTap, Konva, Excalidraw, Three.js, WaveSurfer.js, DuckDB (WASM) | Penpot, Blender, Kdenlive, Metabase, Code-Server, Theia |
| Nature | Composant JS importé directement dans le frontend | Application serveur complète, avec sa propre UI/backend |
| Poids | Léger, tourne côté client | Lourd, tourne comme service séparé |
| Intégration | Embarquée dans le bundle Vollen | Jamais dans le bundle — iframe ou API proxy |

### Pourquoi éviter les applications complètes en iframe pour le comportement par défaut

Trois contraintes s'y opposent :
1. **Cohérence visuelle** — une app comme Penpot a sa propre UI, impossible à restyliser pour matcher la charte Vollen (violet/teal/amber/rose, Syne/DM Sans)
2. **Travail des agents visible en direct** — une iframe est une boîte noire, communicable seulement via `postMessage`. Aucune garantie de synchronisation temps réel si un agent modifie un fichier en arrière-plan
3. **Édition manuelle fluide** — l'utilisateur éditerait dans le modèle de données de l'app externe, déconnecté du modèle Vollen. Fusionner "ce que l'agent a produit" et "ce que l'utilisateur modifie" devient un problème de synchronisation entre deux systèmes

### La solution : Vollen possède le modèle de données

```
Agent FOURTH produit un SVG
        ↓
Écrit dans le state partagé (même modèle que le canvas)
        ↓
Le canvas re-render automatiquement — live, sans reload
        ↓
Utilisateur clique et modifie directement dans le même canvas
        ↓
Sa modification devient elle-même une nouvelle mission tracée
```

Agent et utilisateur travaillent dans le **même espace de données** — pas deux systèmes à réconcilier.

### Chargement à la demande (code-splitting par type de Space)

```
Utilisateur ouvre un Space "Write"
  → charge uniquement le bundle TipTap
  → jamais Monaco, jamais Three.js, jamais WaveSurfer

Utilisateur ouvre un Space "Coding"
  → charge uniquement le bundle Monaco
```

Dynamic imports Next.js — chaque Space ne télécharge que ce dont il a besoin.

### Preview du Space Coding — deux niveaux, pas un seul

Pas de dépendance à un déploiement complet (Vercel) pour l'itération continue — trop lent, casse le hot-reload attendu (VS Code, Claude Code, Antigravity). Le bon modèle est celui des IDE cloud (Replit, Gitpod) : le conteneur du Space expose directement son port de dev via un tunnel propre à Vollen, sans étape de build.

```
Conteneur Coding Space (Vollen)
      ↓ dev server tourne en interne (npm run dev)
Vollen reverse-proxy
      ↓ expose le port sur une URL propre à Vollen
        ex: preview-{space_id}.vollen.app
      ↓
Accessible depuis n'importe quel appareil
(desktop, mobile — c'est une vraie URL web, pas un localhost)
```

| Type | Usage | Mécanisme |
|---|---|---|
| **Preview live (dev)** | Itération continue, hot-reload instantané | Tunnel interne Vollen → conteneur, pas de build |
| **Preview stable (partage)** | Version figée à montrer à un client | Déploiement Vercel réel, déclenché à chaque `promoted_to_stable` (cf. Memoire.md) |

---

## 📇 Matrice par type de Space

| Space | Outil retenu | Statut |
|---|---|---|
| Write | TipTap | ✅ Full contrôle, léger |
| Coding | Monaco | ✅ Déjà pensé pour l'embed |
| Graphic | Konva / Fabric.js | ✅ Bon niveau de fonctionnalités |
| Audio | WaveSurfer.js | ✅ Suffisant pour l'usage |
| Data | DuckDB (WASM) + grille custom | ✅ Tourne même côté client |
| 3D | Three.js, potentiellement WebGLStudio.js | 🟡 À valider : maturité du projet, modèle de données assez ouvert pour écriture agent en live |
| Movie | Aucun équivalent léger convaincant identifié | ❌ Vrai point dur — voir options ci-dessous |
| Build | Vite / Docker + topologie infra (Memgraph, DuckDB, Recharts) | ✅ Étendu — voir section dédiée |

### Cas des outils sans UI (FFmpeg)

FFmpeg n'a pas d'interface — moteur de traitement pur (CLI), appelé en backend par l'UI du Space (timeline custom). Peut tourner côté serveur uniquement, sans conteneur dédié par utilisateur.

### Cas Movie / 3D avancé — options si aucun équivalent léger ne convient

- **V1 pragmatique** — éditeur maison volontairement plus simple (timeline basique Canvas/Three.js), moins puissant qu'un Kdenlive mais 100% intégré et cohérent
- **V2 optionnelle** — proposer l'outil complet (Kdenlive, Blender) en conteneur, réservé aux power users en "mode pro", jamais le mode par défaut

---

## ⚙️ Space Build — le poste DevOps / architecte cloud

Build ne se limite pas à la compilation/export — c'est le Space qui incarne le métier DevOps de l'entreprise virtuelle, au même titre que Design incarne le designer et Legal le juriste. Compilation/déploiement et suivi d'infra sont deux moments du même cycle de vie (build → deploy → run), pas deux natures différentes — donc pas de Space "Infra" séparé.

```
Space Build
  Canvas/Output
    ├── Artefacts & Logs    (build, export, .apk/.ipa)
    └── Infra                (topologie temps réel, cf. schéma plus haut)
```

### Onglets

| Onglet | Contenu |
|---|---|
| Chat | Discussion avec l'agent THREE Build — diagnostics, conseils |
| Canvas/Output | Topologie + Logs/Artefacts |
| Missions | Historique des déploiements, changements d'infra, incidents |
| Stats | Uptime global, temps de build moyen, incidents/mois |
| Vault | Credentials Vercel/Railway/Supabase, tokens d'accès |

### Répartition Agent / Worker (cf. Memoire.md)

La collecte (ping, statut, métriques) reste des **Workers** — l'agent THREE interprète et conseille à la demande, jamais n'exécute seul une action coûteuse/irréversible (upgrade de plan, migration de provider) : il prépare, l'utilisateur valide.

- *"Pourquoi la latence a augmenté cette semaine ?"* → croise logs de déploiement et métriques historiques
- *"Supabase approche son quota"* → détecte la tendance via les snapshots des Workers, propose une action
- *"Le déploiement d'hier a cassé quelque chose ?"* → consulte l'historique des missions de déploiement

### Modèle de données topologie

Chaque service = un nœud **Memgraph** (fournisseur, état, capacité, dernière vérification). Chaque dépendance = une arête déclarée manuellement (pas détectée automatiquement — trop risqué de deviner une topologie réseau). Historique des changements (upgrade de plan, migration de provider) tracé comme le `history` des Missions, appliqué à l'infra plutôt qu'aux productions créatives.

### Stack

| Besoin | Outil |
|---|---|
| Topologie / relations entre services | Memgraph |
| Historique de métriques (CPU, latence dans le temps) | DuckDB (déjà dans la stack Data, pas de nouvel outil) |
| Rendu graphique (charts, topologie) | Recharts — jamais Grafana embarqué en iframe, cohérent avec le principe "Vollen possède ses données et son UI" |
| Health-checks | Workers via connecteurs MCP par provider (ex: Vercel) |

---

## ⚠️ Points ouverts / à trancher plus tard

- WebGLStudio.js (candidat pour le Space 3D) — vérifier maturité, activité de maintenance, et ouverture du modèle de données pour l'écriture agent en temps réel
- Définir précisément le contenu de l'éditeur maison "V1 pragmatique" pour Movie (quelles fonctionnalités minimales : trim, transitions basiques, export ?)
- Comment un Space en "mode pro" (conteneur externe) s'intègre malgré tout dans le système de missions/historique — le conteneur doit-il notifier Vollen de chaque action, ou seulement à l'export final ?

---

# 🏢 OPS Spaces — Legal, Finance, Marketing, Comms

## 🎯 Objectif

Les 8 Spaces définis dans "type_de_space" (Write, Graphic, Coding, Movie, 3D, Audio, Data, Build) couvrent la **production de contenu** — ils fabriquent des assets. Aucun ne couvre les activités **opérationnelles** d'une entreprise réelle : marque déposée, réseaux sociaux, mails, chiffre d'affaires.

Les **OPS Spaces** forment une troisième catégorie, en plus des CORE SPACES et EXTENSIONS déjà posés :

```
🧩 CORE SPACES      → Write, Graphic, Coding, Movie, 3D
🧩 EXTENSIONS         → Audio, Data, Build
🧩 OPS SPACES (nouveau) → Legal, Finance, Marketing, Comms
```

---

## 🏗️ Principe commun aux 4 OPS Spaces

Contrairement aux Spaces créatifs (chacun avec un outil spécialisé différent — Monaco, Konva, WaveSurfer...), les OPS Spaces **réutilisent** les composants déjà construits pour les Spaces créatifs. Pas de nouvelle brique UI à développer :

| OPS Space | Viewer réutilisé | Source |
|---|---|---|
| **Finance** | Grille de données (CSV/Excel) | Composant du Space **Data** (DuckDB) |
| **Legal** | Visionneuse de documents/contrats | Composant du Space **Write** (TipTap) ou viewer PDF |
| **Marketing** | Canvas de widgets (graphiques, comparatifs) | Recharts, composition custom |
| **Comms** | Liste de threads/conversations | Proche du sélecteur de documents (Write), adapté aux emails |

Ce qui différencie un OPS Space, ce n'est **jamais l'outil affiché** — c'est les **agents installés** et les **intégrations MCP/CLI/browser** connectées (Stripe pour Finance, DocuSign/INPI pour Legal, Meta/Instagram API pour Marketing, Gmail API pour Comms).

---

## 🧑‍⚖️ Space Legal

**Viewer** : documents/contrats (TipTap ou PDF)

**Cas d'usage type** : dépôt de marque (INPI), mentions légales, statuts de société, contrats.

**Intégrations** : `browser` pour naviguer sur des registres sans API (INPI, RCS) — cf. Agent_Store.md, capacité `browser` avec distinction lecture (vérification, autonome) vs action (dépôt, validation humaine requise).

**Source de vérité stockée** : statut de protection par élément (marque, personnage...), mis à jour rarement (pas de polling constant — vérification manuelle ou Worker à très basse fréquence, event-driven après une action).

```yaml
# space-legal/stable/statut-marques.yaml
personnages:
  - nom: "Mascotte A"
    statut: protected           # not_filed | filed_pending | protected
    date_depot: 2026-06-15
    numero_depot: "FR4812345"
```

Cette donnée devient un `required_info` pour d'autres Spaces (ex: Write/Marketing, dont la ligne éditoriale dépend du statut de protection) — cf. Memoire.md.

---

## 💰 Space Finance

**Viewer** : grille de données (réutilise le composant Data/DuckDB)

**Cas d'usage type** : chiffre d'affaires, coûts mensuels, agrégation Stripe/comptabilité.

**Exécution** : quasi-exclusivement des **Workers**, pas des agents — un calcul de CA ou une agrégation de coûts est déterministe, ne demande aucun raisonnement (cf. Memoire.md, section Agent vs Worker). L'agent THREE Finance n'intervient que pour interpréter ces données à la demande via le Chat ("pourquoi les coûts ont augmenté ce mois-ci ?").

---

## 📣 Space Marketing

**Viewer** : Canvas de widgets dynamique, pas un dashboard générique

```
┌─────────────┬─────────────┬─────────────┐
│  Instagram    │  TikTok       │  YouTube      │
│  📈 +2.3k        │  📈 +890         │  📈 +410         │
├─────────────┴─────────────┴─────────────┤
│  Trafic Site Web                              │
├───────────────────┬───────────────────┤
│  Comparaison concurrents  │  Campagnes actives     │
└───────────────────┴───────────────────┘
```

**Génération dynamique des cartes** — pas de layout figé : chaque intégration MCP connectée dans le Vault génère automatiquement sa carte correspondante.

```yaml
# Vault Marketing
integrations:
  mcp:
    - id: instagram-insights     # → génère la carte Instagram
      mode: worker
      frequency: hourly
    - id: tiktok-analytics         # → génère la carte TikTok
      mode: worker
    - id: google-analytics          # → génère la section Trafic Site
      mode: worker
    - id: meta-ads                   # → génère la carte Campagnes
      mode: worker
```

**Exécution** : collecte en **Worker** (récupération/stockage de stats, aucun raisonnement) ; le **Chat avec THREE** reste le canal d'interprétation stratégique ("qu'est-ce qui marche le mieux ce mois-ci", suggestions) — les deux lisent la même mémoire `stable/`, jamais deux systèmes séparés.

---

## ✉️ Space Comms

**Viewer** : liste de threads (boîte mail)

**Cas d'usage type** : réception, lecture, rédaction de réponses.

**Exécution mixte** :
- Synchronisation de la boîte mail (Gmail API / Microsoft Graph, plutôt qu'IMAP/POP brut pour la sécurité OAuth) → **Worker**
- Rédaction d'une réponse intéressante → **Agent**, appelé à la demande (`mode: agent_invoked`)
- Envoi effectif → pattern producteur/validateur : l'agent rédige le brouillon, l'envoi réel passe par validation humaine explicite (jamais d'envoi automatique)

---

## 🧠 Rôle de TWO enrichi

TWO lit déjà les worklogs/`stable/` de tous ses Spaces (Memoire.md). En ajoutant les OPS Spaces, sa vue d'ensemble couvre naturellement toute l'entreprise, pas seulement la partie créative — sans logique spéciale à coder par Space :

```
Agent TWO (vue projet)
  ├── Legal      → statut dépôt de marque, mentions légales
  ├── Design      → assets validés en stable/
  ├── Web (Build)  → site en ligne, dernier déploiement
  ├── Marketing    → trafic, insights réseaux, campagnes actives
  └── Finance      → chiffre d'affaires, coûts mensuels
```

---

## ⚠️ Points ouverts / à trancher plus tard

- Fréquence exacte de vérification pour les statuts Legal peu changeants (event-driven pur, ou Worker mensuel de sécurité en complément ?)
- Le Space Comms doit-il supporter plusieurs boîtes mail simultanées (une par plateforme/marque), ou une seule par projet ?
- Format exact du Marketing Canvas quand plusieurs dizaines d'intégrations sont connectées (pagination, groupement par catégorie de plateforme ?)
