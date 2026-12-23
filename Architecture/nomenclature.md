---
title: "Nomenclature des composants"
group: "Commencer ici"
order: 0
---

# Nomenclature des composants

**ADÈS est un OS agentique pour faire travailler des agents IA sur des projets, dans des Spaces et sous validation humaine.** Anciennement ACROM, le projet conserve son moteur d’orchestration multi-agents et son architecture.

| Projet | Responsabilité |
|---|---|
| EnginOps | Philosophie d’ingénierie et d’opérations |
| SPIRALE | Cadre opérationnel en sept étapes |
| ADÈS | OS agentique dont le moteur d’orchestration met en œuvre ces principes |
| DreamOrb | Laboratoire d’expérimentation et d’études de cas |

Le nom de marque est **ADÈS**. Le nom du dépôt est `ades-agents`.

## Carte fonctionnelle

```mermaid
flowchart TD
    ADES["ADÈS"]
    ADES --> STYX["Styx — Communication"]
    ADES --> CHARON["Charon — Distribution des missions"]
    ADES --> CERBERUS["Cerberus — Sécurité"]
    ADES --> MNEMOSYS["Mnemosys — Mémoire et connaissances"]
    ADES --> TARTAROS["Tartaros — Exécution isolée"]
    ADES --> MINOS["Minos — Évaluation et arbitrage"]
    CERBERUS --> ID["Agent Six · Identity"]
    CERBERUS --> ACCESS["Agent Six · Access"]
    CERBERUS --> POLICY["Agent Six · Policy"]
```

Cette carte attribue des noms à des responsabilités existantes ou envisagées. Un composant peut prendre la forme d’un module, d’un adaptateur ou d’un service. Les rôles d’[One, Two, Three, Four, Five et Six](/architecture/les-agents) suivent l’architecture existante.

## Styx — Communication Layer

Styx, du nom du fleuve qui marque la frontière des Enfers, transporte les messages, événements, notifications et références aux artefacts entre agents et Spaces autorisés. Il corrèle les échanges par identifiant de mission et respecte les permissions de projet et de Space appliquées par Cerberus.

### Événements typés (construit)

Transport interne, dans la base (`styx_events`). Un événement porte son type, le Space émetteur, les Spaces destinataires, la mission et des références à des artefacts, jamais leur contenu.

| Type | Émis quand |
|---|---|
| `handoff` | une étape d’un plan reçoit la sortie d’un autre Space |
| `handoff.blocked` | un besoin ne peut pas être fourni |
| `handoff.waiting` | une étape attend qu’un Space se libère |
| `review.verdict` | THREE, SIX et FIVE ont rendu un verdict |
| `artefact.stable` | une version est validée ; les Spaces qui la lient sont prévenus |

Les événements ne se modifient pas et sont numérotés. Cerberus est consulté à l’envoi et à la lecture. La livraison est « au moins une fois » : un consommateur marque ce qu’il a traité, un échec est relivré. THREE les lit avec `space_events`.

Pistes techniques possibles pour un transport externe : NATS ou RabbitMQ.

## Charon — Mission Dispatcher

Charon, nommé d’après le passeur des âmes, distribue les missions aux agents désignés. L’orchestrateur compétent décide du contenu et de l’attribution de la mission. Charon gère sa mise en file, le suivi, les reprises, les délais et les erreurs, puis achemine les résultats à leurs destinataires. Styx assure le transport des communications tout au long de ce cycle.

Pistes techniques possibles pour la distribution : Temporal ou BullMQ.

## Cerberus — Security Layer

Les trois têtes du gardien des Enfers représentent trois Agents Six dédiés à la sécurité. Chacun correspond à un service ou à une capacité spécialisée qui applique un contrôle.

| Capacité | Question évaluée | Exemple d’outil |
|---|---|---|
| Identity | Qui effectue cette opération ? | Keycloak |
| Access | Cette identité peut-elle accéder à la ressource ou utiliser l’outil ? | OpenFGA |
| Policy | Les règles autorisent-elles cette opération dans ces conditions ? | Open Policy Agent |

