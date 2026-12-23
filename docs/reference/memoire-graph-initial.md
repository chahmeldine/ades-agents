# 🧠 Architecture IA Anthrill (Synthèse complète)

> Note de passation : doc d'avril 2026 (« Anthrill » est un ancien nom). La version à jour de la mémoire est dans `architecture-complete.md` (section Mémoire), qui prévaut.

---

## 🔺 Principe Fondamental

👉 Intelligence distribuée + hiérarchie optimisée

- Haut niveau → réflexion (LLM)
- Bas niveau → exécution (SLM)
- Mémoire → système nerveux central (graph + retrieval)

---

## 🏗️ Hiérarchie des Agents

Macro-brain (ONE Global) [LLM]
↓
Main-brain (Projet) [LLM léger / SLM+]
↓
Sub-brain (Space) [SLM + Memory]
↓
Micro-brain (Agent) [SLM]
↓
Micro-agents [SLM spécialisés]

---

## 🎯 Rôles

### 🧠 Macro-brain (LLM)
- vision globale
- décisions stratégiques
- arbitrage multi-projets

👉 utilisé rarement

---

### 🧠 Main-brain (Projet)
- coordination du projet
- synthèse globale
- distribution des tâches

---

### 🧠 Sub-brain (Space)
- gestion locale du space
- exploitation mémoire (graph + search)
- orchestration des agents

👉 cœur du système

---

### ⚙️ Micro-brain (Agent)
- exécution
- tâches concrètes

---

### 🔧 Micro-agents
- fonctions simples
- ultra spécialisés (parser, UI, API…)

---

## 🧠 Mémoire (Graph System)

Project
├── Space
│ ├── Agent
│ │ ├── Task
│ │ ├── Document
│ │ └── Decision
│ └── Assets

👉 Le graph sert à :
- comprendre les relations
- prioriser le contexte
- naviguer efficacement

---

## ⚙️ Retrieval Hybride

### Pipeline

User Query
↓
Scope (Project / Space)
↓
Recherche parallèle :

Graph (relations)
Vector search (sens)
Lexical search (exact)
↓
Re-ranking
↓
Context Pack (5–10 nodes max)
↓
SLM

---

## 🧮 Règle de sélection

Score final =
Scope

Graph
Sémantique (vector)
Lexical
Fraîcheur
Importance

---

## 🧠 Snapshots (clé pour SLM)

- résumé projet
- résumé space
- résumé feature

👉 utilisés en priorité  
👉 réduisent le bruit  
👉 optimisent les performances SLM

---

## ⚠️ Règles critiques

### ❌ À éviter
- envoyer toute la mémoire
- utiliser uniquement le graph
- utiliser uniquement les embeddings
- LLM partout

### ✅ À faire
- limiter à 5–10 nœuds
- structurer les données (JSON / résumé)
- prioriser :
  - décisions
  - tâches actives
  - docs clés

---

## 🎯 Règle d'or

👉 Plus tu descends → plus c'est simple et rapide (SLM)  
👉 Plus tu montes → plus c'est intelligent et rare (LLM)

---

## 💬 Conclusion

👉 LLM = cerveau stratégique  
👉 SLM = exécution + orchestration locale  
👉 Graph + Retrieval = intelligence réelle

🚀 Anthrill = OS IA basé sur une mémoire vivante et exploitable
