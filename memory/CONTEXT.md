# État actuel

ACROM porte le nom public ADÈS et reste un OS agentique. La [nomenclature](../Architecture/nomenclature.md) identifie les responsabilités des composants.

17 décembre 2026. Backend : `apps/api` (FastAPI + LangGraph + SQLite). Interface : `apps/demo` (Nuxt, `nuxt generate`). Lancement : `docker compose up -d`.

Ce qui marche et ce qui reste : `Architecture/comment-ca-marche.md`, dernière section.

29 décembre 2026. Application de bureau en Rust (`apps/engine`, `apps/desktop`) : installable, moteur en cours de portage depuis `apps/api` (presque tout est porté ; restent Knowledge, plans de TWO, Lookout, Styx, mise en ligne, synchronisation, images vers Claude Code). Voir `apps/desktop/README.md`.
