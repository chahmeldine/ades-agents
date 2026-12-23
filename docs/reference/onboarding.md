# 🚀 Onboarding — Du besoin au projet structuré

## 🎯 Objectif

Ce document formalise le chaînon manquant identifié dans l'architecture : comment ONE transforme une demande initiale ("je veux créer un web média") en un projet réellement structuré (ontologie, Spaces, Agents, mémoire, infra) — sans jamais violer la communication hiérarchique stricte déjà posée (Agent_Store.md).

---

## 🧑‍💼 ONE reste l'unique interlocuteur pendant tout le cadrage

Tant que le projet n'est pas constitué, **TWO n'est pas encore l'interlocuteur** — même s'il existe déjà techniquement en arrière-plan. Cohérent avec le principe déjà posé : *"quand on accède à un projet, on parle à son agent TWO"* — mais tant que le projet est en phase de brief, on n'y a pas encore "accédé" au sens plein.

```
Toi : "Je veux créer un web média..."
        ↓
ONE reste l'interlocuteur unique — pose les questions de cadrage
   ("Peux-tu me décrire ton projet ? A-t-il un nom ?")
        ↓
ONE crée un Projet brouillon (TWO instancié, mais silencieux —
   reste en retrait pendant cette phase)
```

ONE est structurellement le bon niveau pour porter cette conversation : une demande de création est par nature cross-projets, exactement sa portée définie dans Agent_Store.md.

---

## 🔍 Space Research — temporaire, mais orchestré dans les règles

ONE ne crée jamais de sous-agents directement (ça violerait la communication hiérarchique stricte). Le projet brouillon a déjà son TWO, et c'est **TWO** qui possède le Space Research temporaire — pas ONE.

```
ONE fait descendre la demande de recherche via la hiérarchie :
   TWO (silencieux) → Space Research → THREE Research → FOURTH
        ↓
THREE Research délègue à des FOURTH mono-domaine :
   - agent-fourth-competitor-scan   (domain: reasoning, browser: true)
   - agent-fourth-source-finder       (domain: reasoning, browser: true)
        ↓
Synthèse remonte : FOURTH → THREE → TWO → ONE
        ↓
ONE te présente les résultats et suggestions (toujours lui qui parle)
```

Le résultat de cette recherche suit exactement le mécanisme déjà posé pour les Missions : un `output_schema` (positionnement, concurrents identifiés, recommandations de canaux) produit par les FOURTH, validé, remonté.

---

## 🔄 Mutation : Space Research → Space Brief

Une fois la synthèse validée par toi, le Space Research **ne disparaît pas** — il **mute** en Space Brief, permanent. Même mécanisme que `promoted_to_stable` (Memoire.md), appliqué au Space entier plutôt qu'à un seul nœud : un événement de mission tracé dans l'historique, qui change le statut et le rôle du Space sans rien recréer.

```yaml
history:
  - timestamp: 2026-07-28T16:00:00Z
    event: space_promoted
    from: research
    to: brief
    by: agent-two
```

Le contenu du Space Brief devient la **source de vérité** du projet — la "bible" évoquée plus tôt dans la session — et sert de `required_info` par défaut pour tous les Spaces créés ensuite (nom du projet, positionnement, ton éditorial, contraintes identifiées).

---

## 🤝 Passation : TWO devient l'interlocuteur

À partir de la mutation, la relation s'inverse :

```
Avant la mutation   → ONE parle, TWO est silencieux
Après la mutation   → quand tu entres dans CE projet, TWO devient
                        ton interlocuteur ; ONE redevient l'agent
                        cross-projets qu'on sollicite pour autre chose
```

---

## 🧬 Ontologie du projet — rédigée par TWO, validée par toi

À partir du Brief validé et des données que tu as fournies, TWO rédige l'ontologie du projet dans un fichier YAML (cf. Ontology.md). Un raisonneur vérifie la cohérence du modèle : une proposition contradictoire est écartée, avec l'explication, avant de t'arriver.

