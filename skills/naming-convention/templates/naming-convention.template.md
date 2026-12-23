# Conventions de nommage — {{APP_NAME}}

> Dernière mise à jour : {{DATE}}
> Généré par : skill `naming-convention`

## Fichiers & dossiers

| Couche | Convention | Exemple |
|--------|-----------|---------|
| Dossiers | kebab-case | `user-profile/` |
| Composants Vue/Nuxt | PascalCase | `UserCard.vue` |
| Pages Nuxt | kebab-case | `[id].vue`, `user-profile.vue` |
| Composants Flutter | PascalCase | `UserCard.dart` |
| Écrans Flutter | PascalCase + Screen | `UserProfileScreen.dart` |
| Fichiers Dart | snake_case | `user_profile_screen.dart` |
| Services TS | camelCase + Service | `userService.ts` |
| Repositories TS | camelCase + Repo | `userRepo.ts` |
| Tests | même nom + `.spec` | `UserCard.spec.ts` |
| Tokens design | camelCase | `colorPrimary` |
| Assets | kebab-case | `hero-banner.png` |

## Routes web (Nuxt)

```
/                        → page d'accueil
/auth/login              → connexion
/auth/register           → inscription
/dashboard               → tableau de bord
/[entite]/[id]           → détail d'une entité
/[entite]/[id]/edit      → édition
```

- Toujours en kebab-case
- Segments dynamiques : `[id]`, `[slug]`
- Groupes de layout : `(auth)/`, `(app)/`

## Écrans mobile (Flutter)

| Écran | Classe | Fichier | Route nommée |
|-------|--------|---------|--------------|
| Accueil | `HomeScreen` | `home_screen.dart` | `home_screen` |
| Connexion | `LoginScreen` | `login_screen.dart` | `login_screen` |
| {{SCREEN}} | `{{SCREEN}}Screen` | `{{screen}}_screen.dart` | `{{screen}}_screen` |

## Variables & fonctions

```typescript
// TypeScript
const userId = "abc123";           // camelCase
async function fetchUser() {}      // camelCase
const MAX_RETRY = 3;               // SCREAMING_SNAKE_CASE
type UserProfile = { ... };        // PascalCase
interface ApiResponse<T> { ... }   // PascalCase
```

```dart
// Dart
final String userId = 'abc123';    // camelCase
Future<User> fetchUser() async {}  // camelCase
const int maxRetry = 3;            // camelCase (Dart convention)
class UserRepository { ... }       // PascalCase
```

## Variables d'environnement

```bash
# Web (Nuxt) — préfixe NUXT_PUBLIC_ pour les vars exposées au client
NUXT_PUBLIC_API_URL=
NUXT_PUBLIC_SUPABASE_URL=
SUPABASE_SERVICE_KEY=              # côté serveur uniquement

# Mobile (Flutter) — fichier .env lu au build
API_BASE_URL=
SUPABASE_URL=
SUPABASE_ANON_KEY=
```

## Entités métier du projet

| Entité | TS | Dart | Route | Écran |
|--------|-----|------|-------|-------|
| Utilisateur | `User` | `User` | `/users/[id]` | `UserScreen` |
| {{ENTITY}} | `{{Entity}}` | `{{Entity}}` | `/{{entities}}/[id]` | `{{Entity}}Screen` |

## Frames Figma

- Web : `Page/` + PascalCase → `Page/UserProfile`, `Page/Dashboard`
- Mobile : `Screen/` + PascalCase → `Screen/UserProfile`, `Screen/Home`

## Tokens design

```
// Primitif   → sémantique       → composant
// colorBlue500 → colorPrimary → buttonBackground
```

Règle : jamais de valeur brute dans un composant. Toujours via un token sémantique.
