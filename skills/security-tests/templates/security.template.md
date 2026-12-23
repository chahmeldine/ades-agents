# Sécurité — exigences vérifiables

Niveau ASVS : L1

> Chaque exigence a un contrôle et une preuve : un fichier qui existe, ou `fichier::nom_du_test` quand la preuve est un test précis.
> `scripts/ci/check-security.mjs` échoue si une preuve manque ou ne contient pas le test cité.
> Les identifiants SEC-xx sont ceux du projet ; à rattacher aux identifiants de la version d'OWASP ASVS retenue (le niveau est ci-dessus).
> Les routes sont classées (publique, privée, restreinte) dans `apps/api/routes.yml`.

| Exigence | Chapitre ASVS | Contrôle | Preuve |
|---|---|---|---|
| SEC-01 L'accès est contrôlé côté serveur, route par route | Contrôle d'accès | 4×4 RSC (Bruno) : sans la porte, 403 | api-tests/restreinte/post-api-ui-term/1-sans-la-porte.bru |
| SEC-02 Le serveur refuse un accès sans le secret de la porte | Contrôle d'accès | Test d'intégration | apps/api/tests/test_api.py::test_porte_fermee_sans_le_secret |
| SEC-03 Origine et hôte étrangers refusés | Configuration | Test d'intégration | apps/api/tests/test_api.py::test_origine_et_hote_etrangers_refuses |
| SEC-04 Un geste sensible n'est accepté que depuis l'interface | Contrôle d'accès | Test d'intégration et 4×4 RSC | apps/api/tests/test_api.py::test_terminal_reserve_a_la_page |
| SEC-05 Aucun chemin ne sort du Space | Validation des entrées | Test d'intégration paramétré | apps/api/tests/test_api.py::test_chemins_hors_du_space_refuses |
| SEC-06 Les entrées invalides renvoient 400 | Validation des entrées | 4×4 RSC (Bruno) : données invalides | api-tests/privee/post-api-ui-chat/2-donnees-invalides.bru |
| SEC-07 Une ressource inexistante renvoie 404 | Gestion des erreurs | 4×4 RSC (Bruno) | api-tests/privee/get-api-ui-raw/3-ressource-inexistante.bru |
| SEC-08 Un fichier importé ne s'exécute jamais dans l'application | Contenu actif | Test d'intégration | apps/api/tests/test_api.py::test_apercu_en_bac_a_sable |
| SEC-09 Le coffre ne rend que des noms, jamais des valeurs | Secrets | Test d'intégration | apps/api/tests/test_api.py::test_vault_ne_rend_que_les_noms |
| SEC-10 Les dépendances vulnérables sont détectées et mises à jour | Chaîne d'approvisionnement | Dependabot et Trivy | .github/dependabot.yml |
| SEC-11 Les images sont analysées puis signées avant diffusion | Intégrité | Trivy et Cosign | .github/workflows/securite.yml |
| SEC-12 L'API reste saine quand le réseau se dégrade | Gestion des erreurs | Toxiproxy | scripts/ci/resilience.sh |
| SEC-13 L'API tient la charge dans les seuils fixés | Disponibilité | k6 | scripts/ci/k6-smoke.js |
| SEC-14 L'application en marche passe l'analyse dynamique | Configuration | ZAP | scripts/ci/zap.sh |
| SEC-15 Les menaces connues ont une réponse ou une exception justifiée | Conception | Threat Dragon | docs/security/threat-model.json |
