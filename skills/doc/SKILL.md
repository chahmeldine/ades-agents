---
name: doc
description: >
  Crée ou met à jour le site de documentation d'un projet (VitePress) :
  présentation, fonctionnalités, changelog, historique des choix, design system,
  architecture, contrat d'API (OpenAPI/Swagger) et tests. Déclencheurs : "fais la
  doc du projet", "crée la documentation", "mets la doc à jour", "documente cette
  fonctionnalité", "/doc", "/doc update".
---

# doc

Monte dans n'importe quel projet le même site de documentation, lisible par
quelqu'un qui découvre le projet, par un développeur et par un agent.

Ce dossier contient tout : `engine/` (le moteur, copié dans le projet),
`templates/` (les modèles de pages), `scripts/init.mjs` (l'installation).
Ci-dessous, `<skill>` = le dossier de ce fichier.

## Quelle situation ?

| Situation | Quoi faire |
|---|---|
| Le projet n'a pas de `.docsite/` | **Créer**, étapes 1 à 7 |
| Il en a un, on demande de documenter ou de mettre à jour le contenu | **Entretenir**, plus bas |
| On demande `/doc update` ou "récupère la dernière version du moteur" | `node <skill>/scripts/init.mjs <projet> --update`, puis build |

## Créer

1. **Installer.** `node <skill>/scripts/init.mjs <projet>`. Aucun fichier
   existant n'est remplacé. Si le projet a déjà une doc (un `docs/`, un autre
   outil), la lire et s'en servir comme source ; ne rien supprimer sans demander.
2. **Lire le projet avant d'écrire.** README, AGENTS.md, journal de décisions,
   `git log`, routes, schéma de base, pages, tests, config de déploiement.
3. **Configurer** `docs.config.json` (voir plus bas).
4. **Générer ce qui peut l'être** : schéma de données et OpenAPI (voir plus bas).
5. **Écrire les pages** à la place de chaque « À REMPLIR », selon les règles de
   rédaction. Supprimer les pages sans objet (pas de design system = pas de
   dossier `Design/`) : une rubrique sans page disparaît du menu.
6. **Vérifier.**
   ```sh
   node .docsite/scripts/docs.mjs build
   ```
   Le build doit passer, il ne doit rester aucun « À REMPLIR », et il faut
   regarder le rendu (`.docsite/.build/dist`) : schémas dessinés, page Design,
   page API. Un build vert ne dit pas que les schémas s'affichent.
7. **Mettre en ligne, seulement si c'est demandé.** Poser d'abord la question
   **« publique ou privée ? »** : la doc décrit l'API, le schéma de données et
   les points faibles du projet.

## docs.config.json

```jsonc
{
  "name": "MonProjet",
  "description": "Ce que ça fait, pour qui.",
  "lang": "fr-FR",
  "siteUrl": "https://monprojet-doc.vercel.app",   // facultatif
  "base": "/",
  "brand": {
    "color": "#FFA800",            // accent en thème sombre
    "colorLight": "#B87900",       // accent en thème clair (assez contrasté)
    "background": "#0B0B0B",       // fond du thème sombre, facultatif
    "surface": "#141210",          // menu latéral et panneaux, facultatif
    "appearance": "dark",          // ou "light"
    "logo": "web/public/logo.svg", // chemins dans le projet, facultatifs
    "icon": "web/public/favicon.svg",
    "fontsUrl": "https://fonts.googleapis.com/css2?family=Inter&display=swap"
  },
  "tokens": "app-manifest/design-tokens.json",     // alimente <DesignSystem />
  "schema": {
    "module": "backend/build/db/schema.js",        // schéma Drizzle compilé
    "groups": { "Comptes": ["users", "sessions"] },
    "descriptions": { "users": "Une ligne par personne inscrite." }
  },
  "api": {
    "command": ["node", "backend/build/index.js"],
    "env": { "DATABASE_URL": "postgres://doc:doc@127.0.0.1:1/doc" },
    "port": 4599,
    "path": "/openapi.json",
    "server": "https://monprojet.com/api",
    "description": "Ce qu'est cette API, comment on s'authentifie.",
    "tags": [["^/auth", "Connexion", "Se connecter"], [".", "Autres", ""]]
  }
}
```

