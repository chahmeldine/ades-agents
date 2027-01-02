# État actuel

ACROM porte le nom public ADES SYSTEM et reste un OS agentique. La [nomenclature](../Architecture/nomenclature.md) identifie les responsabilités des composants.

17 décembre 2026. Backend : `apps/api` (FastAPI + LangGraph + SQLite). Interface : `apps/demo` (Nuxt, `nuxt generate`). Lancement : `docker compose up -d`.

Ce qui marche et ce qui reste : `Architecture/comment-ca-marche.md`, dernière section.

29 décembre 2026. Application de bureau en Rust (`apps/engine`, `apps/desktop`) : installable, moteur en cours de portage depuis `apps/api` (presque tout est porté ; restent Lookout, synchronisation, images vers Claude Code). Voir `apps/desktop/README.md`.

2 janvier 2027. Version 0.6.0. Le moteur Rust (`apps/engine`) et son interface (`apps/demo`) sont la version de référence ; `apps/site` est le site de présentation. Résumé complet : `docs/RESUME.md`.
