---
title: "Historique et choix"
order: 2
---

# Historique et choix

Le [Changelog](/produit/changelog) dit ce qui a changé. Cette page dit pourquoi, et ce qu'on a écarté. Elle sert à ne pas refaire deux fois le même débat.

## Le nom ADÈS

ACROM devient ADÈS et conserve son positionnement d’OS agentique. Les six noms de la [nomenclature](/architecture/nomenclature) servent à identifier des responsabilités et à décrire leur articulation. Les options techniques se décident selon les besoins de l’architecture.

## Les grandes étapes

```mermaid
timeline
  title ADÈS, de l'idée à aujourd'hui
  section Avril - novembre 2026
    Conception : Concept : Architecture des agents : Mémoire et Store : Maquette interactive
  section 9 - 10 décembre
    La boucle complète : Harnais d'agents : Spaces réels : Vault : Import de projets : Première mise en ligne
  section 11 décembre
    Le confort : Voix : Images dans la discussion : Un modèle par poids : Export des maquettes
  section 13 - 14 décembre
    La transparence : Tokens par mission : Stats sur les vraies missions
  section 16 décembre
    L'ouverture : GitHub et CI : Documentation en ligne
```

## Les choix de produit

### Local d'abord, Cloudflare pour le site et le stockage

*18 décembre 2026.* **La situation.** On voulait pouvoir ouvrir ADÈS à d'autres sans payer de serveur. Cloudflare a une offre gratuite (Pages, DNS, HTTPS, R2 avec un quota), mais ses Workers gratuits limitent à 10 ms de processeur par appel, et Cloudflare Containers n'a pas d'offre gratuite (forfait Workers Paid, 5 $ par mois, plus l'usage). Un conteneur Docker par personne a besoin d'une machine avec Docker.

**Le choix.** ADÈS se lance en local avec `docker compose`, sans serveur à payer. Cloudflare héberge le site, la documentation, la démo, le nom de domaine, et le stockage R2. Le SaaS hébergé attend d'avoir des utilisateurs ou du budget.

**Pourquoi.** Seule voie à zéro euro qui marche déjà. R2 est un stockage de fichiers : il porte les fichiers, les médias et les sauvegardes, mais les bases en direct (SQLite, OpenBao, Qdrant, Meilisearch) restent sur un vrai disque.

**Écarté.** Un VPS dès maintenant (pas de budget voulu). Refaire le backend « sans serveur » dans des Workers : refonte lourde, gratuité non garantie à l'usage.

**Stockage et Vault cachés.** Chaque compte ADÈS reçoit sans rien faire un espace OpenBao pour ses secrets et un espace R2 isolé (dossier et clé limités à lui) pour ses fichiers. Cloudflare ne crée un compte pour quelqu'un qu'avec un contrat de partenaire : l'isolation vient donc des clés limitées, dans un seul compte Cloudflare, celui de l'opérateur. Sans Cloudflare configuré (usage local), les fichiers restent sur le disque. La personne peut, à la main, brancher son propre gestionnaire de secrets (Infisical, fait) ou sa propre source de stockage (Google Drive, dossier local, autre S3).

**Pas encore construit.** Le stockage R2 caché, le choix manuel de la source, le dossier local synchronisé façon Google Drive (application desktop, règle de conflit à fixer), et pour le SaaS : ouverture d'OpenBao par un KMS cloud, sauvegardes, serveur.

### Chaque tâche a une durée, des tentatives et un total

*18 décembre 2026.* **Le choix.** Une tâche garde sa date et son heure de création, chaque changement d'état à la seconde, et ses tokens **par tentative** puis au total, de sa création jusqu'à sa validation. Une tâche reprise trois fois à 2 000 tokens affiche 6 000 tokens, avec le détail de chaque tentative. Les durées se lisent en heures, pas en jours.

**Pourquoi.** Voir ce qui a coûté cher et combien de temps ça prend.

**Pour plus tard : le Lab.** Rejouer une tâche déjà faite avec un modèle moins cher, et comparer le coût et le nombre de tentatives, pour savoir si le modèle plus léger suffit. Non construit : il faut restaurer l'état d'avant la tâche (possible pour les artefacts versionnés, pas pour tout) et un jugement de qualité fiable (la vérification de THREE peut en servir de base).

### Une hiérarchie, plutôt qu'un essaim d'agents

**La situation.** La plupart des systèmes multi-agents laissent les agents se parler librement.

**Le choix.** Quatre niveaux, et on ne communique que d'un niveau au suivant.

**Pourquoi.** On peut alors répondre à « qui a décidé ça ? », donner à chaque niveau un modèle à sa taille, et arrêter une branche sans arrêter le reste.

**Écarté.** L'essaim où tout le monde parle à tout le monde : impossible à expliquer à quelqu'un de non technique, et coûteux.

### ONE conseille, il n'exécute pas

**Le choix.** L'agent le plus puissant est aussi celui qui n'a aucun outil d'action sur les projets. C'est TWO qui dirige chaque projet.

**Pourquoi.** ONE voit tous les projets. Lui donner en plus le droit d'agir en ferait le point de défaillance de tout le compte.

### Celui qui produit ne se relit pas

**Le choix.** Toute mission de Space a un exécutant (FOURTH) et un vérificateur (THREE), puis une validation humaine.

