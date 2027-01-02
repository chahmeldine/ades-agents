# AGENTS.md — Contexte projet pour agents IA

Ce fichier est lu automatiquement par les agents IA compatibles (Codex,
Cursor, Gemini CLI, Copilot, Aider, Zed, Windsurf, Devin...) à chaque
session. Il décrit l'architecture et les règles à respecter. NE PAS y
mettre de secrets.

> Pour Claude Code spécifiquement : voir `CLAUDE.md` (pointeur d'une ligne
> vers ce fichier — Claude Code ne lit pas AGENTS.md nativement).

**Avant toute chose : lire [WORKLOG.md](WORKLOG.md)** — historique des
décisions déjà prises dans ce projet et pourquoi, pour ne pas
reproposer/redéfaire ce qui a déjà été tranché — puis
[memory/CONTEXT.md](memory/CONTEXT.md) (état actuel) et
[memory/HANDOFF.md](memory/HANDOFF.md) (où la session précédente s'est arrêtée).
Repart de zéro à chaque nouveau projet créé depuis ce template.

**En fin de session** : réécrire `memory/HANDOFF.md` (fait / vérifié / reste à
faire / en attente de l'utilisateur), mettre à jour `memory/CONTEXT.md` si l'état a
changé, et ajouter au WORKLOG toute décision qui mérite d'être retenue.
Les tests et `check:arch` font foi, pas l'affirmation de l'agent.

## But du projet
Système agentique agnostique pour concevoir et déployer des applications
**web (Nuxt 3)** et **mobile (Flutter)** à partir d'une source de vérité unique.

## Les 3 principes (non négociables)
1. **Source unique** : tout part de `app-manifest/`. Web et mobile lisent la même
   chose → zéro divergence.
2. **Secrets = références** : ne JAMAIS écrire un secret en clair dans le code ou
   le contexte. Les secrets vivent dans le coffre-fort chiffré et sont injectés
   par le MCP secrets-sync. **Avant de dire qu'une action est impossible faute
   d'accès/de token, toujours vérifier le coffre en premier** — voir
   "Vérifier les accès avant de conclure" ci-dessous. Ne jamais présumer qu'un
   accès manque sans l'avoir vérifié.
3. **Agnostique** : chaque provider (Vercel, Supabase, Railway, Drive…) implémente
   une interface commune et reste interchangeable. Étendu au stack lui-même :
   frontend (Nuxt ou Next) et base de données (Neon ou Supabase) sont un choix
   figé une fois au démarrage du projet (`app-manifest/stack.json`, skill
   `stack-init`) — jamais une dépendance en dur dans le code. Étendu aussi aux
   *instructions elles-mêmes* : ce fichier (AGENTS.md), pas un format propriétaire
   à un seul outil.

## Vérifier les accès avant de conclure

Ce template propose deux coffres possibles (SOPS local et Infisical) mais
un seul est branché à la fois sur un projet donné. Erreur déjà commise sur
un projet dérivé de ce template : conclure "aucun accès disponible" en ne
vérifiant que le coffre SOPS local (`secrets/secrets.enc.yaml` — souvent
absent, seul le `.example` existe) sans regarder si Infisical est le
backend réellement actif.

**Procédure obligatoire avant d'affirmer qu'une action nécessitant un
accès externe (API, provisioning, déploiement) est impossible :**

1. Regarder `SECRETS_BACKEND` dans `.mcp.json` (racine du projet) —
   `"sops"` ou `"infisical"`. C'est la seule source de vérité sur quel
   coffre est actif, ne pas supposer.
2. Lister les clés réellement présentes avec l'outil MCP
   `mcp__secrets-sync__decryptSecrets` (`listKeysOnly: true` par défaut —
   ne jamais demander les valeurs sauf besoin explicite et légitime).
   Cette liste répond directement à "est-ce qu'on a accès à X".
3. En cas de doute sur Bitwarden/écriture Infisical : `mcp__secrets-sync__checkVaultAccess`
   (booléens uniquement, aucune valeur).
4. Seulement si l'étape 2 confirme l'absence de la clé nécessaire : le
   dire clairement à l'utilisateur et proposer de l'ajouter au coffre
   (jamais lui demander de la coller en clair dans le chat — passer par
   un fichier local `.env`/le coffre, cf. principe "Secrets = références").

### Identifiants destinés à l'humain (login d'un service créé)

Quand tu crées un service avec un login que l'utilisateur devra utiliser :
appelle `mcp__secrets-sync__createCredential` (écrit Infisical **et**
Bitwarden). Ne demande jamais à l'utilisateur de copier-coller un mot de
passe, ne l'affiche jamais. Pour t'en servir dans une commande :
`infisical run --path=/<projet> -- <commande>` (la commande lit
`$<SERVICE>_PASSWORD` dans son environnement). Détail :
`mcp-servers/secrets-sync/README.md`, mise en place : `docs/bitwarden-setup.md`.

### DNS des domaines laissés chez o2switch

Ne pas migrer ces zones vers Cloudflare (WordPress/mail en place). Pour une nouvelle
URL (sous-domaine) : `bash scripts/dns.sh upsert … ` d'abord en simulation, puis
`--apply`. Jamais la racine, `MX` ni noms protégés (garde-fous dans le code). Ne
demande pas à l'utilisateur d'ajouter l'enregistrement à la main. Détail :
`docs/dns-o2switch.md`.

### Ne jamais faire imprimer la valeur d'un secret dans une sortie visible

Incident réel sur un projet dérivé de ce template : une commande CLI
Infisical lancée pour lister les clés a été appelée sans `--plain` ni nom
de clé précis, ce qui a fait imprimer un tableau avec **toutes les
valeurs en clair** (tokens GitHub/Render/Vercel/Neon/Cloudflare/AWS) —
dans un canal (sortie d'outil agent) différent d'un terminal local d'un
développeur, donc potentiellement journalisé/relisible ailleurs. Le
coffre lui-même n'a pas fauté (aucun secret en dur dans le code/Git) :
c'est l'usage interactif d'un outil de listing qui a exposé les valeurs
hors de son contexte prévu.

**Règle :** toute commande qui *pourrait* afficher une valeur de secret
(CLI `infisical secrets`, `decryptSecrets` sans `listKeysOnly`, `env |
grep`, `cat .env`, etc.) est interdite sauf besoin explicite et ciblé
d'UNE valeur précise pour l'utiliser immédiatement dans un appel
programmatique (jamais pour "regarder ce qu'il y a"). Dans ce cas :
- cibler une seule clé (`infisical secrets get NOM --plain`), jamais un
  listing complet ;
- rediriger/consommer la valeur directement dans la commande suivante
  (variable shell, fichier temporaire scratchpad) sans jamais l'écrire
  telle quelle dans un message ou un `echo` visible ;
- si seule la présence/absence d'une clé importe (cas ci-dessus),
  utiliser `listKeysOnly: true` — ne jamais demander les valeurs juste
  pour vérifier qu'une clé existe.

## Découpage Skills vs MCP
- **Skill** = produit du contenu (md, json, assets). Va dans `skills/<nom>/SKILL.md`.
- **MCP** = appelle une API authentifiée ou manipule des secrets. Va dans
  `mcp-servers/<nom>/` (structure identique au MCP `drive` : index.ts + tools/ +
  client.ts + secrets.ts). Langage : TypeScript, SDK MCP officiel.

## Arborescence
```
AGENTS.md       Instructions agent, agnostique au modèle (ce fichier)
CLAUDE.md       Pointeur d'une ligne vers AGENTS.md (spécifique Claude Code)
WORKLOG.md      Historique des décisions — à lire avant de proposer un changement
memory/         CONTEXT.md (état actuel), HANDOFF.md (reprise entre sessions)
app-manifest/   SOURCE DE VÉRITÉ (sortie des skills), inclut stack.json
skills/         conception (app-spec, design-system, naming-convention,
                branding, identity, legal, stack-init, e2e-tests,
                project-docs, doc — tous ✅)
mcp-servers/    infra (drive, secrets-sync, figma, github, vercel, supabase,
                railway — tous ✅)
terraform/      provisioning infra (GitHub, Vercel, Cloudflare R2/CDN, Neon,
                Render) — modules/ + environments/<projet>/
secrets/        coffre-fort chiffré (SOPS + age) — ou Infisical (en ligne),
                voir mcp-servers/secrets-sync/README.md
apps/site/      site de présentation (pages .dc.html + build.mjs), déployé sur Cloudflare Pages
apps/web/       Nuxt 3 par défaut, Next.js en option (stack.json) — src/{app,features,shared}
apps/api/       FastAPI + LangGraph : le backend (agents ONE → FOURTH). `pytest` pour les tests
apps/backend/   ancien squelette NestJS, abandonné
apps/agents/    embeddings locaux pour la mémoire
contracts/      openapi.json généré (contrat front↔back)
mobile/         Flutter
scripts/        build-tokens.sh, deploy.sh, tf-*.sh, setup-hooks.sh, dns.sh
.githooks/      pre-commit : scan de secrets (gitleaks)
docs/           ARCHITECTURE.md, NOUVEAU-PROJET.md, penpot-setup.md,
                secrets-migration.md, bitwarden-setup.md, dns-o2switch.md,
                SECURITY.md, CLEAN-ARCHITECTURE.md
```

## Règles de fichiers (gitignore)
- `app-manifest/identity.md` : infos entreprise → LOCAL, jamais push.
- `cgv.md` / `privacy.md` : publics → push OK.
- `age.key`, `.env*`, `.mcp.json` : jamais push. `secrets.enc.yaml` est chiffré → push OK.

## Design system
- Source d'inspiration LIBRE (HTML, URL, logo, image, texte, ou champ libre).
- Sortie FIXE : `app-manifest/design-tokens.json` (3 niveaux : primitif →
  sémantique → composant), format W3C DTCG.
- Couvre la FORME complète : couleurs, typo, rayons, ombres, espacements, icônes.
- Icônes : détecter le set existant et le réutiliser, ne pas inventer.
- Build : `scripts/build-tokens.sh` (Style Dictionary) → web + mobile.
- Penpot (recommandé, gratuit/self-hostable, MCP officiel) ou Figma (Enterprise
  uniquement) = sortie optionnelle (push après génération), pas une entrée
  obligatoire.

## Structure du code et sécurité applicative
**Clean Architecture feature-based** — guide : `docs/CLEAN-ARCHITECTURE.md`. Identique
back (`apps/backend/src/`) et front (`apps/web/src/`) : `app/` (composition), `features/<f>/{domain,
application, infrastructure, presentation, tests}`, `shared/`.
- **Dépendances** : presentation → application → domain ; infrastructure → application
  → domain ; `app/` seul assemble. Domain/application n'importent jamais un framework
  (Fastify, Vue, Nuxt) ni l'infrastructure. Contrôlé par `npm run check:arch` — doit
  rester vert, ne jamais désactiver une règle pour « faire passer ».
- **Use case** = une action métier (`execute`), dépend de **ports** (interfaces), testé avec
  de faux ports. Erreurs métier typées (`shared/errors`), traduites en HTTP à la frontière.
- Créer les dossiers d'une feature seulement s'ils servent (YAGNI). Gabarits :
  `apps/backend/src/features/users|health`, `apps/web/src/features/status`.
- **Contrat front↔back** : `contracts/openapi.json` (`npm run export:openapi`), le front
  n'importe jamais les entités du back.
- **Sécurité** : toute route a des schémas Zod (corps, paramètres, réponse) ; jamais de
  secret dans `runtimeConfig.public` ni dans les logs/erreurs ; SQL paramétré ;
  autorisation vérifiée côté serveur à chaque requête. Mesures en place : `docs/SECURITY.md`.
- **Tests de sécurité** : `docs/SECURITY-TESTING.md` (OWASP Top 10:2025, méthodologie 4×4 RSC, Quality & Security Gate). Chaque route API est classée publique, privée ou restreinte dès sa conception (skill `skills/security-tests`, `app-spec` étape 4) ; un agent ne désactive jamais un contrôle ni ne modifie le résultat attendu d'un test pour le contourner.
- `npm test` (back et web) et `npm run check:arch` doivent rester verts.

## Conventions
- Frames/boards (Penpot ou Figma) : préfixes `Page/` (web) et `Screen/` (mobile), PascalCase.
- Tokens : raisonner en sémantique (`primary`), jamais en valeur brute (`#4F46E5`).
- Pages : chaque page liée à une fonctionnalité (`Lié à : Fx`), aucune orpheline.

## Stack
Web : Nuxt 3 · API : FastAPI (apps/api) · Agents : LangGraph Python ·
Database : Neon par défaut, Supabase en option · Mobile : Flutter (Dart) ·
MCP : TypeScript · Tokens : Style Dictionary · Secrets : SOPS + age ou
Infisical (recommandé) · Infra : Terraform · Sécurité : gitleaks pre-commit ·
Distrib mobile : APK via Google Drive (Android ; iOS plus tard via TestFlight).

## Documentation du projet
Pour créer ou mettre à jour le site de doc d'un projet (présentation, fonctionnalités,
historique des choix, design, architecture, API, tests) : suivre `skills/doc/SKILL.md`.
Une fonctionnalité livrée dans un projet qui a un `.docsite/` se documente dans la foulée.

## Commits, CI et preuve (SDD)
Détail : `docs/CI.md`. Règles pour l'agent :
- Messages de commit : `type(portée): description` (`feat`, `fix`, `test`, `docs`, `refactor`, `chore`, `ci`, `build`, `perf`, `style`, `revert`). Un `fix` commence par un commit `test` qui reproduit le bug.
- Un commit d'agent porte les trailers `Req` (identifiant `Fx` de `features.md`), `Task-Id`, `Agent-Role` (`tests`, `implementation` ou `review`), `Model`, `Attempt`. L'agent d'implémentation ne modifie jamais un fichier de test : `scripts/ci/guard-tests.sh` le vérifie.
- La CI (GitHub ou GitLab, mêmes scripts `scripts/ci/`) historise chaque étape, échecs compris. Mode strict par défaut. **Ne jamais merger tant que la CI n'est pas verte**, même si la plateforme laisse le bouton actif, et ne jamais passer `CI_STRICT=0` ou désactiver une étape pour faire passer. Le verdict vient de la CI, pas de l'affirmation de l'agent.

Après chaque envoi (`git push`), l'agent lit l'état des workflows GitHub Actions, jusqu'à leur fin, et corrige ou signale tout échec avant de dire que le travail est terminé.

## Quand on ajoute une brique
1. Skill → créer `skills/<nom>/SKILL.md` + `templates/`.
2. MCP → copier la structure de `mcp-servers/drive/`, adapter les tools.
3. Provider d'infra → copier la structure d'un module `terraform/modules/`,
   vérifier le schéma réel du provider (`terraform validate`) avant de
   supposer les noms d'attributs.
4. Mettre à jour le tableau d'avancement dans README.md.
5. **Ajouter une entrée dans WORKLOG.md** : quoi, pourquoi, alternatives
   écartées et pourquoi — pas juste "quoi", le raisonnement compte pour
   la prochaine session/le prochain modèle.
