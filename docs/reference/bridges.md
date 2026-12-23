# 🌉 Bridges — Ponts entre clusters de mémoire

## 🎯 Objectif

Le système de mémoire (cf. Memory.md) pose une isolation au niveau **Projet** : chaque projet est une "entreprise" fermée, invisible depuis les autres. C'est le bon défaut (confidentialité, bruit minimal), mais il crée un problème réel : un utilisateur qui cite un projet existant (ex : *Talkie Walkie*) depuis un autre projet n'obtient aucun contexte, puisque l'information vit dans un cluster que l'agent courant ne peut pas voir.

Les **Bridges** comblent ce trou. Ils permettent de :
- connecter explicitement un cluster à un autre, sans casser l'isolation par défaut
- donner à un projet l'accès à la mémoire *stabilisée* d'un autre projet
- ouvrir un cluster à une autre personne via un accès scopé (type clé API)
- alimenter un cluster par upload (fichier, image, document)
- rendre le tout visualisable (façon graph view Obsidian) sans que le visuel soit le cœur du système

---

## 🧠 Vocabulaire

```
Cluster   = le graph mémoire d'un Projet (TWO + ses Spaces + leurs nœuds)
Bridge    = une arête déclarée ENTRE deux clusters
Scope     = ce que le bridge expose du cluster cible
Compte    = l'ensemble des clusters d'un utilisateur (vu par ONE)
```

```
Compte Alex (ONE, cross-projets)
   ├── Cluster Projet A ─────bridge────→ Cluster Projet B
   ├── Cluster Projet B
   └── Cluster Projet C ←────bridge───── Cluster Projet A
```

👉 **Le graph n'est pas un objet "beau à regarder"** : c'est la structure de liens (Memgraph) qui a de la valeur. Le rendu visuel est une couche UI par-dessus (cf. section Visualisation).

---

## 🔗 Principe : un bridge est déterministe, jamais deviné par le RAG

Cohérent avec le principe posé dans Memory.md (*points critiques = déterministes, découverte = probabiliste*) :

```
Déterministes :
  - Existence du bridge (déclaré, jamais inféré)
  - Scope exposé (liste explicite)
  - Permissions (lecture seule, révocable)
  - Qui peut créer/révoquer un bridge

Probabilistes (acceptés) :
  - Quels nœuds du cluster cible remontent dans le Context Pack
    (RAG classique, mais restreint au scope du bridge)
```

Sans bridge → aucune fuite possible entre projets. Avec bridge → le scope de recherche s'étend, **uniquement** dans ce que le bridge autorise.

---

## 📇 Schéma d'un Bridge

```yaml
bridge_id: bridge-a1b2c3
type: internal                     # internal (même compte) | external (autre utilisateur)

source_cluster: project-toto       # celui qui LIT
target_cluster: project-talkie-walkie   # celui qui est LU

scope:
  level: stable_only               # snapshots_only | stable_only | space | full_project
  spaces: []                       # vide = tous ; sinon liste de space_id
  include_snapshots: true          # résumés projet/Space toujours inclus

permissions:
  access: read_only                # V1 : lecture seule, jamais d'écriture via bridge
  revocable: true
  expires_at: null                 # obligatoire pour type: external

retrieval:
  max_nodes_in_pack: 3             # slots max du Context Pack alloués au bridge (sur 5-10)
  weight_modifier: 0.8             # pénalité de re-ranking vs contenu du cluster local

created_by: user                   # JAMAIS un agent (un agent peut seulement proposer)
proposed_by: agent-one             # optionnel : qui a suggéré le bridge
created_at: 2026-08-02T09:30:00Z
status: active                     # proposed | active | paused | revoked | expired

history:
  - timestamp: 2026-08-02T09:28:00Z
    event: proposed
    by: agent-one
    reason: "Nom 'Talkie Walkie' cité, connu dans un autre projet du compte"
  - timestamp: 2026-08-02T09:30:00Z
    event: activated
    by: user
```

