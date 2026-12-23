---
name: app-spec
description: >
  Génère les specifications d'une application à partir d'un brief : la liste
  des fonctionnalités de la V1 et, sous chaque fonctionnalité, les user stories
  rattachées à un objectif. Produit features.md, pages-web.md et pages-mobile.md
  dans app-manifest/. À utiliser au tout début de la conception, AVANT le design
  system et le code. Déclencheurs : "spec d'app", "lister les fonctionnalités",
  "user stories", "features.md", "arborescence des pages".
---

# Skill : app-spec

## Rôle
Transformer un brief en documents de conception lisibles (Markdown), source de
vérité pour tout le reste du système (design, code web Nuxt, code mobile Flutter).

## Quand l'utiliser
Première étape de la Station 1 (conception), avant `design-system` et `branding`.

## Sorties (toujours dans `app-manifest/`)
1. `features.md`      — fonctionnalités V1 + user stories par objectif
2. `pages-web.md`     — pages web, une par une, liées aux fonctionnalités
3. `pages-mobile.md`  — écrans mobile, un par un, liés aux fonctionnalités
4. `security.md`      — niveau ASVS, routes classées, exigences vérifiables (skill `security-tests`)

## Procédure

### Étape 1 — Recueillir le brief
Si le brief est vague, poser au maximum 3 questions de cadrage :
- Quel est l'objectif principal de l'app ?
- Qui sont les utilisateurs ?
- Quelles sont les 3 à 6 fonctionnalités indispensables en V1 ?

Ne pas sur-spécifier : la V1 doit rester minimale.

### Étape 2 — Écrire features.md
- Identifier 3 à 8 fonctionnalités MAX pour la V1.
- Numéroter chaque fonctionnalité : F1, F2, F3…
- Pour chacune : un objectif en une phrase, puis 2 à 5 user stories.
- Format user story : « En tant que [rôle], je veux [action] pour [bénéfice]. »
- Utiliser le template `templates/features.template.md`.

Règle : pas de fonctionnalité sans objectif. Pas d'objectif sans au moins une
user story.

### Étape 3 — Écrire pages-web.md et pages-mobile.md
- Dériver les pages directement des user stories.
- Web : penser en routes (`/login`, `/dashboard`…).
- Mobile : penser en écrans (LoginScreen, HomeScreen…).
- Chaque page DOIT référencer la/les fonctionnalité(s) servie(s) : `Lié à : F1`.
- Aucune page orpheline : si une page ne sert aucune fonctionnalité, la retirer
  ou créer la fonctionnalité manquante.
- Utiliser `templates/pages-web.template.md` et `templates/pages-mobile.template.md`.

### Étape 4 — Concevoir la sécurité (obligatoire)
Pour chaque page « authentifié » et chaque action, noter les rôles autorisés ; en déduire la classe
de chaque route de l'API (publique, privée, restreinte). Puis dérouler le skill `security-tests` :
`app-manifest/security.md`, classification des routes, modèle de menaces. La CI refuse un projet
dont une exigence n'a pas de preuve (`scripts/ci/check-security.mjs`).

### Étape 5 — Vérifier la cohérence (checklist)
- [ ] Chaque route de l'API est classée ; chaque exigence de `security.md` a une preuve.
- [ ] Chaque user story est couverte par au moins une page (web ou mobile).
- [ ] Chaque page est liée à au moins une fonctionnalité.
- [ ] La V1 reste minimale (pas de fonctionnalité "nice to have").
- [ ] Numérotation des fonctionnalités cohérente entre les 3 fichiers.

## Principes
- Markdown lisible par un humain ET réutilisable par les skills suivants.
- La traçabilité fonctionnalité → page est obligatoire (le lien `Lié à : Fx`).
- Générique : aucun nom d'app codé en dur, on remplit depuis le brief.
