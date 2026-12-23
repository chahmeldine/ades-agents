<div align="center">

<img src="design/logo/acrom-logo.svg" alt="ADÈS" width="84" />

# ADÈS

**L’OS agentique pour faire travailler des agents IA sur tes projets, sous ta validation.**

*Concevoir le processus, pas seulement le produit.*

ADÈS possède un moteur d’orchestration qui coordonne les agents, les Spaces et les missions.

![Nuxt](https://img.shields.io/badge/Nuxt_3-7B6EF6) ![TypeScript](https://img.shields.io/badge/TypeScript-7B6EF6) ![FastAPI](https://img.shields.io/badge/FastAPI-7B6EF6) ![LangGraph](https://img.shields.io/badge/LangGraph-7B6EF6) ![SQLite](https://img.shields.io/badge/SQLite-7B6EF6)

[Documentation](https://ades-agents-docs.vercel.app) · [Installer chez soi](https://ades-agents-docs.vercel.app/architecture/installer-chez-soi) · [Changelog](https://ades-agents-docs.vercel.app/produit/changelog)

</div>

![Les projets dans ADÈS](docs/captures/projets.jpg)

## Installer en une commande

```sh
curl -fsSL https://ades-agents-docs.vercel.app/install.sh | sh
```

Il faut Docker et git (macOS, Linux, Windows avec WSL). La commande installe ADÈS dans `~/ades` et l'ouvre sur `http://127.0.0.1:3000` ; la relancer met à jour. Le dépôt est privé pour l'instant : il faut y avoir accès (`gh auth login`). [Lire le script](install.sh) · [Réglages et serveur](Architecture/installer-chez-soi.md)

## ADÈS, c'est quoi

Tu décris un projet ; des agents le découpent en Spaces, produisent, se relisent ; tu valides. Un agent seul sait produire. À dix sur un vrai projet, il faut savoir qui a fait quoi, qui a le droit de toucher à quoi, qui a relu et combien ça coûte. ADÈS répond par une organisation et par un processus.

## La philosophie : EnginOps et S.P.I.R.A.L.E

[EnginOps](https://github.com/chahmeldine/Enginops) conçoit le processus qui produit, valide et maintient le livrable. [S.P.I.R.A.L.E](https://github.com/chahmeldine/Spirale-framework) est son cycle. ADÈS est le système agentique qui l'exécute.

**S**pecification → **P**rescription → **I**teration → **R**eview → **A**pplication → **L**ookout → **E**volution

Sept principes : comprendre avant d'exécuter, rendre le changement explicite, progresser sans régresser, pouvoir recommencer et revenir, prouver avant d'approuver, automatiser en restant responsable, observer pour s'adapter. Détail : [EnginOps dans ADÈS](Architecture/enginops-spirale.md).

## Les six agents

![ONE en haut, un TWO par projet, un THREE par Space, dans chaque Space des FOURTH, des FIVE et des SIX](Architecture/assets/ades-logique.webp)

| Agent | Rôle | Périmètre | Modèle |
|---|---|---|---|
| **ONE** | conseille, crée les projets | le compte | MAX |
| **TWO** | planifie et distribue | un projet | XL |
| **THREE** | fixe le contrat de mission et supervise | un Space | L |
| **FOURTH** | produit | une tâche | M |
| **FIVE** | juge, preuve à l'appui | les critères sans mesure | S |
| **SIX** | mesure et collecte | un contrôle | aucun : du code |

Le nombre d'yeux sur l'image est le niveau. Détail : [Les agents](Architecture/les-agents.md).

## Une mission, de bout en bout

Schéma **cible** ; ce qui est construit est dans le tableau suivant.

```mermaid
flowchart TD
  U["Vous"] --> ONE["ONE<br/>interface et intention"]
  ONE --> TWO["TWO<br/>plan du projet"]
  TWO --> C["Charon<br/>distribution"]
  C --> THREE["THREE<br/>supervise le Space"]
  THREE --> FOUR["FOURTH<br/>production candidate"]
  FOUR --> T["Tartaros<br/>exécution"]
  T --> M["Minos<br/>review"]
  M --> EA["Éaque · SIX<br/>tests déterministes"]
  M --> RH["Rhadamanthe · FIVE<br/>évaluation"]
  EA --> V{"Verdict"}
  RH --> V
  V -->|FAIL| FOUR
  V -->|INCONCLUSIVE| Q["Preuve ou précision manquante"]
  Q --> THREE
  V -->|PASS| H{"Approbation requise ?"}
  H -->|oui| HUM["Vous validez"]
  H -->|non| A["Application autorisée"]
  HUM --> A
  A --> MEM["Mnemosys<br/>artefact et preuves"]
  ST["Styx<br/>échanges et événements"] -.-> C
  SEC["Cerberus<br/>identité, accès, règles"] -.-> T
  SEC -.-> MEM
```

## Les composants

| Composant | Rôle | Aujourd'hui |
|---|---|---|
| **Styx** | Les échanges et événements entre agents et Spaces | Construit, interne à la base |
| **Charon** | La distribution des missions, leur suivi, leurs reprises | Construit dans l'orchestrateur, avec reprise après arrêt ; pas de service séparé |
| **Cerberus** | Qui agit, sur quoi, selon quelles règles | Comptes et protections construits ; Identity, Access et Policy pas encore formalisés en trois SIX |
| **Mnemosys** | Mémoire et connaissances : Projet → Space → Artefact → Fact | Construit ; recherche Qdrant et Meilisearch à vérifier de bout en bout |
| **Tartaros** | L'isolation de l'exécution et la restauration | Conteneur par compte ou équipe, restauration ; sandbox en prototype sur le terminal Coding |
| **Minos** | L'évaluation et l'arbitrage, preuves à l'appui | Construit : contrat, SIX, FIVE, trois verdicts, preuves par tentative |

Détail : [nomenclature](Architecture/nomenclature.md).

## Ce qui n'est pas encore fait

- **Evolution** : aucun agent ne décide encore de la suite d'un signal remonté par Lookout.
- **Cerberus** : Identity, Access et Policy ne sont pas encore trois agents SIX.
- **Tartaros** : FOURTH écrit directement dans le dossier du Space ; seul le terminal a une sandbox.
- Une partie des écrans affiche encore les données factices du prototype ([détail](Produit/Fonctionnalites.md)).

## En images

| Un projet découpé en Spaces | Chaque mission est tracée |
|---|---|
| ![Spaces d'un projet](docs/captures/spaces.jpg) | ![Historique des missions](docs/captures/historique.jpg) |

## Documentation

**En ligne : https://ades-agents-docs.vercel.app**

- [Présentation](Spec.md) · [Fonctionnalités](Produit/Fonctionnalites.md) · [Changelog](Produit/Changelog.md)
- [Comment ça marche](Architecture/comment-ca-marche.md) · [Architecture](Architecture/Architecture.md) · [Historique des choix](Produit/Historique.md) · [Design](design/Design.system.md)
- [Tests et CI](Architecture/tests.md)

## Développer

Python 3.12 et Node 24, sans Docker : [la marche à suivre](Architecture/installer-chez-soi.md#pour-developper-sans-docker). Les tests du moteur : `pytest` dans `apps/api`.

## Qualité

- Tests sur les quatre applications, lancés à chaque push ; le résultat s'affiche test par test dans l'onglet **Actions**.
- Frontières de Clean Architecture vérifiées en CI (`dependency-cruiser`).
- Audit des dépendances en CI, scan de secrets (gitleaks) avant chaque commit.

## Méthode

Projet conçu et dirigé par Chérif Diallo, développé avec des agents de code. Les règles données aux agents sont dans [AGENTS.md](AGENTS.md), les décisions et leurs raisons dans [WORKLOG.md](WORKLOG.md).
