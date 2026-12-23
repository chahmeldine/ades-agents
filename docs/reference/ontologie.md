# Atta — Ontologie, fondation du système

## Objectif

L'ontologie est la fondation d'Atta : c'est la seule couche qui reste stable quand on change de modèle, d'hébergeur ou d'agent.

Un système agnostique n'a pas de modèle privilégié. Ce qui doit rester identique d'un déploiement à l'autre, c'est la description du métier : quelles entités existent, comment elles sont reliées, ce qu'un agent a le droit de faire dessus et sous quelles conditions.

L'ontologie est faite maison, sans dépendance à Palantir. Elle n'est pas stockée en RDF/OWL : sa structure est convertie en OWL uniquement pour vérifier sa cohérence.

---

## Vocabulaire

Trois termes souvent confondus : l'ontologie est le schéma du graphe, le graphe est ce schéma rempli de données, et le modèle sémantique définit comment calculer les mesures.

| Terme | Définition retenue pour Atta | Question à laquelle il répond | Exemple |
| --- | --- | --- | --- |
| Knowledge graph | Entités et relations typées, avec leurs données | Qu'est-ce qui est connecté à quoi ? | Client CL-001 → Commande C-001 → Produit P-001 |
| Ontologie | Le schéma qui gouverne le graphe : types de nœuds, propriétés, relations valides. Choix Atta : on y ajoute états, règles, actions et permissions | Que peut-il exister, et que peut-on faire dessus ? | Une commande « à préparer » peut être expédiée si le stock est disponible, par un logisticien habilité |
| Modèle sémantique | Définitions uniques des mesures : entités, dimensions, formule, périmètre | Comment interpréter et calculer la donnée ? | Marge brute = CA HT − coût des produits vendus |

**Deux précisions sur les définitions.**

