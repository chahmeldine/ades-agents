# ADÈS — harnais emboîtés et tranche démo (10 déc. 2026)

Décisions exprimées par Alex le 10 décembre. Elles complètent `ACROM_V1.md` ; en cas de conflit sur le **fonctionnement des agents**, ce document prévaut.

## 1. ADÈS = une couche qui emboîte des harnais

Un **harnais** = un moteur d'agent (Claude Code, Claude Agent SDK, CrewAI…) + son contexte + ses outils + ses droits + sa mémoire. ADÈS ne réinvente pas l'agent : il **crée, configure et relie** des harnais, et branche dessus les outils que l'utilisateur possède déjà (Store, Vault, MCP, CLI).

```
ONE   harnais global : le « président du groupe » (image : Alphabet)
 └─ TWO-<Projet>   harnais projet : le « CEO » de la société (DeepMind, Google…)
     └─ THREE-<Space>   sous-harnais : le chef d'un Space
         └─ FOURTH-<Rôle>   agents du Space (relecteur…)
```

- Le contexte et les droits **descendent** ; ils ne peuvent que **se réduire**.
- La communication est **hiérarchique, par missions** : un harnais n'en appelle jamais un autre directement. Il crée une mission enfant (`parent_mission_id`) et reçoit un résultat. Un Space ne parle pas à un autre Space : il rend un artefact à TWO, qui le confie au Space suivant.
- Chaque harnais est un moteur interchangeable : le Claude Agent SDK est le **premier adaptateur** (interface `Harness`), pas un choix définitif. ADÈS reste agnostique au modèle.

## 2. Rôles précis

| Agent | Rôle | Agit ? |
|---|---|---|
| ONE | Aide à **construire ou importer** un projet, pose les questions de cadrage, rédige le Brief, crée TWO. Donne la vue d'ensemble entre projets et des conseils (lecture seule). | **Non.** Il n'exécute rien. |
| TWO | CEO d'**un** projet, spécialisé sur lui (Brief, accès, état). Fait le bilan, observe (stats, réseaux, site), détecte les manques, **délègue** aux Spaces, valide avec l'humain, rapporte. Tous les TWO ne se valent pas : chacun est spécialisé sur son projet. | Oui, par délégation. |
| THREE | Chef d'un Space. Dirige le travail, délègue aux FOURTH. | Oui, dans son Space. |
| FOURTH | Producteurs et relecteurs d'un Space. | Oui. |

Exemple de flux : TWO constate qu'il manque les CGV → mission au Space Légal (rédaction, artefact) → validation humaine → mission au Space Coding (intégration, branche, déploiement) → TWO rapporte.

## 2 bis. La boucle de vérification et les interlocuteurs

**Chaque mission a un exécutant et un vérificateur distincts.** Personne ne valide son propre travail.

```
FOURTH  produit
   ↓  soumet
THREE   vérifie (lui-même, ou via un FOURTH validateur / un Worker déterministe qu'il commande)
   ├─ non conforme → retour au FOURTH avec le motif (max 2 reprises, puis mission « bloquée » → humain)
   └─ conforme     → THREE met à jour la mission, le worklog, et décide du passage en stable
        ↓  rend compte
TWO     vérifie que la livraison répond à la demande, puis rapporte à l'humain
```

- **Celui qui rend compte d'une mission issue d'un Space est le THREE de ce Space.** Il met la mission à jour. Un FOURTH ne clôt jamais sa propre mission.
- **À qui l'humain parle :** TWO (projet) ou THREE (une fois dans le Space). **Jamais un FOURTH.** ONE pour construire un projet ou avoir la vue d'ensemble.
- **Qui voit quoi :** ONE voit tout le compte ; TWO voit tout son projet ; THREE voit son Space ; FOURTH voit sa tâche.
- Statuts d'une mission : `todo → doing → to_verify → (rejected → doing) | verified → to_validate (humain, si action irréversible) → done`, plus `blocked`.
- Chaque passage est une ligne de l'historique de la mission (`submitted_for_verification`, `verification_failed` + motif, `retry`, `verification_passed`, `done`), visible dans le panneau de détail de l'Historique : exécuté par, vérifié par, nombre de reprises.
- Le pattern producteur / validateur de `reference/architecture-complete.md` (FOURTH validateur distinct) reste valable **à l'intérieur de la boucle** : THREE peut déléguer la vérification, mais c'est lui qui signe.

## 3. Import d'un projet existant (par ONE)

1. L'utilisateur désigne un dossier local. Le projet reste en place.
2. **Scan déterministe** (sans IA) : stack (`package.json`, config), git (remote, branche, derniers commits), fichiers de design (`.xd`, `.fig`, `.psd`, images, SVG), noms des clés `.env` (jamais les valeurs), README et docs, liens Vercel / Railway.
3. **ONE** pose 3 à 6 questions, rédige le Brief, propose les Spaces (Coding sur le dépôt, Légal, Graphic si des designs existent). L'utilisateur valide (même écran que le brouillon de nouveau projet).
4. Création du projet, des Spaces et de **TWO-<Projet>** (contexte = Brief). Les clés `.env` sont rangées dans le Vault à la portée choisie ; **le serveur** lit le fichier et pousse les valeurs, l'IA ne voit que les noms.
5. « Import du projet » devient la première mission de l'Historique.

Un fichier `.xd` est une archive ZIP : vérifier si elle contient des aperçus PNG par planche ; sinon exporter en PNG/SVG.

