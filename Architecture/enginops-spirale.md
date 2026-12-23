---
title: "EnginOps et S.P.I.R.A.L.E"
group: "Comment c'est pensé"
order: -1
---

# EnginOps et S.P.I.R.A.L.E

**Concevoir le processus, pas seulement le produit.** ADÈS n'est pas un assemblage d'agents : c'est la mise en œuvre d'une façon de travailler.

| Niveau | Ce que c'est | Où |
|---|---|---|
| **EnginOps** | la philosophie | [dépôt EnginOps](https://github.com/chahmeldine/Enginops) |
| **S.P.I.R.A.L.E** | son cycle opérationnel | [dépôt S.P.I.R.A.L.E](https://github.com/chahmeldine/Spirale-framework) |
| **ADÈS** | le système agentique qui l'exécute ; ni la philosophie ni le cycle ne l'imposent | cette documentation |
| **DreamOrb** | le terrain d'expérimentation | — |

EnginOps est une **proposition expérimentale**, pas une norme éprouvée : sa valeur se démontre par des cas documentés, échecs compris.

## La philosophie

EnginOps (*Engineering + Operations*) conçoit et exploite des systèmes de production capables de comprendre un besoin, d'orchestrer le changement, de valider le résultat, d'en observer les effets et de s'adapter. L'ingénieur répond du livrable, **et du processus qui le produit, le valide et le maintient**. Elle vaut pour le logiciel comme pour le branding, l'e-mail, la vidéo ou un service en boutique.

| # | Principe | Ce que cela impose dans ADÈS |
|---|---|---|
| 1 | **Comprendre avant d'exécuter** | TWO et THREE posent la question qui manque au lieu de la deviner |
| 2 | **Changement explicite** | Contrat de mission : état de départ, état visé, critères |
| 3 | **Progresser sans régresser** | Invariants vérifiés avant et après la production |
| 4 | **Répétable et récupérable** | Tentatives numérotées, versions restaurables, reprise après arrêt |
| 5 | **Des preuves avant d'approuver** | Une preuve absente donne `INCONCLUSIVE`, jamais `PASS` |
| 6 | **Automatiser en restant responsable** | Droits par Space, validation humaine, coût et auteur tracés |
| 7 | **Observer et s'adapter** | Lookout surveille ce qui est en ligne et remonte les signaux |

## Le cycle S.P.I.R.A.L.E

```mermaid
flowchart TD
  H["Une personne"] --> T["Trigger<br/>demande, incident, idée, mesure"]
  SY["Un système"] --> T
  T --> S["S · Specification"]
  S --> P["P · Prescription"]
  P --> I["I · Iteration"]
  I --> R["R · Review"]
  R --> A{"A · Application"}
  A -->|FAIL : corriger| I
  A -->|INCONCLUSIVE : chercher la preuve| R
  A -->|PASS : appliquer et vérifier| L["L · Lookout"]
  L -->|signal significatif| E["E · Evolution"]
  E -->|nouveau Trigger qualifié| T
  E -->|surveiller ou différer| L
```

| Étape | Règle | Produit | Porté dans ADÈS par | État |
|---|---|---|---|---|
| **S**pecification | comprendre le besoin, séparer le su du supposé, sans choisir de solution | un besoin replacé dans son contexte | ONE, TWO, THREE en discussion | en conversation, sans formulaire imposé |
| **P**rescription | état A, état B, delta, invariants, critères et méthode de preuve | un contrat versionné | THREE | construit : `contract.py` |
| **I**teration | produire des candidats traçables, qu'on peut reprendre | un candidat | FOURTH, Charon, Tartaros | construit ; Tartaros en prototype |
| **R**eview | juger la conformité à la prescription, sur preuves | `PASS`, `FAIL` ou `INCONCLUSIVE` | Minos : SIX, FIVE, THREE | construit |
| **A**pplication | agir selon le verdict, appliquer le candidat exact | une décision et un effet vérifié | THREE, la personne, Cerberus | construit pour la promotion en stable et la publication |
| **L**ookout | observer ce qui est en place | des observations et des triggers | Lookout | construit pour un logiciel publié depuis ADÈS |
| **E**volution | qualifier le signal : surveiller, différer, réparer, ou rouvrir un cycle | un nouveau Trigger | TWO, avec Mnemosys | **pas construit** : la personne décide |

### Deux boucles

- **Conformité** : Iteration → Review → Application → Iteration. Elle empêche d'accepter un changement qui n'est pas prouvé.
- **Évolution** : Application → Lookout → Evolution → Trigger → Specification. Elle garde le système en prise avec le réel. Elle n'est pas encore fermée dans ADÈS.

### Trois verdicts, trois suites

| Verdict | Sens | Ce que fait ADÈS |
|---|---|---|
| `PASS` | tous les critères obligatoires ont une preuve suffisante | mise en stable, ou attente de votre validation |
| `FAIL` | au moins un critère ou invariant n'est pas tenu | retour à FOURTH avec le motif, deux reprises au plus, puis une question |
| `INCONCLUSIVE` | preuve absente, insuffisante ou ambiguë | le travail n'est pas refait : THREE vous demande ce qui manque |

Un critère observable seulement après la mise en service (`phase: lookout`) reste en attente : il ne bloque pas la mise en service et ne devient jamais un `PASS` tout seul.