- Inclure actions et permissions dans l'ontologie est un choix opérationnel, celui de Palantir ([Ontology](https://www.palantir.com/docs/foundry/ontology/why-ontology)), pas un standard universel. Dans la tradition RDF/OWL, une ontologie est une spécification formelle de classes, propriétés, relations et axiomes, et les éditeurs emploient ces termes de façon incohérente ([Timbr](https://timbr.ai/semantic-layer-vs-ontology-vs-knowledge-graph-vs-context-graph/)). Atta documente donc sa propre définition, celle du tableau ci-dessus.
- Le modèle sémantique au sens BI est un standard concret : dans dbt MetricFlow, on définit une fois en YAML entités, dimensions, mesures et métriques ([dbt](https://docs.getdbt.com/docs/build/about-metricflow)). Il dépend de l'infrastructure de données, l'ontologie non ([Datus](https://datus.ai/blog/semantic-layer-vs-ontology/)).

---

## Couches et ordre de construction

Les agents n'accèdent jamais directement aux données : ils passent par l'ontologie, qui s'appuie sur le graphe et, pour les chiffres, sur le modèle sémantique.

```text
+--------------------------------------------------------------+
|  Agents : n'importe quel modèle                              |
+------------------------------+-------------------------------+
                               |
+------------------------------v-------------------------------+
|  ONTOLOGIE : schéma, états, règles, actions, permissions     |
+--------------+-----------------------------+-----------------+
               |                             |
+--------------v-------------+  +------------v-----------------+
|  Graphe (Memgraph)         |  |  Modèle sémantique           |
|  entités et relations      |  |  définitions des mesures     |
+--------------+-------------+  +------------+-----------------+
               |                             |
+--------------v-----------------------------v-----------------+
|  Données de l'utilisateur : documents, outils, bases         |
+--------------------------------------------------------------+
```

Chaque flèche est un accès : sans passer par l'ontologie, un agent n'atteint ni le graphe ni les données.

Ordre de construction :

1. Graphe et ontologie minimale, en un seul chantier : le graphe suit le schéma.
2. Actions typées, avec la règle « hors ontologie, pas d'action ».
3. Modèle sémantique, quand un dashboard a besoin de chiffres (métriques de fiabilité des agents, valeur marchande du travail).

Cet ordre suit un critère simple : des métriques incohérentes appellent d'abord une couche sémantique, des agents qui déduisent mal ou ne savent pas quoi faire appellent d'abord une ontologie ([Alation](https://www.alation.com/blog/semantic-layer-vs-ontology-vs-enterprise-context-layer/)). Le cas d'Atta est le second.

---

## Règles fondamentales

Cinq règles s'appliquent à tout projet, quel que soit son métier.

1. **Hors ontologie, pas d'action.** Un agent n'agit que sur ce que l'ontologie décrit. Une ontologie incomplète est donc saine : elle borne le périmètre où l'agent a le droit d'agir, et on l'étend au fil des cas légitimes où il est bloqué. Exception : dans un domaine à risque élevé (paiement, santé, juridique), on couvre les règles avant d'ouvrir les actions aux agents.
2. **Le plus restrictif gagne.** Quand plusieurs jeux de règles s'appliquent (ceux du prestataire et ceux de son client, par exemple), l'action passe seulement si tous l'autorisent. Un jeu de règles plus local peut restreindre, jamais élargir.
3. **Héritage par les relations.** Une action sur un Livrable remonte à sa Campagne, puis à son Client, et applique les règles de chaque niveau traversé.
4. **Isolation par ancrage.** Une mission est ancrée sur une entité (le client A) et ne traverse que les entités reliées à elle. Un agent en mission chez A ne voit pas les données de B, même dans le même projet.
5. **Identifiants scopés.** Une action ne peut utiliser que les identifiants autorisés pour son entité d'ancrage : le token du client A n'est pas utilisable sur B. Le Vault reste celui de l'utilisateur d'Atta, séparé de l'ontologie.

Ces règles prolongent une décision déjà prise sur les permissions : un agent agit avec les droits de l'humain qui le commande, jamais avec des droits propres.

---

## Niveau 1 : l'ontologie d'Atta

Le socle est fixe et identique pour tous les projets : huit types, déjà présents dans l'architecture. Son graphe vit dans Memgraph. C'est ce qui rend Atta agnostique.

| Type | Rôle | Propriétés et relations clés |
| --- | --- | --- |
| Project | Cluster isolé de mémoire et de travail | Contient des Spaces ; relié à un autre projet uniquement par Bridge |
| Space | Zone de travail typée d'un projet | Appartient à un Project ; peut être marqué sensible (Finance, Legal, Vault) ; accès par rôle |
| Mission | Unité de travail d'un agent | `parent_mission_id` ; `requested_by` hérité de la mission racine ; `supervised_by` ; statut `awaiting_human` |
| Agent | Exécutant : ONE (cross-projets), TWO-{projet}, THREE-{projet}-{space}, FOURTH | Agit avec les droits de l'humain qui le commande |
| Tool | Capacité déterministe (script, API, MCP, navigation), exposée sur un type d'entité sous forme d'action typée | Distant (référencé) ou natif (stocké et sandboxé) ; action = état requis, règle, permission |
| Skill | Savoir-faire réutilisable d'un agent | Attaché à un Agent |
| Vault | Identifiants externes de l'utilisateur | Référencé par les actions qui en ont besoin, scopé par path |
| Bridge | Lien explicite entre deux projets, consenti par l'utilisateur | Sans transitivité ; le contenu local reste prioritaire |

---

## Niveau 2 : l'ontologie d'un projet

Chaque projet a sa propre ontologie, au-dessus du socle d'Atta. Elle décrit le métier du projet : ses entités, ses relations, ses états, ses règles, ses actions.

Exemple d'une agence prestataire, « X agency » : ses clients sont des entités de son ontologie, pas des projets ni une couche à part. Les règles du client sont des propriétés et des règles attachées à l'entité Client.

| Entité | Exemples de règles attachées |
| --- | --- |
| Agence (le projet) | Qui valide quoi ; règles de facturation ; ton de l'agence |
| Client | Ton de marque ; budget ; interdits ; approbateur ; canaux et outils autorisés |
| Campagne | Reliée à un Client ; hérite de ses règles |
| Livrable | Relié à une Campagne ; publication soumise à l'approbation du client |

Une action sur un Livrable remonte à sa Campagne, puis à son Client, et applique les règles de l'agence plus celles du client. Le plus restrictif gagne.

---

## Création et maintenance de l'ontologie d'un projet

**Création, dans l'ordre :**

1. L'utilisateur décrit son projet à ONE, qui reste son seul interlocuteur pendant le cadrage.
2. ONE crée le projet brouillon et son TWO, silencieux, et lui confie la recherche.
3. La synthèse de la recherche remonte, l'utilisateur la valide, et le Space Research mute en Space Brief. TWO devient l'interlocuteur de l'utilisateur (cf. Onboarding).
4. À partir du Brief validé et des données de l'utilisateur, TWO rédige l'ontologie du projet dans un fichier YAML. Un raisonneur vérifie la cohérence du modèle ; une proposition contradictoire est écartée avec l'explication.
5. TWO présente la proposition à l'utilisateur, qui la valide ou la corrige. Tant qu'elle n'est pas validée, elle n'existe pas.
6. Une fois l'ontologie validée, TWO crée les Spaces définitifs.

**Maintenance :**

- TWO est le seul agent qui écrit dans l'ontologie du projet, après validation humaine.
- THREE remonte à TWO les extensions nécessaires, notamment quand une action est bloquée par « hors ontologie ». FOURTH ne propose rien directement.
- TWO soumet l'extension à l'utilisateur, avec la même vérification de cohérence. Rien n'est écrit sans validation.
- ONE ne rédige ni ne modifie l'ontologie d'un projet.

**Format :**

- Un fichier YAML par projet, versionné, est la source de vérité. Memgraph en contient la copie exécutable, reconstructible à tout moment depuis le fichier.
- Chaque entité et chaque relation porte un identifiant stable.

```yaml
entity: Commande
relations:
  passée_par: Client
  contient: Produit
states: [à_préparer, expédiée]
actions:
  expédier:
    requires_state: à_préparer
    rule: stock_disponible
    permission: logisticien
```

**Vérification.** La structure du fichier est convertie en OWL, et un raisonneur détecte les contradictions du modèle avant toute validation humaine. Ce contrôle porte sur le modèle, pas sur chaque donnée, et ne détecte pas un conflit entre deux règles de permission. La conversion est nécessaire parce que Memgraph est un graphe de propriétés, sans raisonnement OWL standard ([Semantic Units](https://arxiv.org/pdf/2301.01227)).

---

## Actions, permissions et audit

Chaque action est définie par quatre éléments et laisse une trace : c'est ce qui la rend autorisable et vérifiable.

| Élément | Rôle | Exemple simplifié |
| --- | --- | --- |
| État requis | Situation de l'entité dans laquelle l'action est possible | Commande « à préparer » |
| Règle | Condition à vérifier | Stock disponible |
| Action | Ce que l'agent exécute | Expédier |
| Permission | Qui, humain ou agent agissant pour lui, peut l'exécuter | Logisticien habilité |

**Évaluation.** L'action passe seulement si l'état, la règle et la permission sont satisfaits à chaque niveau hérité (agence, client, campagne, livrable). La permission suit l'humain à l'origine de la mission (`requested_by`), et un Space marqué sensible restreint même la lecture.

**Audit.** Chaque exécution enregistre l'humain à l'origine, l'agent, la règle qui a autorisé ou refusé, et la raison. On peut ainsi prouver pourquoi une action a été permise.

---

## Sources

Extraits obtenus par recherche web le 30 septembre 2026 ; les pages n'ont pas été ouvertes en entier.

- [Palantir, Why create an Ontology?](https://www.palantir.com/docs/foundry/ontology/why-ontology)
- [Timbr, Semantic Layer vs Ontology vs Knowledge Graph vs Context Graph](https://timbr.ai/semantic-layer-vs-ontology-vs-knowledge-graph-vs-context-graph/)
- [Alation, Semantic Layer vs Ontology](https://www.alation.com/blog/semantic-layer-vs-ontology-vs-enterprise-context-layer/)
- [DataHub, Ontology vs Semantic Layer](https://datahub.com/blog/ontology-vs-semantic-layer/)
- [Datus, Semantic Layer vs Ontology](https://datus.ai/blog/semantic-layer-vs-ontology/)
- [dbt, About MetricFlow](https://docs.getdbt.com/docs/build/about-metricflow)
- [arXiv, Semantic Units](https://arxiv.org/pdf/2301.01227)
