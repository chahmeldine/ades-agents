---
title: "Comment ça marche"
group: "Commencer ici"
order: 0
---

# Comment ça marche

ADÈS tient en une phrase technique : **une interface Nuxt, un backend FastAPI, des agents orchestrés par LangGraph, et des dossiers sur un disque.**

Cette page explique l'ensemble, de la commande d'installation jusqu'au travail rendu (et validé par toi seulement si tu l'as demandé). Le tableau [en bas de page](#ce-qui-marche-ce-qui-reste) dit ce qui marche déjà et ce qui reste à faire.

## Deux façons de le lancer

C'est le même ADÈS et la même commande. Seule la machine change.

| | Chez toi | Sur un VPS |
|---|---|---|
| Commande | `docker compose up -d` | `docker compose up -d` |
| Adresse | `http://127.0.0.1:3000` | ton domaine, derrière un proxy HTTPS |
| Fichiers et base | sur ton disque | sur le disque du VPS |
| Pour qui | toi | toi et ton équipe |
| Ce que ça coûte | rien | le prix du VPS |

## Les morceaux

```mermaid
flowchart TB
  N["Navigateur"] --> P["La porte<br/>comptes, mots de passe, équipes"]
  P --> A
  subgraph A["Conteneur d'une personne ou d'une équipe (environ 80 Mo)"]
    UI["Interface<br/>Nuxt, en fichiers statiques"]
    API["Backend<br/>FastAPI, Python"]
    G["Agents<br/>LangGraph"]
    DB[("SQLite<br/>missions, versions, facts")]
    F[("Dossiers<br/>un par Space")]
    UI --> API
    API --> G
    API --> DB
    G --> F
    G --> DB
  end
  G -->|"prompts, jamais de secrets"| M["Modèle au choix<br/>abonnement ChatGPT, clé API, Ollama"]
  API --> V["Vault<br/>Infisical Cloud, Infisical chez toi,<br/>ou coffre chiffré local"]
  API -.-> R["Mémoire<br/>Qdrant + Meilisearch"]
```

| Morceau | Technologie | Son rôle |
|---|---|---|
| Interface | Nuxt 3 | Ce que tu vois. Compilée une fois en fichiers statiques, aucun serveur Node à faire tourner pour elle |
| Backend | FastAPI (Python 3.12), `apps/api/` | Toutes les routes, toutes les règles. Il sert aussi l'interface |
| Agents | LangGraph (Python) | L'enchaînement d'une mission : qui travaille, qui vérifie, quand on attend l'humain |
| Données | SQLite + dossiers | Un fichier de base et des dossiers lisibles sans ADÈS |
| Secrets | Infisical, ou coffre chiffré local | Garde les clés. Les agents ne les voient pas |
| Mémoire | Qdrant + Meilisearch | Recherche par le sens et par les mots dans un projet |
| Comptes | Better Auth, dans la porte | Connexion, équipes, un conteneur par personne ou par équipe |

Node reste présent dans l'image pour deux choses seulement : la porte d'entrée, et Codex, le programme d'OpenAI qui fait marcher l'abonnement ChatGPT.

## Un Space, c'est un dossier

Créer un Space ne démarre aucune machine et ne coûte rien. Ça crée un dossier.

```text
/data/projets/
└── Orbite/                    ← un projet
    ├── Cahier des charges/    ← un Space
    │   ├── SPACE.md           ← ce que le Space doit savoir
    │   └── bienvenue.md       ← un artefact
    ├── Identité visuelle/     ← un autre Space
    └── Application mobile/
```

Le type du Space (Coding, Design, Write…) change **l'interface posée dessus** et **les outils donnés aux agents**. Dessous, c'est toujours un dossier.

## Artefacts et facts

- Un **artefact** est un fichier d'un Space, avec en plus un état et un historique. Chaque enregistrement, le tien ou celui d'un agent, fait une **version** qu'on peut restaurer.
- Un artefact est **en cours** (brouillon) ou **stable** (tu l'as validé). Seul un humain le fait passer en stable.
- Un **fact** est une information courte rattachée à un artefact : « le prix est de 9 € », « la cible a 18-30 ans ». Un fact écrit par un humain ne peut pas être écrasé par un agent.
- Un **lien** relie deux artefacts, y compris entre deux Spaces. Il est **vivant** (suit la dernière version stable) ou **figé** (reste sur la version choisie).

## Ce qui se passe quand tu demandes quelque chose

Tu écris à TWO : « crée une page de bienvenue dans le Cahier des charges ».

```mermaid
sequenceDiagram
  participant T as Toi
  participant W as TWO (chef du projet)
  participant H as THREE (chef du Space)
  participant F as FOURTH (exécutant)
  participant D as Dossier du Space
  T->>W: « crée une page de bienvenue »
  W->>H: confie la mission au bon Space
  H->>F: ordre précis + résultat attendu
  F->>D: écrit bienvenue.md (version 1, en cours)
  F->>H: j'ai terminé
  H->>D: relit et vérifie
  alt le travail ne convient pas
    H->>F: recommence, voici pourquoi (2 fois au maximum)
  end
  H->>W: compte rendu
  W->>T: « c'est fait »
  Note over H,T: Par défaut, THREE a vérifié : l'artefact passe stable tout seul.
  Note over H,T: Si tu as demandé à voir avant (ou Space protégé), la mission attend ton clic sur Valider.
  T->>D: « voici ce qui est fait, tout est modifiable »
```

Si une information manque, ou si la vérification refuse deux fois, THREE te pose la question dans sa discussion et la mission attend ta réponse, où qu'elle en soit.

Chaque étape est enregistrée : quel agent, quel modèle, quels outils, combien de tokens. C'est ce que montre l'Historique.

## Pourquoi LangGraph

Une mission est un graphe d'étapes. LangGraph sauvegarde l'état après chacune.

```mermaid
stateDiagram-v2
  [*] --> THREE: mission reçue
  THREE --> FOURTH: ordre
  THREE --> Question: il manque une information
  FOURTH --> Question: il manque une information (via THREE)
  FOURTH --> Verification: travail rendu
  Verification --> FOURTH: refusé (2 essais)
  Verification --> Question: toujours refusé, que changer ?
  Question --> THREE: tu réponds
  Question --> FOURTH: tu réponds
  Verification --> Rapport: accepté
  Rapport --> [*]: stable tout seul
  Rapport --> Attente: tu as demandé à valider, ou Space protégé
  Attente --> [*]: tu cliques sur Valider
```

Ça donne trois choses :

1. **Une mission survit à un redémarrage.** Si le serveur s'arrête au milieu, elle reprend à l'étape où elle en était.
2. **Une mission peut attendre des jours.** « Attendre l'humain » est une étape normale : rien ne tourne et rien n'est dépensé pendant ce temps.
3. **Les règles sont dans le graphe.** Un agent ne peut pas sauter la vérification en le décidant : il n'y a pas de chemin qui la contourne.

## Les modèles

Les agents ne sont liés à aucun fournisseur. On choisit par niveau : un gros modèle pour TWO, un plus léger pour FOURTH.

| Tu as | Tu fais |
|---|---|
| Un abonnement ChatGPT | **Connecter mon abonnement ChatGPT** sur la page `/compte` |
| Une clé d'API | Tu la mets dans le Vault, puis tu choisis le modèle dans le Store |
| Ollama sur ta machine | Rien, ADÈS le trouve |

## Le Vault

| Cas | Où sont les clés |
|---|---|
| Par défaut recommandé | **Centralisateur Infisical** : trois lignes `ACROM_INFISICAL_ADMIN_…` dans `.env`, puis chaque compte reçoit tout seul son coffre isolé. Chaque projet y est un dossier. Brancher son propre compte Infisical reste possible |
| Tu veux tout chez toi | **Infisical auto-hébergé** : `docker compose -f docker-compose.yml -f docker-compose.infisical.yml up -d` |
| Tu n'as rien configuré | **Coffre chiffré local** (AES-256-GCM), un par personne. Ça marche tout de suite |

Dans les trois cas, l'interface est la même et la règle aussi : aucune valeur de clé ne part vers un modèle, vers la base ou vers le navigateur.

## Le Store

Les agents, compétences, modèles et outils à partager ou à installer viendront d'un **service en ligne**, le Store. Ton installation n'en contient que l'interface et les fonctions pour installer. Rien de lourd à héberger.

## Plus tard : bureau et mobile

Le backend ne changera pas. Une app de bureau (Rust, avec Tauri) et une app mobile (Flutter) parleront à la même API.

## Ce qui marche, ce qui reste

État au 17 décembre 2026.

| | État |
|---|---|
| Backend FastAPI, 33 tests automatiques | ✅ |
| Comptes, équipes, droits (lecture seule, peut modifier, ONE) | ✅ essayés en Docker |
| Historique signé du nom de la personne, en équipe | ✅ essayé en Docker |
| Spaces Finance et Legal fermés à TWO | ✅ testé |
| L'interface actuelle branchée dessus, sans changement visuel | ✅ |
| Mission réelle TWO → THREE → FOURTH avec un abonnement ChatGPT | ✅ essayée |
| Validation d'un artefact qui termine la mission, après un redémarrage du serveur | ✅ essayée |
| `docker compose up -d` : compte, connexion, app, fichiers, versions | ✅ essayé |
| Vault en coffre chiffré local | ✅ |
| Un coffre Infisical créé à la création de chaque compte et de chaque équipe, Infisical chez soi | ✅ essayé en Docker |
| La même chose sur Infisical Cloud | 🟡 le code est essayé contre un Infisical local, pas encore contre app.infisical.com |
| Recherche Qdrant + Meilisearch avec ce nouveau backend | 🟡 codée, pas encore essayée de bout en bout |
| Abonnement ChatGPT connecté depuis Docker | 🟡 Codex est dans l'image, la connexion est à essayer avec un compte |
| Conteneur dédié à la demande pour faire tourner le code d'un Space Coding | ⬜ aujourd'hui le code tourne dans le conteneur de la personne |
| Postgres sur VPS | ⬜ aujourd'hui SQLite partout |
| Store en ligne | ⬜ |
| Bureau, mobile | ⬜ |
| Retirer l'ancien backend (`apps/demo/server`) et le squelette NestJS (`apps/backend`) | ⬜ encore dans le dépôt, plus utilisés par Docker |