Logo, couleurs et polices se lisent dans le projet (tokens, CSS, `public/`).
Ne pas les inventer.

## Ce qui est généré

- **Schéma de données** (Drizzle + PostgreSQL) : compiler le backend, puis
  `node .docsite/scripts/schema.mjs`. Écrit `Architecture/schema-de-donnees.md`
  et `.json`.
- **Contrat d'API** : compiler le backend, puis `node .docsite/scripts/openapi.mjs`.
  Écrit `Architecture/api-spec/openapi.json` ; la rubrique API apparaît dès que
  ce fichier existe. Le backend est démarré quelques secondes avec **uniquement**
  les variables de `api.env` : n'y mettre que des valeurs factices, jamais un
  secret ni l'adresse d'une vraie base (le fichier est versionné). Vérifier aussi
  que le backend ne charge pas de lui-même un `.env` de production.
- **Autre stack** (Supabase, Prisma, Next...) : produire les mêmes fichiers aux
  mêmes emplacements avec l'outil du projet. Le site ne regarde que les fichiers.
  Si le projet n'a ni base ni API, ne rien générer.

## Structure

| Menu | Fichier | Ce qu'on y trouve |
|---|---|---|
| Présentation | `Spec.md` | c'est quoi, le problème, l'objectif, les fonctions et leur raison d'être |
| Produit | `Produit/Fonctionnalites.md` | par fonctionnalité : à quoi ça sert, pourquoi, comment on vérifie |
| Changelog | `Produit/Changelog.md` | ce qui a changé, en mots d'utilisateur |
| Historique | `Produit/Historique.md` | les choix, leurs raisons, ce qui a été écarté |
| Design | `Design/Design.system.md` | logo, couleurs, typo, composants, dessinés |
| Architecture | `Architecture/*.md` | schéma de données d'abord, puis une page par morceau |
| API | `Architecture/api-spec/openapi.json` | le Swagger |
| Tests | `Architecture/tests.md` | ce qui est testé, comment, et ce qui ne l'est pas |

Le menu latéral vient du frontmatter `group` et `order` de chaque page.

## Règles de rédaction

- Écrire pour quelqu'un d'intelligent qui ne connaît pas le projet. Phrases
  courtes, un terme technique est expliqué la première fois.
- Le **pourquoi** avant le comment.
- Un schéma mermaid dès qu'il y a un parcours, des étapes ou des morceaux qui se
  parlent. Des tableaux pour les listes à plusieurs dimensions.
- **Ne rien inventer.** Une raison qui n'est ni dans le dépôt ni donnée par
  l'utilisateur ne s'écrit pas comme un fait : la demander, ou la signaler à la
  relecture. Une fonctionnalité non testée est dite non testée.
- Jamais de secret, d'identifiant, de donnée personnelle ni de procédure interne
  sensible dans une page.

## Entretenir

| Ce qui vient d'arriver | Ce qu'on met à jour |
|---|---|
| Nouvelle fonctionnalité | sa fiche dans Fonctionnalités + une ligne au Changelog |
| Choix structurant, piste abandonnée | Historique |
| Table ou colonne modifiée | `node .docsite/scripts/schema.mjs` |
| Route ajoutée ou modifiée | `node .docsite/scripts/openapi.mjs` |
| Nouveau test, nouvelle suite | Tests |
| Nouveau service, nouvel hébergeur | la page Architecture concernée |

## Déploiement sur Vercel

Un projet Vercel à part, branché sur le même dépôt Git, avec :

- Root Directory : la racine du dépôt
- Framework : Other
- Install Command : `cd .docsite && npm install`
- Build Command : `node .docsite/scripts/docs.mjs build`
- Output Directory : `.docsite/.build/dist`

Ces réglages se mettent sur le projet Vercel. **Ne pas ajouter de `vercel.json`
à la racine** si le dépôt héberge aussi l'application : il s'appliquerait aussi
à elle et casserait son build. Après le déploiement, ouvrir les vraies URL.