```
Brief validé
      ↓
TWO rédige l'ontologie du projet (YAML)
      ↓
Raisonneur : le modèle est-il cohérent ?
      ├── contradiction → proposition écartée, TWO la corrige
      ↓
TWO te présente la proposition (il est ton interlocuteur)
      ↓
Tu valides ou tu corriges — tant qu'elle n'est pas validée, elle n'existe pas
      ↓
TWO crée les Spaces définitifs
```

Créer l'ontologie est une ressource structurelle : validation humaine explicite (cf. classification plus bas). ONE ne rédige ni ne modifie l'ontologie d'un projet.

---

## 🏗️ Scaffolding automatique par Space

Une fois le Brief et l'ontologie validés, TWO crée les Spaces définitifs et chacun scaffold automatiquement selon son métier — pas d'improvisation, chaque Space suit un pattern réutilisable.

```
TWO crée les Spaces : Design, WebFront (Coding), Build, Legal, Marketing

Space Design (THREE)
   → FOURTH génère fonte, logo, palette, charte graphique

Space WebFront/Coding (THREE)
   → FOURTH : crée repo GitHub, génère le code (stack choisie),
              push, connecte à Vercel, déploie
   → FOURTH : provisionne Supabase (auth + DB)

Space Build (THREE)
   → suit l'état réel (Vercel en ligne, Supabase actif)
     via la topologie infra (Space_UX.md)

Space Legal (THREE)
   → FOURTH rédige mentions légales, CGU, avec le nom du média

Space Marketing (THREE)
   → propose la stratégie réseaux sociaux
```

### Pattern de scaffolding réutilisable

Ce n'est pas une suite d'actions ad hoc à chaque projet — c'est un **template de mission** réutilisable, appelable d'un projet à l'autre (ex: `scaffold-webapp-standard`), qui enchaîne toujours les mêmes étapes selon les providers habituels du Vault Global.

---

## 🔐 Vault Global → tokens scopés par projet

Le Vault Global ne contient pas que des accès personnels à réutiliser tels quels — un agent peut **créer de nouveaux tokens scopés** à la volée via l'API/CLI du provider, et les stocker automatiquement dans le Vault Projet.

```
Vault Global (Atta)
  ├── GitHub    (token compte perso)
  ├── GitLab     (token compte perso)
  ├── Vercel      (token compte perso)
  ├── Railway      (token compte perso)
  └── Hostinger     (token compte perso)

Agent THREE Build, lors du scaffolding :
  1. github-cli   : crée un nouveau repo
  2. vercel-cli   : crée un nouveau projet, le connecte au repo
  3. vercel-cli   : configure les variables d'environnement
  4. railway-cli  : provisionne la base si besoin
        ↓
Vault Projet
  ├── référence le Vault Global (tokens réutilisés, pas dupliqués)
  └── + tokens spécifiques créés pour CE projet
      (ex: une clé Vercel scopée uniquement à ce projet)
```

---

## ⚖️ Classification des actions : autonome vs validation humaine

| Action | Classification | Exemple |
|---|---|---|
| Lire/vérifier (statut, quota, config existante) | Agent autonome | Vérifier si un domaine est pris |
| Créer une ressource réversible | Agent autonome, tracé en Mission | Créer un repo, un projet Vercel, une variable d'env |
| Générer un token scopé au projet | Agent autonome (révocable) | Clé API scopée à un seul projet |
| Créer une ressource structurelle | Validation humaine explicite | Nouvelle organisation/compte facturé, ontologie du projet |
| Action légale/administrative | Agent prépare seulement | Dépôt de marque, création de compte réseau social (vérification humaine requise) |

La règle générale : **réversible et scopé au projet = autonome** ; **structurel, financier, ou nécessitant une identité réelle = préparation par l'agent, validation humaine avant exécution**.
