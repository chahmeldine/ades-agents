---
name: e2e-tests
description: >
  Génère des tests end-to-end Playwright pour les parcours CRITIQUES d'un
  projet — pas une couverture exhaustive. Lit app-manifest/features.md.
  Déclencheurs : "tests e2e", "test de bout en bout", "playwright".
---

# e2e-tests

## Principe : parcours critiques seulement

Pas de couverture exhaustive dès le départ — trop de maintenance pour un
solo dev. Un test par **parcours critique** identifié dans
`app-manifest/features.md` (typiquement : auth, et le cœur de la
fonctionnalité F1). Si features.md n'existe pas encore, lancer le skill
`app-spec` d'abord.

## Pas de dépendance pré-installée

Comme `design-system` (qui utilise `npx --yes style-dictionary` à la
demande plutôt que d'alourdir le template), ce skill n'ajoute Playwright
qu'au moment où il est réellement invoqué sur un projet — jamais par défaut
dans `apps/web/package.json`.

## Étapes

1. Lire `app-manifest/features.md`, identifier 1 à 3 parcours critiques
   (pas plus, sauf demande explicite).
2. Si absent, créer `apps/web/playwright.config.ts` depuis
   `templates/playwright.config.ts.template`.
3. Un fichier de test par parcours dans `apps/web/tests/e2e/<parcours>.spec.ts`
   (voir `templates/example.spec.ts.template` comme gabarit).
4. Documenter dans le README du projet : `npx playwright test` (installe
   Playwright à la volée si absent, comme le fait déjà `build-tokens.sh`
   pour Style Dictionary).

## Ce que ce skill ne fait PAS

- Pas de tests unitaires (hors périmètre — un autre outil, un autre skill
  si besoin un jour).
- Pas de tests visuels/screenshot (overkill à ce stade).
- Pas de CI configurée automatiquement — à faire manuellement si le projet
  en a besoin (`.github/workflows/e2e.yml`), pas généré par ce skill.
