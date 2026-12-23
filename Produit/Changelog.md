---
title: "Changelog"
order: 3
---

# Changelog

Ce qui a changé, en mots d'utilisateur. Le plus récent en haut. Les raisons sont dans l'[Historique](/produit/historique).

## Décembre 2026

### 23 décembre — Terminal en sandbox (prototype)
- En option, le terminal d'un Space Coding lance chaque commande dans une **sandbox jetable** (Tartaros) : sans accès au réseau sauf les domaines que tu autorises, avec mémoire et durée limitées. Les fichiers modifiés reviennent dans le Space. Désactivé par défaut : voir la [nomenclature](/architecture/nomenclature).

### 22 décembre — ACROM devient ADÈS

La documentation et les libellés de l’interface adoptent le nouveau nom de l’OS agentique. La [nomenclature](/architecture/nomenclature) présente Styx, Charon, Cerberus, Mnemosys, Tartaros et Minos.

### 20 décembre — Le Space Knowledge et les niveaux FIVE et SIX
- Chaque nouveau projet a un **Space Knowledge**, un Notion du projet, à la place du Space « Documentation » de type Office. Le menu **Documentation** du projet l'ouvre.
- **Il se remplit tout seul depuis les autres Spaces**, dès qu'un Space finit un travail ou qu'un fichier passe en stable. Il rassemble leurs harnais, l'historique, le changelog, la charte de marque, le contrat d'interface, et les liens de réseaux et stats des Spaces Communication, rangés par rubrique. Les Spaces protégés en lecture n'y sont jamais.
- **Il se publie** : bouton « Publier la documentation », qui demande où : sur **l'adresse d'ADÈS** (ADÈS sert la documentation lui-même) ou sur **Vercel** (site VitePress). Une adresse à partager à des personnes extérieures. La porte d'entrée laisse passer cette seule adresse sans connexion.
- Un éditeur Markdown avec des **liens `[[…]]`**, les liens entrants et sortants, les fichiers à créer et un **graphe**.
- **SIX** existe : c'est l'agent sans modèle qui fait la collecte, avec THREE-Knowledge pour chef et vérificateur. **FIVE** apparaît dans les niveaux du Store et peut y recevoir un modèle, mais aucun agent ne l'utilise encore.
- Ce changement ajoute une bande sous l'éditeur du Space Knowledge (le bouton Publier, les liens, le graphe), une ligne FIVE dans les niveaux du Store, et modifie le menu Documentation et la liste des Spaces d'un nouveau projet.

### 19 décembre — Dix types de Space et protection au choix
- **Dix types** au choix d'un nouveau Space : Office, Knowledge, Coding, Design, Image, 3D, Movie, Audio, Communication, Custom. Administratif devient Office, Graphic devient Design, Mail devient Communication ; les projets déjà créés continuent de s'ouvrir. Les types Image, 3D, Movie, Audio, Knowledge, Communication et Custom n'ont pas encore leur outil visuel : leurs agents travaillent sur les fichiers.
- **Plus de type Légal ni Finance** : ce sont des Spaces de type Office. La protection ne dépend plus du type : **n'importe quel Space, fichier ou valeur** se protège en lecture, en écriture, ou les deux. Onglet Specs pour un Space, bouton Protection pour un fichier et ses valeurs. Un ancien Space Légal ou Finance reste protégé jusqu'à ce que tu décoches.
- Ce changement ajoute dix choix au menu « Nouveau Space », deux cases à l'onglet Specs et un bouton Protection dans la barre du fichier.

### 19 décembre — OneBot, points de restauration et voix
- **OneBot** : un bouton en bas à droite. Tu l'actives toi-même, en choisissant **Agir**, **Simuler** (il dit ce qu'il ferait) ou **Guider** (il montre, il ne touche à rien). Il écrit, lit, ouvre un fichier ou demande à TWO, dans la fenêtre d'ADÈS seulement. Supprimer, envoyer ou toucher à un Space protégé attend ton accord. Le bouton **Arrêt** coupe tout, à tout moment (Échap deux fois aussi). Ce changement ajoute un bouton à la maquette.
- **Points de restauration** : le Projet entier, ou un seul Space. Un point est pris quand tu actives OneBot, avant chaque suppression, une fois par semaine, et quand tu le demandes. Restaurer prend d'abord un point « avant restauration » : on peut revenir sur sa restauration. Les clés et fichiers `.env` ne sont jamais copiés.
- **Voix** : le micro envoie ta voix au modèle de reconnaissance que l'administrateur a choisi, par exemple Whisper installé sur son ordinateur ; sans ça, c'est la dictée du navigateur. Le panneau dit si le son reste sur l'ordinateur.