Les contrôles critiques s’appliquent aux points d’exécution concernés. Une opération soumise à un contrôle requiert une décision affirmative.

## Mnemosys — Knowledge & Memory Engine {#mnemosys-knowledge-memory-engine}

Mnemosys, de Mnémosyne et *System*, nomme la [couche de mémoire existante](/architecture/memoire). Son modèle suit la hiérarchie **Project → Space → Artefact → Fact**.

| Type de mémoire | Contenu |
|---|---|
| Structured Memory | Facts, entités, relations, règles métier et références |
| Semantic Memory | Documents, connaissances indexées et recherche sémantique |
| Episodic Memory | Missions passées, résultats, erreurs et expériences |
| Procedural Memory | Skills, procédures, workflows et bonnes pratiques validées |

L’écriture se fait dans le Space autorisé. La lecture et la réutilisation se font par référence, avec la source, le propriétaire et la version de la connaissance. Une référence peut suivre la version actuelle ou pointer vers une version figée pour rendre une preuve reproductible. Les expériences validées enrichissent la mémoire. Une hypothèse générée par l’IA reste à confirmer avant de devenir un Fact établi. Cerberus applique les permissions, y compris celles héritées.

| Technologie envisagée | Fonction |
|---|---|
| PostgreSQL | Facts, métadonnées, relations et versions |
| pgvector | Recherche sémantique |
| S3 ou MinIO | Stockage d’artefacts volumineux si nécessaire |
| Neo4j, en option | Graphe lorsque la complexité des relations le justifie |

## Tartaros — Execution Sandbox

Tartaros, nommé d’après la région profonde des Enfers, désigne l’environnement d’exécution isolée. Il sépare les contextes, borne les ressources, permissions, délais et accès réseau, exécute les outils autorisés, recueille résultats et journaux, et encadre le nettoyage et la reprise.

Docker, gVisor et Firecracker illustrent différents niveaux d’isolation possibles. L’exécution de code non fiable demande une isolation adaptée au risque de la charge exécutée.

### Terminal du Space Coding (prototype)

