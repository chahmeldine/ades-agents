# Tests et vérification de sécurité

Méthodologie standard de vérification de la sécurité, de la qualité et de la résilience, fondée sur l'**OWASP Top 10:2025**. Chaque projet dérivé de ce template dispose de contrôles reproductibles, automatisables et intégrables à la CI/CD.

## Hors périmètre

Ces sujets ont leur propre bloc :

- Gestion des secrets : Infisical.
- Détection des secrets : Gitleaks.
- Observabilité et monitoring : Grafana, Loki, Prometheus, OpenTelemetry.
- Journalisation et alertes de sécurité : infrastructure d'observabilité.

## Couverture OWASP Top 10

| Réf. | Risque | Outils et méthodes |
|---|---|---|
| A01 | Contrôle d'accès défaillant | Bruno 4×4 RSC, Playwright, ZAP |
| A02 | Mauvaise configuration de sécurité | Trivy, ZAP |
| A03 | Chaîne d'approvisionnement vulnérable | Dependabot, Trivy |
| A04 | Failles cryptographiques | SonarQube, tests spécifiques |
| A05 | Injections | SonarQube, ZAP |
| A06 | Conception non sécurisée | Threat Dragon, ASVS, 4×4 RSC |
| A07 | Failles d'authentification | Bruno 4×4 RSC, Playwright, ZAP |
| A08 | Défauts d'intégrité | Cosign |
| A09 | Défaillances de journalisation et d'alerte | Bloc observabilité indépendant |
| A10 | Mauvaise gestion des situations exceptionnelles | Vitest, k6, Toxiproxy |

## Outils

| Outil | Fonction | Statut |
|---|---|---|
| Bruno | Tests API et méthodologie 4×4 RSC | Existant |
| Dependabot | Détection et mise à jour des dépendances vulnérables | Existant |
| Trivy | Analyse des dépendances, conteneurs et configurations IaC | Existant |
| Vitest | Tests unitaires et d'intégration | Existant |
| Playwright | Tests E2E et vérification des autorisations | Existant |
| k6 | Tests de charge et de performance | Existant |
| SonarQube | Analyse statique du code, qualité et vulnérabilités | Via l'application GitHub de SonarQube Cloud (analyse automatique, hors CI) |
| OWASP ASVS | Référentiel d'exigences de sécurité vérifiables | Branché |
| OWASP Threat Dragon | Modélisation des menaces architecturales | Branché |
| ZAP | Analyse dynamique et tests d'intrusion automatisés | Branché |
| Cosign | Signature et vérification des artefacts logiciels | Branché |
| Toxiproxy | Simulation des pannes réseau et de la latence | Branché |

Coût supplémentaire en licences : 0 €. Les coûts d'infrastructure et d'exécution CI/CD ne sont pas inclus.

## Méthodologie 4×4 RSC (Route Security Check)

Chaque route API est classée dès sa conception, notamment dans la spécification OpenAPI.

| Type de route | Description | 4×4 RSC |
|---|---|---|
| Publique | Accessible sans authentification | Non obligatoire |
| Privée | Accessible aux utilisateurs authentifiés | Applicable |
| Restreinte | Accessible selon des rôles ou permissions | Applicable |

### Routes privées et restreintes

Vérifications automatisées avec Bruno :

| Code HTTP | Contrôle |
|---|---|
| 400 | Validation des données |
| 401 | Authentification |
| 403 | Autorisation |
| 404 | Ressource inexistante ou dissimulée |

Les scénarios sont adaptés à chaque route. Les tests vérifient aussi les accès entre utilisateurs, les permissions et les réponses nominales attendues. Le serveur peut renvoyer 404 plutôt que 403 pour dissimuler l'existence d'une ressource protégée.

### Routes publiques

