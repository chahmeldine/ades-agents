# CI / SDD — preuve, historique, coût

Chaîne de vérification **indépendante de l'agent et de la plateforme** : toute la logique est dans
`scripts/ci/*` ; `.github/workflows/ci.yml` (GitHub Actions) et `.gitlab-ci.yml` (GitLab CI) ne font que
les appeler. Chaque plateforme ignore le fichier de l'autre : garder les deux ne coûte rien.

## Flux

1. **Étape 0 — pre-commit** (`.githooks/pre-commit`) : scan de secrets gitleaks. Un échec ne crée aucun commit ;
   il est quand même enregistré (`reports/steps.log`, et table `runs` si `RUNS_DB_URL` est défini).
2. **Message de commit** (`.githooks/commit-msg`) : format `type(portée): description`.
3. **CI** à chaque PR/MR et chaque push sur la branche par défaut : `commits` (format + trailers + garde-fou
   tests), puis par application (`backend`, `web`) : lint, tests unitaires (JUnit), `check:arch`, `npm audit` ; et la suite
   pytest du moteur FastAPI (`apps/api`, dépendances verrouillées).
   `e2e` seulement si `apps/web/playwright.config.ts` existe (voir `skills/e2e-tests`).
4. **Documentation** : en mode strict, si tout est vert, le job `docs` met à jour `docs/STATUS.md`
   (exigences validées) et le pousse avec `[skip ci]`.

Les échecs restent historisés : `reports/` est conservé comme artefact même en cas d'échec (30 jours), et la
table `runs` (`scripts/ci/runs.sql`) garde tout sans limite.

## Mode strict (défaut) et mode observation

| `CI_STRICT` | Comportement |
|---|---|
| `1` (défaut) | Test rouge = CI rouge = **pas de merge**. Le job `docs` tourne seulement quand tout est vert. |
| `0` | Observation : chaque étape s'exécute et est historisée avec son vrai statut, mais n'échoue jamais le pipeline. Job `docs` ignoré. |

### Verrouiller le bouton « Merge »

Une CI rouge se voit sur la PR, mais c'est la plateforme qui grise le bouton :

- **GitHub** : Settings > Branches > règle sur `main` > « Require status checks to pass », avec les checks
  `verify (backend)`, `verify (web)`, `verify (api)` et `e2e`. Sur un dépôt **privé**, demande GitHub Pro. Ces réglages ne sont
  pas copiés quand on crée un dépôt depuis le template : à faire par projet.
- **GitLab** : Settings > Merge requests > « Pipelines must succeed » (disponible en gratuit).

Réglage : variable `CI_STRICT` du dépôt (GitHub : Settings > Secrets and variables > Actions > Variables ;
GitLab : Settings > CI/CD > Variables). Rien à régler pour être en strict.
Le scan de secrets (gitleaks, pre-commit) bloque toujours.

## Commits : `feat` / `fix`, trailers

Types : `feat|fix|test|docs|refactor|chore|ci|build|perf|style|revert`. Un `fix` commence par un commit
`test` qui reproduit le bug (rouge). Trailers (en fin de message) ; **obligatoires** pour tout commit qui
porte `Agent-Role` :

```
Req: F1                     # identifiant de fonctionnalité de app-manifest (F1, F2, …)
Task-Id: t-042
Agent-Role: tests|implementation|review
Model: <nom du modèle>
Attempt: 1
```

`Agent-Role: implementation` ne doit pas modifier de fichier de test (`TEST_PATHS_REGEX` dans
`scripts/ci/ci.conf`) : c'est vérifié par `scripts/ci/guard-tests.sh`, pas par la bonne volonté de l'agent.

## Variables et secrets

Seuls les **noms** sont documentés ici ; les valeurs vont dans le coffre (Infisical ou SOPS, voir
`docs/secrets-migration.md`) puis dans les réglages de la plateforme CI.

| Nom | Où | Rôle |
|---|---|---|
| `CI_STRICT` | variable CI, optionnelle | 1 strict (défaut) / 0 observation |
| `RUNS_DB_URL` | secret CI + local | Postgres de la table `runs` (optionnel) |
| `CI_PUSH_TOKEN` | secret GitLab seulement | jeton `write_repository` pour le job `docs` |

## Ajouter une application

1. L'ajouter à `CI_APPS` (`scripts/ci/ci.conf`) et aux deux matrices (`ci.yml`, `.gitlab-ci.yml`).
2. Étendre `scripts/ci/test-app.sh` si elle n'utilise pas `node:test` ou Vitest.

## Limites connues

- Détection de non-régression (comparaison des JUnit main vs commit) : **pas encore écrite**.
- Pas d'orchestrateur d'agents A/B ni de capture automatique tokens/coût : la table `runs` a les colonnes
  de temps et de contexte ; les tokens sont à ajouter quand l'orchestrateur existera.
- Pas de scan gitleaks côté CI (le pre-commit local est contournable avec `--no-verify`).
- Les pipelines YAML n'ont pas été exécutés sur GitHub/GitLab au moment de l'écriture ; premier push = premier test réel.