### Pourquoi `history` ici aussi
Même logique que les Missions : on doit pouvoir répondre à "qui a ouvert ce pont, quand, et pourquoi". Un accès cross-cluster est un événement sensible, il est tracé comme tel.

---

## 🧱 Niveaux de scope

| Niveau | Ce qui est exposé | Usage typique |
|---|---|---|
| `snapshots_only` | Résumé projet + résumés de Spaces | Simple référence : "sache que ce projet existe et ce qu'il fait" |
| `stable_only` | Snapshots + contenu `stable/` validé | **Défaut recommandé** — source de vérité, pas de brouillons |
| `space` | Un ou plusieurs Spaces précis (stable/) | Ex : seul le Space Design d'un autre projet |
| `full_project` | Tout, y compris `en-cours/` | Cas exceptionnel, confirmation explicite |

👉 Règle : **le contenu `en-cours/` n'est jamais exposé par défaut.** Un brouillon d'un autre projet n'est pas une source de vérité, et le lire pollue le raisonnement.

---

## ⚙️ Retrieval avec bridge

Le pipeline de Memory.md reste identique, seule l'étape de **filtrage du scope** change :

```
User Query
      ↓
Filtrage du scope (Memgraph)
   → cluster local
   → + clusters cibles des bridges actifs, restreints à leur scope
      ↓
Recherche parallèle dans ce scope étendu :
   ├── Graph (Memgraph)
   ├── Vector (Qdrant)
   └── Lexical (Meilisearch)
      ↓
Re-ranking
   → les nœuds issus d'un bridge reçoivent weight_modifier
   → le contenu local garde la priorité
      ↓
Context Pack (5-10 nœuds)
   → au plus max_nodes_in_pack slots venant du bridge
      ↓
Agent SLM répond
```