Pas de 4×4 RSC systématique (catalogue de produits, articles de blog, liste de formations, informations publiques d'une entreprise). Elles restent soumises, selon leur fonction, à :

- la validation des données entrantes ;
- l'accessibilité sans authentification, conformément aux spécifications ;
- l'absence d'exposition de données privées ;
- la protection contre les injections ;
- la limitation des requêtes abusives ;
- la gestion des erreurs ;
- la conformité des réponses HTTP.

Une route publique n'est pas une route sans sécurité. Le 4×4 RSC complète ASVS et ZAP, sans les remplacer.

## Cycle de développement

1. **Conception** : ASVS (exigences), Threat Dragon (menaces), classification des routes API.
2. **Analyse statique (SAST)** : SonarQube.
3. **Analyse des dépendances (SCA)** : Dependabot, Trivy.
4. **Tests automatisés** : Vitest, Bruno, Bruno 4×4 RSC, Playwright.
5. **Analyse dynamique (DAST)** : ZAP, à partir de la documentation OpenAPI, scans actifs sur un environnement de staging.
6. **Performance et résilience** : k6 (charge), Toxiproxy (pannes réseau, latence, coupures).
7. **Intégrité des artefacts** : Trivy (images Docker), Cosign (signature et vérification avant déploiement).

## Quality & Security Gate

La CI/CD bloque la fusion ou le déploiement en cas de :

- échec des tests obligatoires ;
- échec des contrôles 4×4 RSC applicables ;
- exposition involontaire d'une route protégée ;
- vulnérabilités au-dessus du seuil accepté ;
- non-respect des exigences de sécurité obligatoires ;
- configuration d'infrastructure non conforme ;
- échec de la vérification d'intégrité des artefacts ;
- seuils de performance ou de résilience non respectés.

**Les agents IA ne désactivent aucun contrôle et ne modifient pas les résultats attendus des tests pour les contourner.** Toute exception est documentée et validée.

## Où c'est branché dans ce repo

| Contrôle | Fichier | Job CI |
|---|---|---|
| Classification des routes | `apps/api/routes.yml` | `rsc` |
| 4×4 RSC (Bruno) | `api-tests/` (généré par `scripts/ci/gen-bruno.py`), `scripts/ci/rsc.sh` | `rsc` |
| ASVS et preuves | `app-manifest/security.md`, `scripts/ci/check-security.mjs` | `securite-conception` |
| Threat Dragon | `docs/security/threat-model.json` | `securite-conception` |
| Trivy (dépendances, IaC, image) | `scripts/ci/trivy.sh`, `.trivyignore` | `trivy`, `image` |
| Dependabot | `.github/dependabot.yml` | GitHub |
| ZAP | `scripts/ci/zap.sh`, `scripts/ci/zap-rules.conf` | `zap` |
| k6 | `scripts/ci/k6-smoke.js` | `performance-resilience` |
| Toxiproxy | `scripts/ci/resilience.sh` | `performance-resilience` |
| SonarQube | application GitHub de SonarQube Cloud (analyse automatique) | contrôle « SonarQube Cloud » de la PR, à exiger dans la protection de branche |
| Cosign | `.github/workflows/securite.yml` | `image` (signe sur la branche par défaut) |
| Gate | job `gate-securite` | à exiger dans la protection de branche (workflow `securite.yml`) |

Tests de sécurité sans exécution complète à ce jour : ZAP, k6, Toxiproxy, Trivy et Cosign ont été écrits mais n'ont tourné que dans la CI.

## Feuille de route d'intégration

- [ ] Consolider SonarQube : vérifier que le projet est analysé et exiger son contrôle (pas de job CI : l'analyse automatique et l'analyse par CI s'excluent).
- [ ] Intégrer OWASP ASVS aux spécifications.
- [ ] Intégrer Threat Dragon à la conception.
- [ ] Standardiser la classification des routes API.
- [ ] Intégrer ZAP au pipeline CI/CD.
- [ ] Intégrer Toxiproxy aux tests de résilience.
- [ ] Intégrer Cosign à la chaîne de déploiement.
- [ ] Centraliser les rapports de tests.
- [ ] Documenter les contrôles et leurs résultats dans VitePress.
- [ ] Configurer le Quality & Security Gate.

## Principes

- Automatiser autant que possible.
- Adapter les contrôles à la nature de chaque route.
- Privilégier les outils gratuits et open source.
- Éviter la redondance entre outils.
- Rendre les résultats exploitables par les agents IA.
- Garantir la reproductibilité.
- Mesurer la couverture réelle des exigences.

La présence d'un outil ne garantit pas la couverture d'un risque OWASP : chaque exigence est associée à un contrôle, un test ou une preuve de conformité.

## Références

[OWASP](https://owasp.org/) · [ASVS](https://owasp.org/www-project-application-security-verification-standard/) · [Threat Dragon](https://owasp.org/www-project-threat-dragon/) · [ZAP](https://www.zaproxy.org/) · [Cosign](https://docs.sigstore.dev/) · [Toxiproxy](https://github.com/Shopify/toxiproxy) · [Trivy](https://trivy.dev/) · [Bruno](https://www.usebruno.com/)
