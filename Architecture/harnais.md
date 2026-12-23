---
title: "Le harnais"
group: "Comment c'est pensé"
order: 4
---

# Le harnais

Un modèle de langage ne fait que répondre du texte. Ce qui en fait un agent, c'est ce qu'il y a autour : son rôle, ses outils, ses limites, et ce qu'on fait de sa réponse. Dans ADÈS, ce « autour » s'appelle le **harnais**, et il y en a un par niveau, emboîtés comme sur [le schéma](/architecture/les-agents).

## Ce que reçoit chaque niveau

| Niveau | Contexte donné | Outils | Ce qu'il doit rendre |
|---|---|---|---|
| ONE | un rapport d'analyse du projet (noms de fichiers, stack, noms des clés) | aucun | du JSON : questions, ou Brief + Spaces |
| TWO | le Brief du projet | `delegate`, `request_validation`, `check_site`, `get_missions` | une réponse en français |
| THREE | la mission + la livraison à juger | lecture | `{ ok, reason, hours }` |
| FOURTH | la mission + le Brief + les documents validés | fichiers, **dans son dossier seulement** | le livrable |

## Une mission de Space, pas à pas

```mermaid
flowchart TD
  A["TWO appelle delegate"] --> B["Créer la mission<br/>exécutant + vérificateur"]
  B --> C{"Coding et document<br/>non validé ?"}
  C -->|oui| X["Bloqué<br/>sans appeler de modèle"]
  C -->|non| D["Coding : git worktree<br/>branche acrom/mission"]
  D --> E["FOURTH produit"]
  E --> F{"Contrôles en code<br/>fichier modifié ?<br/>rien de sensible touché ?"}
  F -->|échec| R{"Déjà 2 reprises ?"}
  F -->|ok| G["THREE relit le diff<br/>ou le document"]
  G -->|refus + raison| R
  R -->|non| E
  R -->|oui| Y["Bloqué<br/>retour à l'humain"]
  G -->|accepté| H["Commit sur la branche<br/>artefact « à valider »"]
  H --> I["TWO affiche<br/>Valider / Refuser"]
```

L'ordre compte : **les contrôles déterministes passent avant le modèle vérificateur.** Si aucun fichier n'a changé ou si un `.env` a été touché, inutile de payer un modèle pour le découvrir.

## Changer de modèle sans changer d'agent

Le harnais est une interface d'une méthode :

```ts
interface Harness {
  run(cfg: HarnessConfig, input: string): Promise<HarnessResult>;
}
```

Trois implémentations existent :

| Implémentation | Sert à |
|---|---|
| `ClaudeAgentHarness` | les modèles Claude, via le Claude Agent SDK |
| `LoopHarness` | tout modèle accessible par abonnement, clé API ou agrégateur |
| `FakeHarness` | jouer le parcours entier sans clé ni réseau, dans les tests |

C'est `FakeHarness` qui permet à la CI de vérifier la chaîne TWO → THREE → FOURTH à chaque push, gratuitement.

## Les limites posées

- Aucun outil de terminal, à aucun niveau.
- Les outils de fichiers vérifient chaque chemin avant d'agir : hors du dossier de travail ou `.env`, c'est refusé.
- Le processus d'un agent démarre avec un environnement réduit au strict nécessaire.
- Un seul tour d'agent à la fois par projet.
- Deux reprises au maximum par mission.
