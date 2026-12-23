---
name: security-tests
description: >
  Met en place, dans un projet, la vérification de sécurité fondée sur l'OWASP Top 10:2025 :
  classification des routes API, exigences ASVS vérifiables, modèle de menaces, et branchement
  dans la CI (4×4 RSC, Trivy, ZAP, k6, Toxiproxy, Cosign, Dependabot ; SonarQube via son application GitHub). Déclencheurs :
  "sécurité", "OWASP", "ASVS", "4x4 RSC", "classer les routes", "modèle de menaces", "gate de sécurité".
---

# Skill : security-tests

Référence : `docs/SECURITY-TESTING.md`. Ce skill applique la méthode à un projet précis.

## Quand
- Dès la conception, juste après `app-spec` (les routes et les rôles sont connus).
- À chaque nouvelle route ou nouveau rôle : la classification et les exigences se mettent à jour dans la foulée.

## Sorties
1. `app-manifest/security.md` — niveau ASVS visé + une exigence par ligne (contrôle et preuve). Gabarit : `templates/security.template.md`.
2. `<app api>/routes.yml` — chaque route classée publique, privée ou restreinte. Gabarit : `templates/routes.template.yml`.
3. `docs/security/threat-model.json` — modèle STRIDE (OWASP Threat Dragon). Gabarit : `templates/threat-model.template.json`.

## Procédure
1. Choisir le niveau ASVS (L1 par défaut ; L2 si le projet manipule des données sensibles).
2. Pour chaque route du contrat OpenAPI, la classer. Une route restreinte dit pourquoi (rôle, geste réservé).
3. Pour chaque exigence, écrire le contrôle ET la preuve : un fichier qui existe, ou `fichier::nom_du_test`.
   Une exigence sans preuve n'existe pas : `scripts/ci/check-security.mjs` fait échouer la CI.
4. Écrire le modèle de menaces : acteurs, processus, stockages, menaces STRIDE avec leur mesure.
   Une menace `Open` de gravité High ou Critical bloque la CI.
5. Générer et jouer la collection 4×4 RSC : `scripts/ci/gen-bruno.py` puis `scripts/ci/rsc.sh`.
6. Vérifier que la CI complète est verte (job `gate-securite`).

## Règles
- Ne jamais désactiver un contrôle, ni changer le résultat attendu d'un test pour le faire passer.
- Une exception est écrite (raison, échéance, validation) dans `.trivyignore` ou `scripts/ci/zap-rules.conf`.
- Un test de contrôle qui ne peut pas échouer n'en est pas un : vérifier au moins une fois qu'il casse quand la protection est retirée.
