---
name: project-docs
description: >
  Régénère la section "État du projet" du README d'un projet depuis
  app-manifest/ (features.md, pages-web.md, pages-mobile.md, stack.json) —
  pour que la doc ne mente jamais. Invocation à la demande, pas de hook
  automatique. Déclencheurs : "mets à jour la doc du projet", "régénère le
  README", "état du projet".
---

# project-docs

## Principe : README suffit, pas d'outil dédié

Pour un template mono-repo par petit projet, un site de doc (Docusaurus,
Mintlify...) est disproportionné. Ce skill garde le `README.md` du projet
à jour, rien de plus.

## Étapes

1. Lire `app-manifest/features.md`, `app-manifest/pages-web.md`,
   `app-manifest/pages-mobile.md`, `app-manifest/stack.json` (s'ils
   existent).
2. Générer/remplacer une section `## État du projet` dans le `README.md`
   du projet (pas celui de `repo-base` lui-même — celui du projet réel qui
   a été créé à partir de ce template) :
   - Stack (frontend/database, depuis `stack.json`)
   - Liste des features (statut : à faire / en cours / fait, si indiqué
     dans features.md)
   - Liste des pages web/mobile
3. Ne toucher à rien d'autre dans le README (ne pas régénérer les sections
   écrites à la main par l'utilisateur).

## Ce que ce skill ne fait PAS

- Pas de site de documentation séparé : pour ça, voir `skills/doc/SKILL.md`.
- Pas de hook automatique à chaque commit/push — invocation manuelle
  uniquement, quand l'utilisateur le demande.
