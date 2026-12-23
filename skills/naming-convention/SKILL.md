---
name: naming-convention
description: >
  Établit et documente les conventions de nommage du projet : fichiers, composants,
  variables, routes, écrans, tokens. Produit app-manifest/naming-convention.md, la
  référence unique consultée par tous les skills et développeurs. Déclencheurs :
  "conventions de nommage", "comment nommer", "naming", "règles de fichiers".
---

# Skill : naming-convention

## Rôle
Définir UNE FOIS les règles de nommage du projet et les figer dans
`app-manifest/naming-convention.md`. Tout le reste (code, skills, MCP) se réfère
à ce document — aucune convention inventée en cours de route.

## Quand l'utiliser
Après `app-spec` (on connaît les fonctionnalités et les pages), avant de coder.
Peut être relancé si un nouveau type d'entité apparaît.

## Sorties
1. `app-manifest/naming-convention.md` — référence unique des conventions

## Procédure

### Étape 1 — Recueillir le contexte
Lire `app-manifest/features.md`, `pages-web.md`, `pages-mobile.md` pour connaître
les entités du projet (pages, écrans, fonctionnalités, modèles de données).

### Étape 2 — Appliquer les règles par couche

#### Fichiers & dossiers
| Couche | Convention | Exemple |
|--------|-----------|---------|
| Dossiers | kebab-case | `user-profile/` |
| Composants Vue/Nuxt | PascalCase | `UserCard.vue` |
| Pages Nuxt | kebab-case | `user-profile.vue` |
| Composants Flutter | PascalCase | `UserCard.dart` |
| Écrans Flutter | PascalCase + Screen | `UserProfileScreen.dart` |
| Services/Repos | camelCase | `userService.ts` |
| Tokens design | camelCase | `colorPrimary` |
| Tests | même nom + `.spec` | `UserCard.spec.ts` |

#### Routes web (Nuxt)
- kebab-case : `/user-profile`, `/reset-password`
- Segments dynamiques entre crochets : `[id]`, `[slug]`
- Groupes de layout entre parenthèses : `(auth)/login`

#### Écrans mobile (Flutter)
- PascalCase + suffixe `Screen` : `HomeScreen`, `UserProfileScreen`
- Fichier : snake_case `home_screen.dart`
- Route nommée : snake_case `home_screen`

#### Variables & fonctions
- TypeScript/Dart : camelCase (`userId`, `fetchUser()`)
- Constantes : SCREAMING_SNAKE_CASE (`MAX_RETRY`, `API_BASE_URL`)
- Types/Interfaces TS : PascalCase (`UserProfile`, `ApiResponse`)
- Classes Dart : PascalCase (`UserRepository`)

#### Tokens design
- 3 niveaux : primitif → sémantique → composant
- camelCase : `colorPrimary500`, `colorTextPrimary`, `buttonRadius`

#### Frames / boards (Penpot par défaut, Figma si Enterprise)
- Web : préfixe `Page/` + PascalCase → `Page/UserProfile`
- Mobile : préfixe `Screen/` + PascalCase → `Screen/UserProfile`

### Étape 3 — Cas spéciaux du projet
Lister les entités métier du projet et valider leur nommage :
- Modèles de données (ex : `User`, `Order`, `Product`)
- Noms des fonctionnalités F1…Fn
- Noms de variables d'environnement (`NUXT_PUBLIC_API_URL`, `SUPABASE_URL`)

### Étape 4 — Écrire app-manifest/naming-convention.md
Utiliser le template `templates/naming-convention.template.md`.

### Étape 5 — Vérifier la cohérence (checklist)
- [ ] Pas de règle contradictoire entre couches
- [ ] Exemples concrets tirés du projet (pas génériques)
- [ ] Variables d'environnement cohérentes avec les MCP utilisés
- [ ] Cohérence web ↔ mobile pour les entités partagées

## Principes
- Une seule source de vérité : `app-manifest/naming-convention.md`
- Pas de cas d'exception non documenté
- Les règles doivent être vérifiables mécaniquement (linter, review)