### 19 décembre — Mémoire du projet et références
- **TWO et THREE retrouvent ce qui est dans le projet** : fichiers, facts, décisions. Les valeurs repérées dans les fichiers que tu donnes à TWO deviennent des facts « à confirmer ».
- **Un fact n'est un fact qu'une fois confirmé** : par toi, ou par un agent qui ne l'a pas écrit. Une valeur différente proposée pour un fact confirmé attend ta décision.
- **Références vivantes** : <code v-pre>{{chemin#fact}}</code> dans un document affiche la valeur d'aujourd'hui. Si le logo ou un prix change, tout ce qui s'y réfère suit.
- **« À revoir »** : quand une source change, ce qui en dépend est signalé, sans délai arbitraire. Un bouton liste ce qui t'attend dans le Space. Ce changement ajoute des états et un bouton à la barre d'artefact.
- Des étapes indépendantes d'une même demande partent en parallèle ; une tâche semblable à une tâche déjà en cours n'est pas refaite.

### 18 décembre — Historique détaillé d'une tâche
- La flèche d’une tâche de l’Historique ouvre sa **fiche** (le clic sur la ligne ouvre toujours l’output) : chronologie avec date et heure à la seconde, une ligne par tentative (durée, tokens, verdict), total de la tâche avec toutes ses reprises et ses sous-missions. Ce changement ajoute un bloc à la fiche de la maquette.

### 18 décembre — Vault OpenBao et veille des espaces
- **Un compte ADÈS créé = un compte, un espace et un jeton OpenBao créés tout seuls.** Même e-mail, même mot de passe (resynchronisé au changement). Une équipe a son espace ; ses membres y ont le droit de lire ou de modifier, retiré avec eux. Activer : `docker-compose.openbao.yml`.
- **Les espaces inactifs s'arrêtent** (30 minutes par défaut, `ACROM_IDLE_MIN`) et redémarrent à la visite suivante, sans perdre de données. Un espace au repos pèse environ 72 Mo.

### 17 décembre — Autonome par défaut, Vault par projet, ONE parle à TWO
- **ADÈS travaille seul** : ce que THREE a vérifié passe en stable sans ton clic. Tu valides seulement si tu l'as demandé (« montre-moi avant »), dans les Spaces protégés, ou si tu mets `ACROM_VALIDATION=manual`.
- **Les agents te posent une question** quand il manque une information ou quand ça bloque, au lieu de deviner ou d'abandonner. Ta réponse relance la mission là où elle s'était arrêtée.
- **Un compte ADÈS créé = un coffre Infisical créé tout seul** dans le centralisateur d'ADÈS, sans aucune action. Brancher son propre compte Infisical reste possible. **Chaque projet est un dossier** dans le coffre ; une clé de projet passe avant celle du compte.
- **ONE envoie le travail au TWO d'un projet existant** depuis le chat de l'accueil, et sait où en sont tes projets.

### 17 décembre — ADÈS passe sur FastAPI
- Le backend est entièrement en Python (FastAPI), les agents sont orchestrés par LangGraph. L'interface ne change pas.
- Une mission survit à un redémarrage et attend ta validation aussi longtemps qu'il faut.
- Installation plus légère : Infisical ne se lance plus par défaut. Infisical Cloud, Infisical chez soi ou coffre chiffré local, au choix.
- Nouvelle page : [Comment ça marche](/architecture/comment-ca-marche).
- En équipe : un membre est en lecture seule ou peut modifier. Terminal et clés restent au compte ONE. L'historique dit qui a fait quoi.
- TWO ne lit plus les Spaces protégés (Finance, Legal).

### 16 décembre — ADÈS sur GitHub, documenté
- Le code est sur GitHub, avec une CI qui joue les tests des quatre applications à chaque push.
- Cette documentation est en ligne et se met à jour à chaque push.

### 14 décembre — Le total des tokens
- L'Historique affiche le total des tokens consommés, avec le détail lus / écrits.
- ADÈS a son icône dans l'onglet du navigateur.

### 13 décembre — Voir ce que coûte une tâche
- Nouvelle colonne « Tokens » dans l'Historique : tokens lus, écrits et modèle utilisé, avec le détail par agent.
- La page Stats compte les vraies missions : par jour, par Space, par agent, par modèle.
- Un Space peut avoir plusieurs dossiers de travail. THREE travaille dans celui qui est ouvert.

### 11 décembre — Voix, images, modèles
- On peut dicter sa demande au micro, et écouter la réponse de l'agent.
- Plusieurs images dans un message, collées ou ajoutées.
- Choix du modèle directement dans la discussion.
- Un modèle par poids d'agent : le plus gros pour ONE, plus léger à mesure qu'on descend.
- Trois agents en Space Design : Producteur, Illustrateur, Observateur.
- Déposer un zip à TWO : il range les fichiers dans les bons Spaces.
- Export d'une maquette en PNG, JPG, SVG ou PDF.
- Space Design en plein écran, barres d'outils simplifiées.

### 10 décembre — La première version qui marche de bout en bout
- **Créer un projet en parlant à ONE** : Brief, documents, maquettes, site et API.
- **Importer un projet** depuis un dossier ou un lien GitHub, avec un Brief pré-rempli.
- **Spaces réels** : éditeur de code, terminal, navigateur, canevas de design, documents Word et Excel.
- **TWO délègue, THREE relit, FOURTH produit**, et chaque mission est tracée.
- **Vault** : les agents se servent des clés sans les voir.
- **Historique** : un clic sur une tâche ouvre le fichier à la ligne modifiée.
- **Mettre en ligne** depuis la conversation : GitHub, Vercel et Render.
- **Import Adobe XD et Figma.**
- **Store** : modèles, compétences et outils.
- Page Réglages d'un projet : nom, description, logo.

### 9 décembre — Le point de départ
- Création du dépôt depuis un template maison : Nuxt, NestJS, FastAPI.
- Intégration de la maquette interactive et des documents de conception.

## Avant

D'avril à novembre 2026 : conception du produit. Hiérarchie des agents, mémoire, Store, maquette de l'interface.