**Écarté.** L'auto-évaluation par le même agent : elle ne coûte rien et ne prouve rien.

### « Token », pas « jeton »

*14 décembre 2026.* **Le choix.** L'interface et la doc disent « token » pour les tokens des modèles. « Jeton » reste pour les jetons d'accès (GitHub, Hugging Face).

**Pourquoi.** C'est le mot que les gens voient sur leurs factures et chez leurs fournisseurs.

### Compter les tokens de chaque tâche

*13 décembre 2026.* **La situation.** Avec un abonnement, le coût en euros est de 0. L'euro ne disait donc plus rien sur ce que consomme un agent.

**Le choix.** Chaque agent enregistre ses tokens lus, ses tokens écrits, son modèle et ses outils, par mission.

**Ce que ça ouvre.** Rejouer plus tard une tâche avec un modèle plus léger, pour voir s'il y arrive.

**Écarté.** Un graphique « coût par jour » en euros : il serait plat.

## Les choix de sécurité

### Les agents n'ont pas de terminal

*10 décembre 2026.* **La situation.** Le plus simple était de donner un shell aux agents et de filtrer ce qu'il affiche.

**Le choix.** Aucun shell. Ils ont des outils de fichiers enfermés dans le dossier de leur Space. Le terminal de l'interface est réservé à l'humain.

**Pourquoi.** Une commande libre peut afficher un secret encodé, en base64 par exemple, et passer à travers n'importe quel masquage.

**Ce qu'on a perdu.** Un agent de code ne lance pas lui-même les tests du projet. THREE relit sur le diff.

### Une branche par mission

**Le choix.** L'agent de code travaille dans un `git worktree`, une deuxième copie de travail du dépôt, sur la branche `acrom/<mission>`.

**Pourquoi.** Le dossier de l'utilisateur n'est jamais touché, et refuser un travail revient à ne pas fusionner une branche.

### Déployer est un bouton humain

**Le choix.** Aucun agent ne possède d'outil de déploiement. « Déploie » est traité par le serveur, après un Oui de la personne.

**Écarté.** Exposer aux agents un outil « exécute avec ces secrets ».

### Un seul Space de savoir par projet
D'abord, un projet pouvait avoir plusieurs Spaces Knowledge. Écarté : Cherif veut un seul endroit pour l'ensemble des infos du projet. Il ne remplace pas les Spaces qui produisent : le logo reste dans Design, le contrat dans Office. Knowledge les cite.

### La protection suit le Space, pas son type
D'abord, Légal et Finance étaient des types de Space protégés d'office. Écarté : une règle liée au nom d'un type ne couvre pas un contrat rangé dans un Space de documents, ni un tarif d'un Space de code. Maintenant la protection est un réglage de la personne, sur un Space, un fichier ou un fact, en lecture, en écriture ou les deux. Les dix types décrivent un environnement de travail, pas des droits.

### OneBot n'agit que si tu l'as demandé
OneBot est ONE, affiché comme un assistant qui agit. Il ne s'active jamais seul, ne voit que la fenêtre d'ADÈS, et ses garde-fous sont dans le code et pas dans la consigne donnée au modèle : une commande dont la cible a changé n'est pas exécutée, tout ce qui sort d'ADÈS ou ne se rattrape pas attend ton accord, la restauration reste un geste humain. Écartés : voir l'écran de l'ordinateur, piloter souris et clavier, une voix au niveau du système (autre périmètre, autres risques). Wispr Flow n'est pas utilisé : payant et fermé. La voix passe par un modèle de reconnaissance au choix, ce qui laisse Whisper en local comme option.

### Des points de restauration avant l'irréversible
Une suppression par un agent ne devrait pas être définitive. Chaque point est pris avant le geste, par Projet ou par Space, et une restauration se défait elle-même. Les secrets n'y entrent pas.

## Les choix techniques

### Une démo verticale en SQLite avant l'architecture cible

*10 décembre 2026.* **La situation.** L'architecture décidée est NestJS + FastAPI + Postgres. Il fallait savoir vite si le produit tient debout.

**Le choix.** Une tranche complète en Nuxt + Nitro + SQLite, avec le modèle, le Vault et la base derrière des interfaces remplaçables.

**Pourquoi.** On apprend plus d'un parcours entier qui marche que de trois services à moitié branchés.

**Le prix.** Il faudra migrer. C'est assumé, et c'est pour ça que les interfaces existent.

### Les Spaces sont de vrais dossiers

*10 décembre 2026.* **Le choix.** `~/Acrom/<Projet>/<Space>/`, avec un `SPACE.md`.

**Pourquoi.** Si ADÈS disparaît, les fichiers restent, lisibles avec n'importe quel logiciel.

**Écarté.** Ranger les fichiers dans la base de données.

### Un module pour Figma

*10 décembre 2026.* **La situation.** Le format `.fig` est fermé.

**Le choix.** Un petit module qui tourne dans Figma, sans réseau, et écrit un fichier qu'ADÈS sait lire.

### La doc et la CI plutôt que Grafana

*16 décembre 2026.* **La situation.** Il fallait rendre les tests visibles.

**Le choix.** Chaque test s'affiche dans le résumé de GitHub Actions, et la [page Tests](/architecture/tests) explique ce qui est couvert.

**Écarté.** Grafana Cloud : c'est un outil de supervision de production, avec un compte en plus, pour montrer une information que la CI a déjà.
