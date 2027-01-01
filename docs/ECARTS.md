# Écarts entre la documentation et l'application

Relevé du 1er janvier 2027. La documentation de référence n'est pas modifiée ici.

**Portée du relevé.** Lus en entier : `ACROM_DECISIONS_V1`, `ACROM_V1`, `ACROM_UX_Spec`, `ACROM_HARNAIS_ET_DEMO`, `FONCTIONS_2026-12-29`, `AUDIT_2026-12-23`, `reference/architecture-complete`, `ontologie`, `onboarding`, `vault-et-auth`. Lus en partie : `tool-store`, `creditmodel`, `bridges`, `types-de-space-v1`. Non relus : les documents d'avril 2026, la CI et la sécurité (`SECURITY*.md`, `CI.md`). Le code a été vérifié sur les points listés, pas ligne par ligne.

## Corrigés dans ce passage

| Document | Écart | Correction |
|---|---|---|
| architecture-complete, « Déterminisme aux points critiques » ; HARNAIS §7 | `required_info` n'était injecté nulle part : le champ « Ce dont il a besoin » restait une phrase parmi les consignes | Chaque mission reçoit les facts et fichiers demandés, retrouvés par leur nom (`required.rs`). Introuvable, c'est écrit. Les sources lues vont dans `inputs` : si elles changent, le travail est repris |
| architecture-complete, « required_info évolutif » | Un Space ne pouvait pas déclarer une dépendance découverte en route | Outil `require_info` pour THREE, table `space_needs` |
| `mission-types.yaml` | Fichier copié mais jamais lu | La limite de reprises en vient ; `missions.trigger` et `missions.family` sont remplis ; une mission `done` ne repart plus |
| `six-tools.yaml` | Fichier copié mais jamais lu | Les 5 contrôles « available » enregistrent leur capacité (`reviews.criteria.check_ref`) ; les renvois `{{…}}` des fichiers livrés sont toujours contrôlés |
| UX §9 : anciennes valeurs d'un fact | En base (`fact_history`), jamais affichées | Dans le panneau Facts du fichier, « Anciennes valeurs » avec l'auteur et la date |
| Noms des agents (THREE-<Space>) | Un Space renommé affichait encore le nom de son type | Le titre suit le nom du Space |
| Space Knowledge « type Obsidian » (31 déc.) | Notes sans liens entre elles ; une retouche échappait les `[[liens]]` et effaçait les repères de mise à jour ; crochets affichés | Note « Accueil » qui relie tout et ouvre la documentation publiée ; liens intacts à l'enregistrement, affichés par leur titre, ouverts d'un clic |
| `memory.rs` (commentaire) | Disait la recherche par le sens « non portée » | Corrigé |

## Encore ouverts, à construire

| Document | Manque |
|---|---|
| DECISIONS §5 : RAG Qdrant + Meilisearch dès la V1 | L'application de bureau ne les fournit pas : recherche par mots exacts dans SQLite seulement |
| FONCTIONS §6 : chiffrement de bout en bout et passkey, dès la V1 | Ni l'un ni l'autre : le chiffrement s'arrête chez Cloudflare |
| `mission-types.yaml` | Les statuts et les transitions de l'application restent les siens (pas `created`, `not_started`, `in_review`…) ; pas de contrat figé, de décisions de THREE nommées ni d'approbation par critère. L'en-tête du fichier, qui dit « ÉTAT : branché », en dit plus que l'application |
| Modèle de données (matrice > Space > artefact > fact) | Projets et Spaces sont dans `data/projects.json`, pas dans des tables ; artefacts et facts sont en base |
| HARNAIS : tâches de fond | Automatisations et mises à jour en chaîne ne tournent que pendant qu'ADÈS est ouverte |

## Différences voulues ou à trancher par toi

| Document | Application | Origine |
|---|---|---|
| UX §3 : Documentation, Monitoring, Revue de code | Écrans retirés. La documentation est le Space Knowledge | Ta décision du 1er janvier (voir DECISIONS) |
| UX §13 et §16 : Réglages Équipe, Stockage, Abonnement, Localisation | Retirés | Ils n'enregistraient rien de réel |
| V1 : API NestJS, Agents FastAPI | Moteur Rust | Ta demande du 29 déc. |
| V1 : Spaces Write et Graphic seulement | Dix types | Tes demandes suivantes |
| onboarding : TWO rédige l'ontologie | Pas d'ontologie | DECISIONS : hors V1 |
| Bridges, Tool Store, crédits | Non construits | Hors V1 |

## Vérifié et conforme (corrige un écart annoncé à tort)

- UX §12, vault-et-auth : les trois niveaux du Vault existent ; une clé de Space est rangée sous « projet--space » et seul ce Space s'en sert.

## Non vérifié

- Aucun essai avec un vrai modèle : tout a été essayé avec un modèle factice.
- La reprise en chaîne n'a pas été parcourue à l'écran.
- `tester.cmd` sous Windows.
