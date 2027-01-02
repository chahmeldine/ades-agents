# Reprise (2 janv. 2027)

## 2 janv. 2027 : clients, factures, devis (0.6.4)

- Fait : fiches des choses réelles (`apps/engine/src/records.rs`), client reconnu sans doublon, document émis figé, ONE lit par identifiant, fiches visibles dans l'onglet Facts. Règles et ordre : `docs/SYSTEME.md`.
- Vérifié : tests du moteur et de l'interface, essai à l'écran sur Luciole (facture, client proposé puis confirmé). Ni vrai modèle, ni vrai envoi de mail.
- La 0.6.3 n'a pas été publiée : GitHub n'avait pas de machine Mac Apple Silicon. La 0.6.4 la contient.
- Reste : étape 2 de `docs/SYSTEME.md`, puis portage dans `apps/api`.

## 2 janv. 2027 : facts automatiques (0.6.3)

- Fait : fiches JSON cachées, lecture par identifiant, report d'une valeur sans token, doc des facts et d'Orphée. Version 0.6.2 publiée, téléchargeable depuis le site.
- Vérifié : tests du moteur et de l'interface. Aucun essai avec un vrai modèle.
- Reste : porter les facts automatiques dans `apps/api`.

## 2 janv. 2027 : interface en anglais et nouvelles captures

- Fait : interface en anglais hors ordinateur français, éditeur d'image (réglages, filtres, icônes), dossiers dépliables et fil d'ariane dans Office, page utilisable dans Custom, captures du site et de la doc sur le projet d'exemple « Luciole ».
- Vérifié : tests de l'interface, chaque Space ouvert à l'écran en anglais.
- Version 0.6.2 : Orphée (mode pilote), installateur Windows habillé, favicons, vrai Historique sur le site.
- Reste : messages du moteur encore en français.

## 2 janv. 2027 : ADES SYSTEM

- En ligne : site https://ades-system.pages.dev (Cloudflare Pages, `npm run deploy` dans `apps/site`), doc https://ades-system-docs.vercel.app (projet Vercel `acrom-docs`, à redéployer à la main).
- Fait : licence AGPL-3.0, dépôt renommé `ades-system` par la personne, liens et commandes à jour.
- Briques tierces citées dans `THIRD-PARTY.md` ; textes complets dans `THIRD-PARTY-LICENSES.txt` (`node scripts/licences.mjs`), joints aux installeurs à partir de la prochaine version : la 0.6.1 ne les contient pas.

## Fait
- Version 0.6.0 : vue d'ensemble en cubes, accueil de chaque Space, un onglet par application dans Coding, studios (Design, SVG, Image, 3D, Movie, Audio, mail), Knowledge rangé, navigateur réel, mode pilote, dictée locale, fiche des agents. Détail et raisons : `WORKLOG.md`.
- Site de présentation : `apps/site`.

## Vérifié
- Moteur 79 tests, interface 180 tests, clippy sans avertissement ; écrans essayés à la main sur un projet d'exemple.

## Reste
- Un vrai modèle de bout en bout, une vraie boîte mail, macOS.
- Agents : ontologie, contrat de mission, TWO informé quand la personne parle à THREE.

## En attente de la personne
- Publier la version 0.6.0 (brouillon sur GitHub) : sans cela, le site et les commandes ne proposent pas l'application de bureau.