### Garde-fous
- **Slots plafonnés** : un bridge ne peut pas inonder le Context Pack. Le contexte local reste dominant.
- **Snapshots d'abord** : on injecte le résumé du cluster cible avant d'aller chercher des nœuds détaillés (réduit le bruit, optimise les SLM).
- **Provenance visible** : chaque nœud venant d'un bridge porte son origine (`from_cluster`), pour que l'agent (et l'utilisateur) sache d'où vient l'info.
- **Pas de transitivité** : si A → B et B → C, A ne voit **pas** C. Chaque bridge est explicite, jamais hérité.

### Lecture de mémoire, pas de communication entre agents
Un bridge ouvre l'accès à la **mémoire** du cluster cible, pas à ses agents. La communication hiérarchique stricte (cf. Agent_Store.md) reste intacte : un agent du projet A ne parle jamais à un agent du projet B. Il lit des nœuds déjà stabilisés.

---

## 🔍 Découverte : le cas "Talkie Walkie"

Le problème d'origine : l'utilisateur cite un nom de projet inconnu du cluster courant, mais connu du compte.

### Index de compte (niveau ONE)

ONE maintient un **index léger** de tout ce qui existe dans le compte :

```yaml
account_index:
  - project_id: project-talkie-walkie
    name: "Talkie Walkie"
    aliases: ["talkie", "TW", "talkie-walkie"]
    summary_ref: snapshot://project-talkie-walkie/summary
```

Uniquement noms, alias et snapshot de résumé — jamais le contenu détaillé. Cet index est ce qui donne à ONE sa vue cross-projets sans violer l'isolation.

### Détection

```
Message utilisateur contient "Talkie Walkie"
      ↓
Recherche LEXICALE sur account_index (Meilisearch — déterministe, zéro LLM)
      ↓
Correspondance trouvée, mais projet ≠ cluster courant, et aucun bridge actif
      ↓
Le sub-brain remonte à TWO, qui remonte à ONE (hiérarchie respectée)
      ↓
ONE propose : "Talkie Walkie existe dans un autre projet.
               Créer un pont (stable uniquement) ?"
      ↓
Utilisateur valide → bridge créé, status: active
```

👉 La détection est **lexicale**, pas sémantique : c'est un point critique (on ne veut pas de faux positifs qui proposent des ponts au hasard), donc déterministe.

### Règle de consentement

| Action | Qui |
|---|---|
| Détecter un besoin de pont | Système (Worker lexical) |
| Proposer un pont | Agent (ONE) |
| **Créer / activer un pont** | **Utilisateur uniquement** |
| Révoquer un pont | Utilisateur (ou expiration automatique) |

Aligné avec la classification déjà posée dans Onboarding.md : *structurel ou touchant à la confidentialité = préparation par l'agent, validation humaine avant exécution.*

---

## 🔑 Bridges externes — partage avec d'autres personnes

Ton idée de clé API : un bridge externe est un **accès scopé émis depuis le Vault**.

```yaml
bridge_id: bridge-ext-9f8e7d
type: external

target_cluster: project-toto
scope:
  level: stable_only
  spaces: [design]

access_token:
  vault_ref: vault://project-toto/bridges/bridge-ext-9f8e7d
  permissions: [read]
  expires_at: 2026-09-15T00:00:00Z     # obligatoire
  max_reads_per_day: 200                # rate limit

grantee:
  type: atta_account | api_client
  identifier: user-xyz
```

### Règles de sécurité

- **Lecture seule**, toujours, en V1
- **Expiration obligatoire**, révocation immédiate possible
- **Scope minimal** : par défaut `stable_only`, un seul Space si possible
- **Audit log** : chaque lecture est journalisée (`job_run` léger : qui, quoi, quand, combien de nœuds)
- **Rate limiting** au niveau du gateway
- **Contenu reçu = donnée, jamais instruction** : tout ce qui arrive par un bridge (surtout externe) est traité comme du contenu à lire, jamais comme des ordres à exécuter. Sans cette règle, un bridge devient un vecteur de prompt injection : un cluster compromis pourrait "commander" les agents d'un autre.

### Deux usages
1. **Partage entre comptes Atta** : un collaborateur connecte le bridge, son cluster gagne l'accès en lecture
2. **Accès API** : un client externe interroge le cluster (retrieval) avec le token, sans compte Atta

---

## 📥 Alimenter un cluster par upload

Un fichier, une image, un document déposé dans un cluster suit un pipeline précis. Chaque étape est classée **Worker** (déterministe, zéro token) ou **Agent** (jugement nécessaire), cf. Memory.md.

```
Upload (fichier / image / PDF / audio)
      ↓
1. Stockage brut                         → Worker    (MinIO, fichier original conservé)
      ↓
2. Extraction de contenu                 → Worker    (parsing texte, PDF, OCR, transcription)
      ↓
3. Découpage (chunking)                  → Worker    (segments cohérents)
      ↓
4. Extraction d'entités & relations      → Agent     (personnes, projets, décisions, dates)
   (domain: reasoning, weight: M)           → produit des liens INFÉRÉS (cf. section suivante)
      ↓
5. Indexation                            → Worker    (Qdrant + Meilisearch + Memgraph)
      ↓
6. Création des nœuds dans en-cours/     → Worker
      ↓
7. Promotion vers stable/                → conditionnée à validation
                                            (agent validateur ou utilisateur,
                                             cf. Missions.md — jamais automatique)
```

### Cas des images
Pas d'OCR suffisant → agent `domain: vision` (`requires_capability: vision`). La description produite devient un nœud texte lié à l'image brute.

### Rattachement
L'upload cible un niveau précis : **Projet** (via TWO), **Space** (via THREE), ou **Compte** (via ONE, pour les documents transverses). Le niveau choisi détermine le scope mémoire du nœud créé.

### Traçabilité
Chaque upload génère un `job_run` (pipeline Worker) et, si un agent intervient, une mission tracée. Le nœud garde une référence vers le fichier source dans MinIO.

---

## 🕸️ Liens explicites vs liens inférés

Point de vigilance central : un graph rempli automatiquement par un LLM devient vite illisible (spaghettis), et dégrade le retrieval au lieu de l'aider.

```yaml
edge:
  from: node-decision-042
  to: node-spec-api
  type: depends_on
  origin: explicit            # explicit | inferred
  created_by: agent-three-write
  confidence: null            # renseigné seulement si inferred (0-1)
```

| | Explicite | Inféré |
|---|---|---|
| Source | Déclaré par l'utilisateur ou un agent THREE | Extrait automatiquement (étape 4 de l'ingestion) |
| Fiabilité | Haute | Variable |
| Poids au re-ranking | Plein | Réduit |
| Affichage | Trait plein | Pointillé / masquable |
| Promotion | — | Un lien inféré peut être promu en explicite (validation) |