Si `ADES_SANDBOX_KEY` est renseignée, chaque commande du terminal tourne dans une sandbox [OpenSandbox](https://github.com/opensandbox-group/OpenSandbox) jetable au lieu de la machine qui fait tourner ADÈS. Sans cette clé, rien ne change. Les agents ne passent pas encore par Tartaros.

| Réglage | Rôle | Défaut |
|---|---|---|
| `ADES_SANDBOX_KEY` | clé du serveur de sandbox ; active Tartaros | vide |
| `ADES_SANDBOX_URL` | adresse du serveur | `127.0.0.1:8080` |
| `ADES_SANDBOX_IMAGE` | image des commandes | `python:3.12-slim-bookworm` |
| `ADES_SANDBOX_ALLOW` | domaines joignables, séparés par des virgules | aucun |
| `ADES_SANDBOX_TIMEOUT` | durée maximale d’une commande, en secondes | `300` |

Serveur : voir `docker/tartaros/sandbox.example.toml`, puis `pip install opensandbox==1.3.1` côté API.

Limites : isolation `runc` (noyau partagé) ; `.git`, `node_modules`, `.venv`, les fichiers `.env` et les clés ne sont ni envoyés ni rapportés ; rien ne persiste hors du Space d’une commande à l’autre ; pas de serveur de développement durable ni d’aperçu ; 50 Mo au plus. Dans l’installation Docker multi-personnes, la clé n’est pas transmise aux conteneurs : le terminal y reste local.

## Minos — Review & Arbitration

Minos, nommé d’après le juge des morts, consolide les preuves et verdicts de **Review** dans SPIRALE. Il compare les observations aux critères de **Prescription**, conserve les rapports et transmet le résultat à l’autorité de validation prévue dans la boucle.

| Verdict | Sens |
|---|---|
| `PASS` | Critère satisfait |
| `FAIL` | Critère échoué |
| `INCONCLUSIVE` | Preuve insuffisante |

Lorsque les responsabilités existantes s’y prêtent, **Éaque** peut nommer l’évaluation déterministe par les tests et **Rhadamanthe** l’évaluation agentique par critères et rubriques. **Minos** garde la consolidation et l’arbitrage. Cette subdivision est optionnelle.

### Contrat de mission (construit)

Quand THREE confie un travail, il peut joindre des critères : `{id, requirement, check?, phase?}`.

| Critère | Qui vérifie | Effet |
|---|---|---|
| avec `check` (`exists`, `json`, `contains`, `absent`, `max_bytes`) | SIX, sans modèle | un échec suffit à refuser |
| sans `check` | FIVE, avec preuve citée | sans preuve : `INCONCLUSIVE` |
| `phase: lookout` | personne avant la mise en service | reste `PENDING` |

Le verdict consolidé et les preuves de chaque tentative sont conservés dans la table `reviews`. La Prescription porte aussi les états et les invariants :

| Champ | Forme | Contrôle |
|---|---|---|
| `state_a` | `{description?, checks?}` | vérifié avant toute production ; faux, le contrat revient à THREE |
| `state_b` | `{description?, checks?}` | vérifié par SIX après production |
| `invariants` | `[{id, requirement, check?}]` | doivent tenir avant et après ; sans `check`, FIVE juge |

Les contrôles d'état et d'invariant sont obligatoirement typés. Les invariants en ont deux de plus : `unchanged` (le fichier ne change pas) et `fact` (`path`, `name` : la valeur, et toute proposition, ne change pas). Pas encore construit : observation des critères `lookout`.

## Lookout — surveillance de la mise en œuvre

Lookout, le L de S.P.I.R.A.L.E, surveille le résultat d’Application, la mise en œuvre, et fait remonter les triggers. Evolution décide de la suite.

Construit : un logiciel publié depuis ADÈS. Les lectures ont lieu tant que le serveur tourne. Chaque fiche fixe une fréquence (cinq minutes par défaut), réglable cible par cible, avec mise en pause : demander à TWO. Un fournisseur qui répond 429 est rappelé après le délai qu’il demande.

| Trigger | Condition |
|---|---|
| panne | deux échecs de suite, hors les dix minutes qui suivent la mise en ligne |
| lenteur | trois réponses de suite au-delà de 3 secondes |

### Référentiel des fournisseurs

`apps/api/acrom/providers.py` : une fiche par fournisseur (ressource, clé du Vault, lecteur). La ressource décide du traitement.

| Fournisseur | Ressource | Triggers |
|---|---|---|
| Contrôle intégré | disponibilité | panne, lenteur |
| Sentry | erreurs | nouvelle erreur, erreur revenue, erreur en hausse, lecture impossible |

**Brancher Sentry** : ranger `SENTRY_AUTH_TOKEN` (droit `event:read`) dans le Vault, puis demander à TWO de surveiller l’organisation et le projet. La première lecture note les erreurs déjà ouvertes sans créer de trigger. Ajouter un fournisseur : une fiche et son lecteur.

### Journal

Chaque relevé est inscrit tel qu’il a eu lieu : date, adresse, code, durée, taille, en-têtes et début de la réponse (16 Ko). Les en-têtes porteurs de secrets sont masqués. Le journal ne se réécrit pas ; il est conservé 30 jours (`ACROM_LOOKOUT_DAYS`).

`GET /api/ui/lookout/log` le filtre par `target`, `source`, `ok`, `status`, `q` (texte), lit la suite avec `after`, et l’exporte avec `format=jsonl`.

Le trigger est publié dans Styx (`lookout.trigger`), annoncé dans la discussion du projet, lisible par TWO, et fermé au retour à la normale. Pas encore construit : erreurs internes du logiciel, campagnes de mailing, vidéos, décision d’Evolution.

## Renommage progressif

La marque évolue dans les références publiques et la documentation. Les responsabilités des agents, les interfaces et les modèles existants servent de référence pour le renommage. Les technologies citées illustrent des options à valider avec les limites de responsabilité avant toute modification architecturale.
