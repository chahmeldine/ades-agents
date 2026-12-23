# Démarrer un nouveau projet depuis ce template

Ce repo est un **template** : la mécanique (skills, MCP, structure, règles) est
réutilisable. Chaque projet ne remplit que SON contenu (app-manifest, code,
secrets). Voici comment partir d'un nouveau projet proprement.

## 1. Marquer ce repo comme Template (une seule fois)

Sur GitHub, sur le repo `repo-base` :
```
Settings → coche "Template repository"
```
Désormais un bouton **"Use this template"** apparaît sur la page du repo.

## 2. Créer un nouveau projet (à chaque nouvelle app)

```
Page du repo → "Use this template" → "Create a new repository"
   → nom du nouveau repo (ex : app-client-acme)
   → Create
```
Tu obtiens un repo **neuf et propre** (sans l'historique git du template),
identique à la base.

Puis en local :
```bash
git clone https://github.com/TON-USER/app-client-acme.git
cd app-client-acme
bash scripts/setup-hooks.sh   # active le scan de secrets pré-commit
claude          # Claude Code lit CLAUDE.md et connaît déjà l'architecture
```

## 3. Remplir le contenu du projet (dans cet ordre)

| Étape | Quoi | Skill / outil | Sortie |
|-------|------|---------------|--------|
| 0 | Choisir le stack (figé pour tout le projet) | stack-init | app-manifest/stack.json |
| 1 | Fonctionnalités + user stories | app-spec | app-manifest/features.md |
| 2 | Pages web + mobile | app-spec | pages-web.md, pages-mobile.md |
| 3 | Design system (source libre) | design-system | design-tokens.json, components.md |
| 4 | Logo / favicon / header | branding | app-manifest/branding/ |
| 5 | Infos entreprise (LOCAL) | identity | app-manifest/identity.md |
| 6 | CGV + confidentialité | legal | app-manifest/legal/ |
| 7 | Build tokens | scripts/build-tokens.sh | web + mobile theme |
| 8 | Secrets du projet | secrets-sync (MCP) | Infisical ou secrets/secrets.enc.yaml |
| 9 | Déploiement | scripts/deploy.sh | infra Vercel/Render/Neon/Cloudflare + repo GitHub |
| 10 | Tests critiques (optionnel) | e2e-tests | apps/web/tests/e2e/ |

## 4. Ce qui est VIDE au départ vs REMPLI par projet

VIDE dans le template (à remplir) :
- `app-manifest/` (structure seule)
- `apps/web/`, `mobile/` (scaffold)
- `secrets/` (pas de secret commité)
- `identity.md` (créé en local, jamais push)
- `WORKLOG.md` (repart vide — historique propre à CE projet, pas hérité)
- `memory/CONTEXT.md` et `memory/HANDOFF.md` (remis à l'état de gabarit)

IDENTIQUE entre projets (ton savoir-faire) :
- `skills/`, `mcp-servers/`, `AGENTS.md`, `CLAUDE.md`, structure,
  `.gitignore`, `docs/`

## 5. Améliorer le template

Quand tu améliores un skill ou un MCP, fais-le **dans le repo template**, pas
dans un projet. Les futurs projets en bénéficieront automatiquement.
(Les projets DÉJÀ créés ne reçoivent pas les mises à jour — c'est le comportement
normal d'un template GitHub. Pour partager les améliorations entre projets
existants, voir l'option "skills partagés" dans docs/ARCHITECTURE.md.)

## Checklist nouveau projet
- [ ] Repo créé via "Use this template"
- [ ] Cloné en local, hooks activés (`scripts/setup-hooks.sh`), `claude` lancé
- [ ] Stack choisi (`app-manifest/stack.json`)
- [ ] features.md rempli
- [ ] pages-web.md / pages-mobile.md remplis
- [ ] design-tokens.json généré
- [ ] identity.md créé (local)
- [ ] CGV / confidentialité générées
- [ ] secrets configurés
- [ ] premier déploiement OK