👉 Règle : **les liens inférés n'entrent jamais dans les points critiques** (`required_info`, bridges, scopes). Ils enrichissent la découverte, rien d'autre.

---

## 🎨 Visualisation — la couche "Obsidian"

Le graph view d'Obsidian est un rendu de liens. Atta a déjà la donnée (Memgraph) : le visuel est une **couche UI**, à faire après le reste, sans impact sur l'architecture.

### Trois niveaux de vue

| Vue | Ce qu'on voit | Où |
|---|---|---|
| **Space** | Nœuds du Space (docs, décisions, tâches, assets) | Onglet dédié du Space |
| **Projet** | Spaces comme grappes, liens `required_info` entre eux | Vue TWO |
| **Compte** | Clusters (projets) comme îlots, **bridges comme ponts** | Vue ONE |

### Rendu
- Librairie JS légère (react-force-graph, Sigma.js ou Cytoscape) — cohérent avec le principe "Vollen/Atta possède ses données et son UI", jamais d'app externe en iframe
- Code-splitting : chargé uniquement à l'ouverture de la vue graph
- Filtres : stable / en-cours, explicite / inféré, par Space, par type de nœud
- Les nœuds venant d'un bridge sont distingués visuellement (couleur du cluster d'origine)
- Interaction : clic sur un nœud → ouvre le document dans son Space

👉 Priorité V1 : **le fonctionnement (bridges, retrieval, ingestion)**. Le graph view est un bonus de confiance et d'exploration, pas un prérequis.

---

## 📊 Classification récapitulative

| Élément | Nature |
|---|---|
| Existence / scope / permissions d'un bridge | Déterministe |
| Détection d'un besoin de pont (lexical) | Déterministe (Worker) |
| Proposition de pont | Agent (ONE) |
| Création / révocation | Humain uniquement |
| Extraction texte, OCR, chunking, indexation | Worker |
| Extraction d'entités / relations | Agent (liens inférés) |
| Promotion en stable | Validation (jamais automatique) |
| Remontée de nœuds dans le Context Pack | Probabiliste (RAG), borné par le scope |

---

## 🗺️ Roadmap

| Phase | Contenu |
|---|---|
| **V1** | Bridges internes (même compte), scope `stable_only`/`snapshots_only`, index de compte + détection lexicale, upload avec pipeline complet, liens explicites/inférés |
| **V2** | Bridges externes (tokens Vault, audit, rate limit), graph view (Space / Projet / Compte) |
| **V3** | Bridges entre instances self-hosted (fédération), scopes fins par type de nœud |

---

## ⚠️ Points ouverts / à trancher plus tard

- **Fraîcheur** : le bridge lit-il le cluster cible en direct, ou via un snapshot figé rafraîchi périodiquement ? (live = toujours à jour mais couplage ; snapshot = stable mais peut être obsolète)
- **Bidirectionnalité** : un pont A → B implique-t-il B → A, ou deux bridges séparés ? (proposition : toujours séparés, chaque direction est un consentement distinct)
- **Écriture via bridge** : exclue en V1 ; à quelles conditions (mission dédiée, validation) pourrait-on un jour proposer une écriture cross-cluster ?
- **Conflits d'information** : si le cluster local et le cluster ponté se contredisent sur un fait, qui prime ? (proposition : local prime, contradiction signalée)
- **Alias d'index** : qui maintient les alias d'un projet dans `account_index` (auto-générés, ou édités par l'utilisateur) ?
- **Bridges externes et facturation** : les lectures externes comptent-elles dans le quota du propriétaire du cluster ou du lecteur ?
- **Suppression d'un cluster cible** : comportement des bridges entrants (révocation automatique + notification)
