---
title: "Vue d'ensemble"
group: "Commencer ici"
order: -1
---

# Architecture

ADÈS, c'est quatre morceaux : **une interface** dans le navigateur, **un serveur** qui décide de tout, **des agents** que ce serveur fait tourner, et **des données** qui restent sur votre machine.

```mermaid
flowchart TB
  subgraph M["Votre machine"]
    UI["Interface<br/>Nuxt 3, rend la maquette"]
    subgraph S["Backend FastAPI"]
      API["API<br/>validée par Pydantic"]
      H["Agents LangGraph<br/>ONE, TWO, THREE, FOURTH"]
      V["Vault<br/>courtier de secrets"]
    end
    DB[("SQLite<br/>missions, tokens, discussions")]
    F[("~/Acrom/<br/>un dossier par projet")]
    G[("Git<br/>une branche par mission")]
  end
  UI -->|"/api/**"| API
  API --> H
  API --> DB
  H -->|"outils de fichiers confinés"| F
  H -->|"worktree"| G
  H -->|"prompts, jamais de secrets"| LLM["Modèle au choix<br/>abonnement, clé API, agrégateur, local"]
  API --> V
  V -->|"sur demande humaine"| EXT["GitHub, Vercel, Render"]
  V --- INF["Infisical<br/>ou coffre local chiffré"]
```

## Les trois idées qui tiennent l'ensemble

1. **Ce qui doit être sûr est dans le code, pas dans un prompt.** Le confinement des fichiers, la branche par mission, l'interdiction d'intégrer un document non validé : ce sont des conditions exécutées par le serveur. Un modèle ne peut pas les négocier.
2. **Ce qui peut changer est derrière une interface.** Le fournisseur de modèles (`llm.py`), le coffre (`vault.py`). On passe d'Infisical à un fichier chiffré, ou de Claude à un autre modèle, sans toucher aux agents.
3. **Vos données restent lisibles en dehors d’ADÈS.** Les projets sont des dossiers, le code est dans Git, la base est un fichier SQLite.

## Par où lire

| Je veux comprendre… | Page |
|---|---|
| quels noms portent les composants d’ADÈS | [Nomenclature des composants](/architecture/nomenclature) |
| comment ça marche, du début à la fin | [Comment ça marche](/architecture/comment-ca-marche) |
| comment tout s'empile | [Les couches](/architecture/les-couches) |
| ce qu'il y a derrière un Space Design ou Coding | [Derrière un Space](/architecture/les-spaces) |
| comment le Vault protège les clés | [Le Vault](/architecture/le-vault) |
| l'organisation des agents | [Les agents](/architecture/les-agents) |
| ce qu'est un projet, un Space, une mission | [Projets, Spaces et missions](/architecture/spaces-et-missions) |
| comment un agent tourne concrètement | [Le harnais](/architecture/harnais) |
| quelles données existent | [Schéma de données](/architecture/schema-de-donnees) |
| comment l'interface est faite | [Front-end](/architecture/front-end) |
| les routes du serveur | [API](/api/) |
| comment les clés sont protégées | [Sécurité et secrets](/architecture/securite) |
| comment on choisit et compte les modèles | [Modèles et coûts](/architecture/modeles-et-couts) |
| comment un projet part en ligne | [Publication](/architecture/publication) |
| la mémoire prévue | [La mémoire](/architecture/memoire) |
| comment le lancer | [Installer chez soi](/architecture/installer-chez-soi) |

## Aujourd'hui et demain

| Morceau | Aujourd'hui | Plus tard |
|---|---|---|
| Interface | Nuxt 3, compilée en statique | la même, plus bureau (Tauri) et mobile (Flutter) |
| API | FastAPI (`apps/api`) | FastAPI |
| Agents | LangGraph, dans le backend | LangGraph |
| Base | SQLite | SQLite en local, Postgres sur VPS |
| Fichiers | disque | disque, stockage objet en option |
| Comptes | Better Auth, en Docker | Better Auth |
| Mémoire | Qdrant + Meilisearch | + Memgraph |

## Le dépôt

```text
dépôt/
├── apps/
│   ├── api/         le backend : FastAPI + LangGraph
│   ├── demo/        l'interface Nuxt (son ancien serveur Nitro est à retirer)
│   ├── backend/     ancien squelette NestJS, abandonné
│   ├── web/         front cible, Nuxt 3
│   └── agents/      embeddings locaux pour la mémoire
├── design/          la maquette interactive et le logo
├── app-manifest/    source de vérité : stack, design tokens
├── docs/            documents de conception
├── scripts/ci/      étapes de CI, partagées GitHub / GitLab
├── Produit/         cette doc : fonctionnalités, changelog, choix
└── Architecture/    cette doc : la technique
```
