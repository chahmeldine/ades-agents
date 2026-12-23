<div align="center">

<img src="design/logo/acrom-logo.svg" alt="ADÈS" width="84" />

# ADÈS

**L’OS agentique pour faire travailler des agents IA sur tes projets, sous ta validation.**

ADÈS possède un moteur d’orchestration qui coordonne les agents, les Spaces et les missions.

![Nuxt](https://img.shields.io/badge/Nuxt_3-7B6EF6) ![TypeScript](https://img.shields.io/badge/TypeScript-7B6EF6) ![FastAPI](https://img.shields.io/badge/FastAPI-7B6EF6) ![LangGraph](https://img.shields.io/badge/LangGraph-7B6EF6) ![SQLite](https://img.shields.io/badge/SQLite-7B6EF6)

[Documentation](https://ades-agents-docs.vercel.app) · [Installer chez soi](https://ades-agents-docs.vercel.app/architecture/installer-chez-soi) · [Changelog](https://ades-agents-docs.vercel.app/produit/changelog)

</div>

![Les projets dans ADÈS](docs/captures/projets.jpg)

## Le problème

Faire travailler des agents IA sur un vrai projet pose vite trois questions : qui a fait quoi, combien ça a coûté, et qu'est-ce qu'ils ont le droit de toucher. ADÈS répond par une organisation d'entreprise :

- une **hiérarchie d'agents** (ONE conseille, TWO dirige un projet, THREE dirige un Space, FOURTH exécute) ;
- des **missions tracées** : agent, modèle, outils appelés, tokens, durée ;
- une **validation** par un agent distinct du producteur, puis par l'humain ;
- un **coffre** : un agent reçoit un droit d'usage d'un secret, jamais sa valeur.

## En images

| Un projet découpé en Spaces | Chaque mission est tracée |
|---|---|
| ![Spaces d'un projet](docs/captures/spaces.jpg) | ![Historique des missions](docs/captures/historique.jpg) |

## Architecture

```mermaid
flowchart TD
    U[Personne] --> ONE[ONE · conseille, crée les projets]
    ONE --> TWO[TWO · chef du projet]
    TWO --> T1[THREE · Space Coding]
    TWO --> T2[THREE · Space Design]
    TWO --> T3[THREE · Space Documentation]
    T1 --> F[FOURTH · exécutants]
    F --> V[Vérification par un autre agent]
    V --> H[Validation humaine]
    T1 -. droit d'usage .-> B[Broker du Vault]
```

## Lancer ADÈS 

Il faut Docker, rien d'autre. En local ou sur un VPS, c'est la même commande :

```sh
docker compose up -d   # http://127.0.0.1:3000
```

- [Comment ça marche](Architecture/comment-ca-marche.md) : l'architecture, les agents, les Spaces, le Vault, et ce qui reste à faire
- [Nomenclature des composants](Architecture/nomenclature.md)
- [Installer chez soi](Architecture/installer-chez-soi.md) : réglages, serveur, développement sans Docker


Une partie des écrans affiche encore les données factices du prototype. Le détail de ce qui est réel est dans [Fonctionnalités](Produit/Fonctionnalites.md).

Derrière ADÈS, une philosophie : [EnginOps](https://github.com/chahmeldine/Enginops) (concevoir le processus, pas seulement le produit) et son cycle [S.P.I.R.A.L.E](https://github.com/chahmeldine/Spirale-framework) : Specification, Prescription, Iteration, Review, Application, Lookout, Evolution.

## Documentation

**En ligne : https://ades-agents-docs.vercel.app**

- [Présentation](Spec.md) · [Fonctionnalités](Produit/Fonctionnalites.md) · [Changelog](Produit/Changelog.md)
- [Architecture](Architecture/Architecture.md) · [Historique des choix](Produit/Historique.md) · [Design](design/Design.system.md)
- [Tests et CI](Architecture/tests.md)

La même documentation se lit en site (VitePress) :

```sh
node .docsite/scripts/docs.mjs dev
```

## Qualité

- Tests sur les quatre applications, lancés à chaque push ; le résultat s'affiche test par test dans l'onglet **Actions**.
- Frontières de Clean Architecture vérifiées en CI (`dependency-cruiser`).
- Audit des dépendances en CI, scan de secrets (gitleaks) avant chaque commit.

## Méthode

Projet conçu et dirigé par Chérif Diallo, développé avec des agents de code. Les règles données aux agents sont dans [AGENTS.md](AGENTS.md), les décisions et leurs raisons dans [WORKLOG.md](WORKLOG.md).
