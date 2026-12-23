---
title: "Tests"
group: "Qualité"
order: 20
---

# Tests

Comment on sait qu'ADÈS marche, et aussi ce qui n'est pas encore testé.

## Les quatre niveaux

```mermaid
flowchart TD
  A["1. Les requêtes sont validées<br/>Zod : une donnée invalide est refusée par le serveur"] --> B["2. Les tests automatiques<br/>pytest, Vitest"]
  B --> C["3. La CI<br/>GitHub Actions rejoue tout à chaque push, sur Linux<br/>+ lint, audit des dépendances, recherche de secrets"]
  C --> D["4. La vérification à la main<br/>on ouvre ADÈS et on fait le parcours, avec un vrai modèle"]
```

## Tester des agents sans modèle

Un test qui appelle une IA est lent, payant, et ne donne jamais deux fois la même réponse. ADÈS a donc un **harnais simulé** : mêmes agents, mêmes outils, mêmes contrôles, avec des réponses écrites d'avance. Ça permet de jouer le parcours le plus important à chaque push :

```mermaid
sequenceDiagram
  participant T as Le test
  participant A as ADÈS
  participant G as Dépôt Git jetable
  T->>A: « il me faut des CGV »
  A->>A: TWO → THREE-Légal → FOURTH-Rédacteur
  A-->>T: un document « à valider »
  T->>A: valider
  A->>G: TWO → THREE-Coding → FOURTH-Codeur
  T->>G: la branche acrom/mission existe ?
  G-->>T: oui ✓
  T->>G: main a bougé ?
  G-->>T: non ✓
```

## Ce qui est testé

| Suite | Ce qu'elle vérifie |
|---|---|
| `demo/tests/core.test.ts` | le Vault ne rend jamais une valeur, ni en liste ni en sortie de commande |
| | l'analyse d'un projet ne sort que les **noms** des clés |
| | un agent ne lit pas `.env` et ne sort pas de son dossier |
| | le parcours complet TWO → Légal → validation → Coding, avec `main` intact |
| `demo/tests/canvas.test.ts` | un agent range des planches de maquette avec leur contenu, et garde une copie d'origine |
| `demo/tests/xd.test.ts` | import Adobe XD : planches, formes, textes, images, tracés, refus d'un faux fichier |
| `demo/tests/figma.test.ts` | import Figma : planches, formes, textes, tracés, images, refus d'un autre fichier |
| `demo/tests/urls.test.ts` | les liens GitHub et GitLab sont compris, tout autre hôte est refusé |
| `backend` (Jest) | créer un projet, y ajouter des Spaces, refuser un nom vide, un type inconnu, un projet inconnu |
| `web` (Vitest) | lister, créer, ajouter un Space via l'API ; échec propre sur une 404 |
| `agents` (pytest) | le service démarre et répond |

## Les types de cas

| Type de cas | Exemple |
|---|---|
| Le cas normal | un lien GitHub est reconnu |
| Le cas interdit | un agent demande à lire `.env` |
| Le cas tordu | une commande imprime le secret : la sortie doit le masquer |
| La donnée invalide | un fichier renommé en `.xd` qui n'en est pas un |
| La non-régression | après le travail d'un agent, `main` est identique |

## Lancer les tests

```sh
cd apps/demo
npm test
```

Aucune clé, aucun compte, aucun réseau n'est nécessaire.

## Voir les résultats

Chaque push lance la CI (`.github/workflows/ci.yml`), avec un job par application. Le résumé du run liste chaque test et son verdict. Rien ne se fusionne tant que ce n'est pas vert.

## Ce qui n'est pas encore testé automatiquement

| Manque | Conséquence | Ce qu'il faudrait |
|---|---|---|
| L'interface | un bouton cassé ne se voit qu'en ouvrant ADÈS | des tests de bout en bout (Playwright) |
| Les réponses des vrais modèles | un prompt dégradé passe la CI | un jeu d'évaluations, joué à la demande |
| La publication GitHub / Vercel / Render | peut casser sans qu'on le sache | un test contre de faux fournisseurs |
| Le Store | connexion d'un outil non vérifiée auprès du service | un appel de contrôle à la connexion |
| La voix | dépend du navigateur | une vérification sur Chrome et Edge |
