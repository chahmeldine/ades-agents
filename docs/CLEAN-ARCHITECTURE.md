# Clean Architecture — feature-based (front et back)

Règle d'or : **le métier ne dépend d'aucun framework ni d'aucune infrastructure**
(ni Vue/Nuxt, ni Fastify, ni base de données). Les technologies restent dans les
couches externes. Ce guide s'applique à `apps/backend/` et `apps/web/`.

Approche : **Feature-Based** (découpage par fonctionnalité) + **Clean
Architecture** (dépendances vers le cœur) + **Ports & Adapters** (contrats entre
le métier et la technique).

## Structure (identique front et back)

```
src/
├── app/            composition : config, bootstrap (câblage des dépendances), serveur / router
├── features/
│   └── <feature>/
│       ├── domain/           entités, value objects, erreurs métier
│       ├── application/      use-cases/, ports/ (interfaces), dto
│       ├── infrastructure/   implémentations des ports (HTTP, base, stockage)
│       ├── presentation/     back : http/ (routes, schémas) · front : pages, composants, composables
│       └── tests/
└── shared/         transversal SANS logique métier (errors, utils, ui)
```

Les dossiers d'une feature ne sont créés que s'ils servent (YAGNI) : `health`
n'a que `application/` et `presentation/`.

## Règles de dépendance (vérifiées automatiquement)

```
presentation ──> application ──> domain
infrastructure ─> application ──> domain
app (composition) assemble les implémentations et injecte les use cases
```

| Couche | Peut importer | Ne doit jamais importer |
|---|---|---|
| domain | rien (ni framework) | application, infrastructure, presentation, app, Fastify/Zod/Vue/Nuxt |
| application | domain | infrastructure, presentation, app, Fastify/Vue/Nuxt |
| infrastructure | application (ports), domain | presentation, app |
| presentation | application (use cases) | infrastructure, app |
| shared | — | features, app |

Une feature n'importe pas les entrailles d'une autre. Pas de cycle.

**Contrôle** : `npm run check:arch` (dependency-cruiser) dans `apps/backend/` et
`apps/web/`. Les règles sont dans `.dependency-cruiser.cjs`.

## Où va quoi

| Besoin | Où |
|---|---|
| Règle métier, invariant | `domain/` (entité, value object) |
| Action métier cohérente (« obtenir un utilisateur ») | `application/use-cases/` — une classe `GetUser`, méthode `execute` |
| Contrat vers l'extérieur (« chercher un user par id ») | `application/ports/` (interface) |
| Prisma/Drizzle/Neon, fetch, localStorage | `infrastructure/` — implémente le port, fait le mapping |
| Validation d'entrée (Zod), codes HTTP, DTO de réponse | `presentation/http/` (back) |
| Page, composant, état de chargement | `presentation/` (front) |
| Qui instancie quoi | `app/bootstrap/container.ts` |
| Lecture de `process.env` | `apps/backend/src/app/config/env.ts` uniquement |

## Erreurs

Erreurs métier **typées** (`shared/errors/DomainError.ts` : `NotFoundError`,
`RuleViolationError`, `ConflictError`, `UnauthenticatedError`, `ForbiddenError`),
levées par le domaine/l'application. La traduction en statut HTTP n'existe qu'à
la frontière : `apps/backend/src/app/http/plugins/errors.ts`. Le message d'une
`DomainError` est visible par l'appelant : ni détail technique, ni donnée sensible.

## Frontière front ↔ back

Le front **n'importe jamais** les entités du back. Ils partagent un contrat :
`contracts/openapi.json`, généré depuis les schémas Zod (`cd apps/backend && npm run
export:openapi`). Le front définit ses propres DTO/modèles de présentation.

## Tests

| Quoi | Comment |
|---|---|
| Use case | unitaire avec **faux ports**, sans framework ni réseau (`features/*/tests/`) |
| Adaptateur d'infrastructure | test d'intégration |
| Routes HTTP | `app.inject()` (`apps/backend/src/app/tests/`) |
| Front | Vitest (`npm test` dans `apps/web/`) ; ne monte pas Vue pour tester un use case |

## Ajouter une feature (checklist)

1. `features/<f>/domain` : entités + erreurs (si règle métier).
2. `application/ports` : interfaces nécessaires ; `application/use-cases` : un use case par action.
3. `infrastructure` : implémentation du port.
4. `presentation` : route + schéma Zod (back) / composant + composable (front).
5. `app/bootstrap/container.ts` : câbler ; enregistrer la route dans `createHttpApp.ts`.
6. Tests du use case avec faux port ; `npm test` et `npm run check:arch` verts.
7. Back : `npm run export:openapi` si le contrat change.

## Exemples de référence dans le repo

- Back : `apps/backend/src/features/users/` (4 couches complètes, port + adaptateur
  en mémoire — feature de **démonstration**, non exposée en production),
  `apps/backend/src/features/health/` (minimal).
- Front : `apps/web/src/features/status/` (port `StatusGateway`, adaptateur HTTP,
  use case, composable, composant), câblage dans `apps/web/src/app/bootstrap/`.

## Organisation du dépôt

```
apps/backend/   API (Fastify)         apps/web/   frontend (Nuxt)
contracts/      contrat OpenAPI       docs/       guides (CLEAN-ARCHITECTURE, SECURITY…)
memory/         état courant + reprise entre sessions (CONTEXT.md, HANDOFF.md)
WORKLOG.md      historique des décisions (fichier unique, à la racine)
```

`mobile/` reste à la racine pour l'instant. `docs/adr/` n'est pas créé : le
WORKLOG tient lieu de journal des décisions.