## 4. Vault : Infisical et trois portées

Infisical auto-hébergé en mode headless, interface ADÈS par-dessus. Portées :

- **Global** : accès utilisables par tous les projets (ex. jeton de déploiement).
- **Compte fournisseur** : un dossier par compte quand il y en a plusieurs (plusieurs Neon, Supabase, Cloudflare…).
- **Projet** : secrets propres au projet (ex. R2 de Orbite, secret Neon du projet).
- (Niveau **Space** conservé : voir `ACROM_UX_Spec.md` §12.)

Un projet **référence** des accès globaux / de compte et **possède** ses secrets. Arborescence Infisical : `/global`, `/accounts/<fournisseur>/<compte>`, `/projects/<id>`.

Règles : l'agent a un droit d'**usage**, jamais de lecture. Outil unique `run_with_secrets({command, keys[]})` : le serveur vérifie les droits, injecte les secrets dans le processus fils seulement, **masque** les valeurs dans la sortie, journalise (agent, mission, clés, commande). Hooks de refus sur `.env*`, `~/.ssh`, `printenv`. Modification / suppression : TWO et ONE uniquement.

## 5. Tranche démo (10 déc., 19 h)

Tranche verticale **réelle**, sur le projet **Orbite** (front Next.js sur Vercel, back sur Railway, code en local), hors périmètre de la V1 officielle (Write + Graphic). Elle sert à prouver l'idée des harnais emboîtés ; elle n'élargit pas la V1.

Scénario : import par ONE → bilan de TWO → constat « pas de CGV » → Space Légal (artefact) → **validation humaine** → Space Coding (branche git, page, déploiement preview via le Vault) → Historique avec arbre de missions, coût et valeur TJM.

Exception assumée à la stack décidée, **pour cette tranche seulement** : Nuxt + Nitro + SQLite à la place de NestJS + FastAPI + Neon, derrière des interfaces (`Harness`, `VaultProvider`, `MissionStore`, `ArtifactStore`, `ProjectScanner`) pour migrer ensuite sans réécrire. Le plan détaillé est dans `PROMPT_DEMO_19H.md`.

## 6. Réel ou décor dans cette tranche

Réel : import, scan, Brief, TWO, délégation, missions, Vault Infisical, Space Coding, Space Légal, validation, Historique.
Décor (données factices de la maquette) : droits, classes, équipe, Store, Monitoring, Stockage multi-fournisseurs, autres Spaces.

## 7. Mémoire et RAG (dans la tranche, pas après)

Chaque Space est un harnais, et certains ne vivent que de ce qu'ils retrouvent : le Space Design / Graphic doit retrouver la charte, les logos, les palettes, les références ; Write retrouve ses documents ; Légal ses textes et sources. **Le RAG est donc livré dès cette tranche**, pour tous les Spaces, texte et images.

Principes (`reference/architecture-complete.md`) : la mémoire calque la hiérarchie (ONE cross-projets, TWO projet, THREE Space, FOURTH tâche) ; chaque niveau écrit à son niveau, **FOURTH n'écrit pas** (il remonte à THREE) ; `en-cours` / `stable` pèsent différemment ; déterminisme aux points critiques (`required_info`), découverte probabiliste (RAG) ailleurs.

**Briques** (celles décidées, derrière une interface `MemoryStore { ingest(node), search(scope, query, k), contextPack(agent, mission) }`) :
- **Qdrant** : recherche par le sens. Texte (embeddings via LiteLLM, modèle d'embedding configurable) **et images** (embedding multimodal local de type CLIP/SigLIP, sans appel externe).
- **Meilisearch** : recherche par mot exact (noms, références, couleurs hexa, mentions légales).
- **Tables SQL** (Postgres, SQLite pour la démo) : nœuds, statut, liens, portée, missions d'origine.
- **Memgraph** reste *après* : c'est du graphe, pas du RAG. En attendant, la portée et les relations sont des filtres sur métadonnées + une table de liens.

**Ingestion** (déclenchée quand un artefact est écrit ou promu) : découpage par section ; images décrites par un modèle de vision à l'ingestion (légende + couleurs dominantes + texte lu) **et** embarquées en vecteur image ; métadonnées `{projet, space, statut en-cours|stable, artefact, mission, type, date}` ; le contenu `stable` pèse plus au classement.

**Récupération (Context Pack)**, construit par le serveur avant chaque exécution et disponible aussi comme outil `recall(question)` :
1. filtre de portée **avant** toute recherche (jamais après) : ONE tout le compte, TWO son projet, THREE son Space (+ lecture projet), FOURTH sa tâche ;
2. recherche parallèle Qdrant (texte + image) et Meilisearch dans ce périmètre ;
3. fusion RRF, puis pondération (stable, fraîcheur, importance) ;
4. slots **garantis** pour les `required_info` (ex. le Space Coding reçoit toujours le logo, la palette et la charte du Space Design) ;
5. 5 à 10 éléments ; les images sont passées au modèle comme images, pas comme texte.

**Le code n'est pas indexé** : les harnais de code cherchent déjà dans les fichiers. Pour un Space Coding, la mémoire retient décisions, conventions et faits validés.

**Import** : les faits issus du scan entrent en `en-cours` ; ils passent `stable` à la validation du Brief. Les designs importés (planches XD exportées, logos) sont ingérés dans le Space Graphic.
