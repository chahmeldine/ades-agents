# ADÈS — décisions V1 (réponses aux contradictions entre docs)

Réponses de Alex aux questions posées par Claude Code (10 déc. 2026). Ce document **tranche** les points ci-dessous ; il prévaut sur `CLAUDE.md` et sur les docs de référence. Les points marqués *défaut V1* ne sont pas des décisions de fond : valeurs minimales pour pouvoir construire, à réviser.

## Contradictions

1. **Onboarding réduit en V1 — oui, mais le Brief reste.**
   Parcours V1 : l'utilisateur parle à **ONE** (questions de cadrage, fichiers joints possibles) → **« Générer le projet »** → TWO est créé (silencieux) et crée les Spaces → le projet s'ouvre sur le **Brief**.
   - **Space Research : hors V1.** ONE fait lui-même le cadrage.
   - **Ontologie : hors V1.**
   - **Brief : DANS la V1.** C'est la synthèse du projet et la source de vérité lue par les agents (objectifs, structure, infos de l'entreprise, légal, accès). Il est dans l'interface (5 onglets, modifiable à la main). Le Brief remplace l'ontologie en V1 : les contraintes structurelles et légales y sont écrites en clair.
   - Import d'un projet existant : même parcours, ONE part d'un scan du dossier au lieu d'un message (voir `ACROM_HARNAIS_ET_DEMO.md` §3).
2. **Bridges : hors V1.** On suit `ACROM_V1.md`. Supprimer de `CLAUDE.md` la mention « internes en V1 mémoire ». La rubrique **« Liens »** du prototype n'est **pas** un Bridge : c'est une liste d'URL (site, code, maquettes, outils) que les agents peuvent consulter.
3. **Anciens termes à ignorer** : confirmé (Next.js, Recharts, MinIO, Supabase, Vollen / Atta, couleurs teal / amber / rose). Précision : **Next.js est la stack du projet Orbite de démo**, pas celle d'ADÈS.
4. **Navigation d'un Space** : la spec UX prévaut (explorateur, centre, chat), complétée par le §16 (zone de widgets déplaçables, outil Zone / Élément dans le chat, liste de conversations). L'ancien modèle à onglets Chat / Canvas / Missions / Stats / Vault est abandonné.
5. **`en-cours` / `stable` : un statut en base.** Pas de dossiers `en-cours/` et `stable/`, pas de `worklog.md` en V1. L'historique des modifications est une table. Postgres en V1 officielle (SQLite dans la tranche démo, même schéma). Le **RAG (Qdrant + Meilisearch, texte et images) est dans la V1 et dans la tranche démo** (chaque Space est un harnais qui doit retrouver ses contenus, ex. charte graphique) ; seul **Memgraph** (graphe) vient après.

## Boucle de vérification (décidé le 10 déc.)

Toute mission a un exécutant et un vérificateur distincts : le FOURTH produit, **THREE vérifie et met la mission à jour** ; TWO vérifie la livraison avant de rapporter à l'humain. L'humain ne parle **jamais** à un FOURTH (TWO, ou THREE dans un Space ; ONE pour construire / vue d'ensemble). Détail et statuts : `ACROM_HARNAIS_ET_DEMO.md` §2 bis. Cette règle précise « Validation » de `CLAUDE.md` : la promotion en `stable` exige une vérification par un agent distinct du producteur (THREE, éventuellement via un FOURTH validateur), puis la validation humaine.

## Documentation, Monitoring, Revue de code (décidé le 1er janv. 2027)

- **La documentation d'un projet, c'est son Space Knowledge** : des notes Markdown reliées par des liens `[[titre]]`, comme Obsidian, publiables. Il n'y a pas de page « Documentation » à part dans le menu du projet.
- **Monitoring et Revue de code : plus tard**, dans un Space de type Coding. Retirés pour le moment. Remplace les §3 de la spec UX sur ces deux pages.

## Points ouverts, avec défaut V1

- **Qui crée une mission, à quel niveau** *(défaut V1)* : une mission ne descend que d'**un niveau** (ONE → TWO → THREE → FOURTH), jamais de saut. L'humain crée une mission en parlant à l'agent avec lequel il est en conversation (le plus souvent TWO ou THREE). Un Space ne crée jamais de mission vers un autre Space : il remonte à son THREE, puis TWO, qui délègue.
- **Échec définitif d'une sous-mission obligatoire** *(défaut V1)* : une nouvelle tentative, puis la mission parent passe en `bloqué` et remonte à l'humain avec la cause. Pas de contournement automatique.
- **Profondeur des missions** *(défaut V1)* : bornée par la hiérarchie (4 niveaux). Pas de sous-mission récursive au sein d'un même niveau.
- **Fraîcheur d'un bridge** : sans objet tant que les Bridges sont hors V1 (non décidé).

## Prochaine tranche (V1 officielle)

1. Missions en base (schéma de `architecture-complete.md`) et chaîne ONE → TWO → THREE → FOURTH.
2. Passerelle **LiteLLM**, un modèle par défaut par niveau (ONE MAX, TWO XL, THREE L, FOURTH M/S), **sans Store**.
3. Brief généré et éditable ; Spaces Write et Graphic.
4. Sauter : Space Research, ontologie, Bridges, Stores, crédits.

La tranche démo du 10 décembre précède et ne remplace pas cette tranche : son moteur d'agent (Claude Agent SDK) est un **adaptateur** de l'interface `Harness` ; l'adaptateur LiteLLM / CrewAI vient ensuite.
