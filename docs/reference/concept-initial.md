# 🧠🏢 Vollen — Descriptif Produit (Version finale corrigée)

> Note de passation : doc d'avril 2026, le plus ancien. « Vollen » est un ancien nom d'ADÈS. Les docs plus récents prévalent (stack : Nuxt, NestJS, Neon, etc.).

---

## 🎯 CONCEPT GLOBAL

**Vollen** est une plateforme permettant de créer une  
**entreprise virtuelle multi-agents**.

Tout commence avec **ONE**, qui génère automatiquement :

- un projet
- des Spaces
- des agents (chefs + sub-agents)
- une logique de collaboration basée sur des flux input/output

---

## 🤖 ONE — Agent principal

ONE est l'orchestrateur global.

### Rôle :
- comprendre le besoin utilisateur
- poser des questions
- structurer le projet
- créer les Spaces
- composer les agents (via les stores)
- organiser les interactions entre Spaces

---

## 🧠 SYSTÈME DE MÉMOIRE (POINT CENTRAL)

Vollen repose sur une **mémoire en graphe**, inspirée d'Obsidian.

---

### 🔗 Structure

MAIN-BRAIN (Projet)
↓
SUB-BRAIN (Space)
↓
MICRO-BRAIN (Agent)

---

### 🧠 MAIN-BRAIN (Projet)

- vision globale
- objectifs
- logique métier
- historique
- contraintes globales

👉 Accessible par TOUS les agents

---

### 🧩 SUB-BRAIN (Space)

- contexte spécifique du Space
- état du travail
- liens avec autres Spaces

👉 chaque Space a son propre contexte

---

### 🤖 MICRO-BRAIN (Agent)

- mémoire individuelle
- spécialisation
- tâches en cours
- historique d'exécution

---

## 🔁 COMMUNICATION MÉMOIRE (TRÈS IMPORTANT)

Les Spaces ne sont pas juste liés par des outputs.

👉 Ils sont reliés par un **graphe de mémoire partagé**.

---

### 🧠 Fonctionnement

- chaque Space lit son SUB-BRAIN
- chaque agent lit son MICRO-BRAIN
- MAIS :

👉 l'agent chef peut aussi accéder au **MAIN-BRAIN**

---

### 🎯 Conséquence

Même si un Space travaille sur une tâche spécifique :

- il comprend le contexte global
- il évite les incohérences
- il prend des décisions alignées avec le projet

---

### 🔗 Lien entre Spaces

Les Spaces sont connectés de deux façons :

#### 1. Flux OUTPUT → INPUT
- un Space produit un résultat
- un autre Space le consomme

#### 2. Graphe mémoire partagé
- les Spaces partagent du contexte
- les décisions sont cohérentes globalement

---

### 🧠 Exemple

- Write crée une spec
- Coding utilise cette spec
- MAIS :
  - Coding comprend aussi le projet global (main-brain)
  - donc il ne code pas "bêtement"

---

## 🧩 STRUCTURE DU PROJET

Un projet contient :

- des Spaces interconnectés
- des agents (chefs + sub-agents)
- une mémoire en graphe
- des stores d'agents
- des vaults sécurisés

---

## 🧩 SPACES

### 🎯 Définition

Un Space est une unité de travail spécialisée.

---

### ⚙️ Fonctionnement

Chaque Space suit :

INPUT → PROCESS → OUTPUT

---

### 🔁 Interaction

Un Space peut :

- consommer un output
- produire un output
- enrichir la mémoire (graph)
- lire le contexte global

---

## 🖥️ INTERFACE D'UN SPACE

[ INPUT / CHAT ] | [ OUTPUT ]

---

### 🧠 Partie gauche (INPUT)

- chat avec l'agent chef
- commandes
- prompts
- import fichiers

---

### 🤖 Agent chef

- comprend :
  - sub-brain (Space)
  - main-brain (Projet)
- pilote le Space
- coordonne les sub-agents

---

### 🤖 Sub-agents

- exécutent des tâches précises
- spécialisés et limités

---

### 🎯 Partie droite (OUTPUT)

- interface spécialisée
- modifiable par :
  - l'agent
  - l'utilisateur

👉 système volontairement **ouvert et libre**

---

## 🧱 TYPES DE SPACES

### Write
- texte structuré
- TipTap / Editor.js

### Graphic
- canvas libre
- Konva / Fabric / Penpot

### Coding
- IDE
- Monaco / Code-Server

### Movie
- timeline vidéo
- FFmpeg

### 3D
- viewport
- Three.js / Babylon

### Audio
- waveform
- WaveSurfer

### Data
- tableur
- DuckDB / Metabase

### Build
- logs / compilation
- Vite / Docker

---

## 🏪 STORES (AGENTS)

Les stores permettent de :

- récupérer des agents existants
- réutiliser des agents spécialisés
- composer rapidement une équipe

👉 store = catalogue d'agents

---

## 🔐 VAULTS

Les vaults servent à stocker :

- clés API
- configs MCP
- données sensibles
- ressources privées

👉 vault = stockage sécurisé

---

## 🔁 FONCTIONNEMENT GLOBAL

1. utilisateur → parle à ONE  
2. ONE → comprend et structure  
3. ONE → crée Spaces + agents  
4. agents → travaillent dans les Spaces  
5. outputs → circulent entre Spaces  
6. mémoire → relie tout en graphe  
7. projet → reste cohérent globalement  

---

## ⚙️ FRAMEWORKS

### Agents
- CrewAI
- Mastra

### Orchestration
- Inngest

### Front
- Next.js / Nuxt
- Tailwind

### UI
- TipTap
- Monaco
- Konva
- WaveSurfer

### Backend
- Node.js / NestJS
- PostgreSQL
- Redis

### Infra
- Docker
- S3
- Terraform

---

## 🧠 SYNTHÈSE

Vollen =

- ONE → orchestre
- Spaces → exécutent
- Agents → produisent
- Outputs → circulent
- Mémoire → connecte tout

---

## ⚡ POINT CLÉ (TON DIFFÉRENCIATEUR)

👉 Ce n'est PAS juste un système de pipeline

👉 C'est un système où :

- les Spaces sont reliés par des outputs
- ET par une mémoire globale en graphe

👉 donc :
- cohérence
- intelligence contextuelle
- collaboration réelle entre agents
