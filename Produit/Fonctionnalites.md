---
title: "Fonctionnalités"
order: -1
---

# Fonctionnalités

Chaque fonctionnalité d'ADÈS, avec toujours les quatre mêmes questions :

- **À quoi ça sert** : ce que la personne peut faire.
- **Pourquoi** : le problème que ça règle.
- **Comment on vérifie** : ce qu'on doit constater pour dire « c'est bon ».
- **Test automatique** : s'il en existe un (détail dans [Tests](/architecture/tests)).

## Vue d'ensemble

```mermaid
flowchart LR
  subgraph P["Démarrer"]
    a["Décrire un projet à ONE"]
    b["Importer un dossier"]
    c["Coller un dépôt GitHub"]
  end
  subgraph W["Travailler"]
    d["Parler à TWO"]
    e["Spaces : code, design, documents"]
    f["Retoucher à la main"]
  end
  subgraph C["Contrôler"]
    g["Historique"]
    h["Stats et tokens"]
    i["Vault"]
  end
  subgraph S["Sortir"]
    j["GitHub"]
    k["Site en ligne"]
  end
  P --> W --> C --> S
```

## Démarrer un projet

### Créer en parlant

**À quoi ça sert.** Décrire une idée à ONE. Il pose ses questions, puis prépare le projet : Brief, documents de départ, design system, maquettes ordinateur et mobile, un premier site et une petite API.

**Pourquoi.** La page blanche est le moment où l'on abandonne. Il est plus facile de corriger une première version que d'en inventer une.

**Comment on vérifie.**
- Après « Créer le projet », il apparaît dans Projets avec ses Spaces.
- Le dossier `~/Acrom/<Projet>/` existe sur le disque, avec son `BRIEF.md`.
- Le Space Design s'ouvre sur les maquettes.

**Test automatique.** Non, vérifié à la main avec un vrai modèle.

### Importer un projet qui existe

**À quoi ça sert.** Donner un chemin de dossier, un zip ou un lien GitHub. ADÈS lit le projet, range les fichiers dans les bons Spaces et remplit le Brief.

**Pourquoi.** Personne ne part de zéro. Un outil qui ne sait travailler que sur des projets créés chez lui ne sert à rien le premier jour.

**Comment on vérifie.**
- Le dossier d'origine n'est pas modifié : ADÈS travaille sur une copie.
- Aucun `.env`, aucune clé, aucun `node_modules` n'a été copié.
- Un champ du Brief sans source dans les fichiers reste vide, au lieu d'être inventé.

**Test automatique.** En partie : la lecture des adresses GitHub et GitLab (et le refus des autres hôtes), et le fait que l'analyse ne sorte que les noms des clés.

## Travailler

### Parler à TWO

**À quoi ça sert.** Une conversation par projet. On demande, TWO confie au bon Space et rend compte. On peut joindre des fichiers, coller des images ou dicter à la voix.

**Pourquoi.** On ne devrait pas avoir à savoir quel agent appeler. On parle au responsable du projet.

**Comment on vérifie.**
- Une demande de texte part au Space de documents, une demande de code au Space Coding.
- La mission apparaît dans l'Historique avec le nom de l'agent.

**Test automatique.** Oui, avec un modèle simulé : le parcours TWO → Légal → validation → Coding est joué en entier.

### OneBot : parler, et qu'il fasse

**À quoi ça sert.** Donner un ordre à voix haute ou au clavier et le voir exécuté dans ADÈS : écrire une note, ouvrir un fichier, corriger une valeur, demander quelque chose à TWO.

**Pourquoi.** Un projet se pilote plus vite en le disant qu'en cliquant. Mais un assistant qui agit doit rester sous contrôle : c'est toi qui l'actives, qui le coupes, et qui valides tout ce qui ne se rattrape pas.

| Mode | Ce qu'il fait |
|---|---|
| Agir | exécute ce qui est réversible, prépare le reste |
| Simuler | dit ce qu'il ferait, ne touche à rien |
| Guider | montre où cliquer, ne touche à rien |

**Comment on vérifie.**
- Demande « supprime la note » : OneBot ne supprime pas, il propose, et le fichier part à la corbeille seulement après ton **Valider**.
- Le bouton **Arrêt** est visible tant qu'il est actif. Après l'arrêt, plus aucune commande ne passe.
- OneBot ne voit que la liste des Spaces, fichiers et facts d'ADÈS, jamais l'écran de l'ordinateur ni un secret.
- Chaque commande est une mission dans l'Historique.

**Test automatique.** Oui, avec un modèle simulé : cible absente de la carte ou modifiée entre-temps, commande répétée, validation, arrêt d'urgence, modes simulation et guide. Pas encore essayé avec un vrai modèle de langage.

### Les points de restauration

**À quoi ça sert.** Revenir à un état précédent du Projet entier ou d'un seul Space.

**Quand un point est pris.** À l'activation de OneBot, avant une suppression, chaque semaine (réglable), et quand tu cliques **Sauvegarder maintenant**.

**Comment on vérifie.**
- Restaurer prend d'abord un point « avant restauration » : la restauration se défait.
- Un mail déjà parti ou une mise en ligne ne se défont pas : le panneau le dit.
- Les fichiers `.env` et les clés ne sont ni copiés, ni écrasés.

**Test automatique.** Oui. Durée de conservation des anciens points : pas encore décidée, rien n'est supprimé.

### La mémoire du projet

**À quoi ça sert.** TWO et THREE connaissent tout le projet : ce qu'il y a dans les fichiers, les facts confirmés, les décisions. Les Spaces se passent des données par références, sans copie.

**Pourquoi.** Si un logo ou un prix change à un endroit, les factures, le site et les signatures qui s'y réfèrent suivent. Et un fait n'est tenu pour vrai que s'il a été confirmé.

**Comment on vérifie.**
- Un fact écrit par un agent reste « à confirmer » jusqu'à ta confirmation, ou celle d'un autre agent.
- Change la valeur d'un fact : le document qui l'affiche montre la nouvelle valeur, et ce qui en dépend passe « à revoir ».
- Retire un fact : ses références apparaissent comme cassées.

**Test automatique.** Oui, avec un modèle simulé. La recherche par le sens ne porte que sur les fichiers.

### Les Spaces

**À quoi ça sert.** Découper un projet en espaces de travail, chacun avec son outil.

![Les Spaces d'un projet d'exemple, avec la conversation de TWO à droite](./assets/spaces.jpg)

| Type de Space | On y voit | Les agents y font | État |
|---|---|---|---|
| Office | documents Word, Excel, PDF, Markdown | rédaction, juridique, budget | construit |
| Knowledge | notes Markdown, liens entre idées | tiennent le savoir du projet, citent les autres Spaces | construit : créé avec le projet, éditeur Markdown avec liens |
| Coding | éditeur de code, terminal, navigateur | code sur une branche dédiée | construit |
| Design | canevas façon Figma : planches, calques, export | maquettes, illustrations, relecture visuelle | construit |
| Image | images | SVG, pistes d'illustration | agents seulement |
| 3D | fichiers de scène | scènes et scripts | agents seulement |
| Movie | plans de montage | plans, durées, scripts de rendu | agents seulement |
| Audio | plans de pistes | textes à dire, plans de pistes | agents seulement |
| Communication | boîte mail de la maquette | brouillons de mails et de campagnes, rien ne part sans toi | agents seulement |
| Custom | widgets sur mesure | outils métier | agents seulement |

« Agents seulement » : le Space se crée, ses agents savent ce qu'on attend de lui et travaillent sur ses fichiers ; l'outil visuel du type (retouche d'images, timeline, scène 3D…) n'est pas construit.

### Le Space Knowledge

**À quoi ça sert.** C'est un Notion du projet, consultable depuis ADÈS. Il structure et intègre toute l'information du projet : le design, l'architecture logicielle, les infos légales, le lore (avec plusieurs rubriques s'il y en a plusieurs), les réseaux et les stats, le changelog et l'historique. Il y en a un seul par projet, créé avec lui. Le menu « Documentation » du projet l'ouvre.

**Comment il se remplit.** Il reprend ce que les autres Spaces savent : leur harnais (objectif, règles, fichiers, valeurs validées), leur historique et leurs fichiers stables. Il se met à jour **tout seul** : dès qu'un Space finit un travail, et dès qu'un fichier passe en stable. Rien à cliquer. Il reprend aussi les liens de réseaux et les stats, que lui donnent les Spaces de type Communication. La collecte :
- THREE-Knowledge en est le chef, et c'est lui qui écrit dans le Space.
- Le travail est fait par un agent **SIX**, sans modèle : il lit et recopie, il ne juge jamais.
- Chaque collecte est une mission tracée. Les pages créées sont des brouillons : rien ne devient stable sans toi.

Pages créées, rangées par rubrique (un dossier) :
| Page | Contenu |
|---|---|
| `Spaces/<nom>.md` | Le harnais de chaque Space |
| `Réseaux et stats/<nom>.md` | Le harnais des Spaces Communication : liens de réseaux, stats |
| `Historique.md` | Les missions de TWO et des chefs de Space |
| `Changelog.md` | Ce qui est passé en stable, jour par jour |
| `Design/Charte-de-marque.md` | La charte de marque, si un Space en tient une (elle cite le fichier : elle reste à jour) |
| `Interfaces/Contrat-d-interface.md` | Les routes de la description OpenAPI du projet, s'il y en a une |

Ce que tu écris sous le bloc automatique d'une page n'est jamais effacé. Si tu reprends une page à la main en retirant le bloc, la collecte n'y touche plus. Tu crées tes propres rubriques en créant des dossiers (par exemple `Lore/`).

**L'éditeur.** Un éditeur Markdown. Pour lier deux fichiers, on écrit `[[nom du fichier]]` (ou `[[nom|texte affiché]]`). Ctrl+clic sur un lien ouvre le fichier visé. Sous l'éditeur : ce que le fichier cite, ce qui le cite, ce qui reste à créer (un clic le crée), et le graphe des liens. Un fichier peut aussi citer une valeur d'un autre Space avec <code v-pre>{{space:fichier#fact}}</code> : il montre toujours la valeur d'aujourd'hui.

**Publier.** Le bouton **Publier la documentation** te demande où la mettre en ligne, puis te donne l'adresse à partager à des personnes extérieures à ADÈS. ADÈS collecte d'abord, pour que la documentation soit à jour. Les liens `[[…]]` deviennent des liens de pages, les rubriques deviennent des groupes du menu. Ton geste vaut validation : rien ne part seul.
- **Adresse d'ADÈS** : ADÈS sert lui-même la documentation, en lecture seule, à une adresse secrète de ton instance. Il n'y a rien à configurer, mais l'adresse n'est joignable de l'extérieur que si ton instance l'est. Republier garde la même adresse. Cette adresse est la seule que la porte d'entrée laisse passer sans connexion.
- **Vercel** : ADÈS envoie les sources d'un site VitePress à Vercel avec la clé du Vault, et Vercel le construit.

**Ce qui n'est pas publié.** Un Space, un fichier ou une valeur protégé en lecture n'est ni collecté ni publié. Une valeur qui ne se résout pas devient « [non publié] ». Un secret collé dans un fichier est masqué.

**Comment on vérifie.** Fais terminer un travail à un autre Space : les pages apparaissent dans les rubriques, et la mission SIX et sa mission THREE apparaissent dans l'Historique. S'il n'y a rien de nouveau, aucune mission n'est créée. Protège un Space en lecture : sa page, sa charte et ses lignes d'historique et de changelog quittent le Knowledge tout de suite, et ne sont pas publiées. Ce que tu avais écrit à la main dans ces pages reste, mais ne sort pas. Écris `[[autre]]` dans un fichier : « Cite » le montre, et dans l'autre fichier « Cité par » aussi.

**Pas encore.** Vercel n'a pas été essayé avec un vrai compte (testé avec une réponse simulée). L'adresse d'ADÈS est testée côté serveur, mais pas de bout en bout derrière la porte d'entrée Docker. Pas de moyen de retirer une documentation publiée. Une documentation déjà publiée avant la protection reste en ligne tant que tu ne republies pas. À la création d'un projet, ONE écrit encore les premiers documents (spécifications, technologies, déploiement) dans le Space Knowledge : pas tranché. Pas de suggestion de fichiers quand on tape `[[`.

Il n'y a pas de type « Légal » ou « Finance » : ce sont des Spaces de type Office, que tu règles comme tu veux (voir Protéger).

### Protéger un Space, un fichier ou une valeur

**À quoi ça sert.** Cacher ou verrouiller ce qui ne doit pas bouger. N'importe quel Space, fichier ou fact peut être protégé **en lecture**, **en écriture**, ou les deux.

| Protection | Effet |
|---|---|
| Lecture | les autres Spaces ne le voient pas : ni recherche, ni référence, ni plan de TWO |
| Écriture | rien ne devient stable sans toi ; un agent qui veut changer un fact protégé le propose, la valeur ne bouge pas avant ta décision ; OneBot demande ta validation |

**Où on règle.** Pour tout un Space : onglet Specs, deux cases. Pour un fichier ou ses valeurs : bouton **Protection** de la barre du fichier. Seule la personne règle la protection, depuis l'interface : un agent ne peut pas lever la sienne. Le plus restrictif gagne : une valeur protégée dans un Space libre reste protégée.

**Comment on vérifie.**
- Protège un fichier en lecture : depuis un autre Space, la recherche ne le trouve plus.
- Protège un fact en écriture : un agent qui propose une autre valeur la voit mise en attente.
- Un ancien Space Légal ou Finance reste protégé tant que tu n'as pas décoché les cases.

**Test automatique.** Oui, avec un modèle simulé. Ce changement ajoute deux cases à l'onglet Specs, un bouton à la barre du fichier et dix types au choix d'un nouveau Space.

**Pourquoi.** Un avocat et un développeur n'ont ni les mêmes outils ni les mêmes droits. Leurs agents non plus.

**Comment on vérifie.**
- Chaque Space est un vrai dossier : ce qu'on voit dans ADÈS est ce qu'il y a sur le disque.
- Un agent de Design ne peut pas modifier un fichier du Space Coding.

**Test automatique.** En partie : le confinement des outils de fichiers, et les outils de canevas.

### Retoucher à la main (la boîte de verre)

**À quoi ça sert.** Ouvrir ce qu'un agent a produit et le modifier soi-même : le texte, le code, une cellule de tableur, un calque de maquette.

**Pourquoi.** Si la seule façon de corriger une virgule est de la redemander à une IA, l'outil devient une prison.

**Comment on vérifie.** Modifier un fichier produit par un agent, recharger la page : la modification est là, et c'est la même que sur le disque.

**Test automatique.** Non, vérifié à la main.

### Reprendre une maquette Figma ou Adobe XD

**À quoi ça sert.** Importer un `.xd`, ou un projet Figma via un petit module fourni. Planches, formes, textes et images arrivent sur le canevas d'ADÈS.

**Pourquoi.** Les maquettes existent déjà ailleurs, parfois depuis des années.

**Comment on vérifie.** Les planches ont le même nombre et les mêmes dimensions que dans le fichier d'origine. Essayé sur une maquette réelle de 74 planches.

**Test automatique.** Oui : import XD et export Figma, y compris le refus d'un fichier qui n'en est pas un.

### Les agents qui dessinent

**À quoi ça sert.** Dans un Space Design, trois agents se partagent le travail : un Producteur (textes, maquettes), un Illustrateur (images) et un Observateur (qui regarde le résultat).

**Pourquoi.** Générer une image et juger une image ne sont pas le même métier, ni le même modèle.

**Comment on vérifie.** Demander « range les planches » : elles sont alignées avec leur contenu, et une copie d'origine est gardée.

**Test automatique.** Oui pour les outils de canevas. Non pour la génération d'images.

## Contrôler

### Valider ou refuser

**À quoi ça sert.** Quand un travail demande votre accord, il s'affiche dans la conversation avec deux boutons.

**Pourquoi.** L'agent prépare, la personne décide. C'est la différence entre déléguer et subir.

**Comment on vérifie.**
- Tant que le document n'est pas validé, le Space Coding refuse de l'intégrer.
- Après le travail d'un agent de code, la branche `main` n'a pas bougé.

**Test automatique.** Oui.

### L'Historique

**À quoi ça sert.** Retrouver chaque mission : la demande, l'agent, le modèle, les tokens lus et écrits, les outils appelés, le résultat. Un clic ouvre le fichier à la ligne modifiée, ou la maquette sur l'élément modifié.

![L'Historique d'un projet : missions, tokens, coût, puis la liste des tâches](./assets/historique.jpg)

**Pourquoi.** « Qu'est-ce qu'il a fait pendant que je n'étais pas là, et combien ça m'a coûté ? »

**La fiche d'une tâche.** Un clic sur une ligne ouvre ce que la tâche a produit (artefact ou fact), dans son Space. La flèche à droite de la ligne ouvre sa fiche (le bouton « Ouvrir dans le Space » y mène aussi à l’output). Elle montre :
- la **chronologie** : chaque étape avec sa date et son heure à la seconde (créée, soumise à la vérification, refusée, reprise, vérifiée, validée) et le temps écoulé depuis le début, en heures, minutes et secondes ;
- une ligne par **tentative** : début, fin, durée, tokens lus et écrits, verdict (refusée avec son motif, ou validée) ;
- le **total de la tâche** : durée, tokens et coût, toutes tentatives et toutes sous-missions (ONE, TWO, THREE, FOURTH) additionnées ; le nombre de fois où la personne a répondu à une question.

Les heures sont enregistrées en UTC à la milliseconde et affichées à l'heure locale.

**Comment on vérifie.** Faire une demande, ouvrir l'Historique : la ligne est là avec ses tokens. Cliquer : on arrive sur le bon fichier.

**Test automatique.** Non, vérifié à la main.

### Les Stats

**À quoi ça sert.** Voir par projet les tokens consommés, les modèles réellement appelés, les tâches par jour, par Space et par agent, la durée moyenne.

**Pourquoi.** Pour savoir quelle tâche pourrait passer sur un modèle plus léger.

**Comment on vérifie.** Les totaux correspondent à la somme des missions de l'Historique. Les projets d'exemple sans mission réelle affichent encore les chiffres de la maquette.

**Test automatique.** Non, vérifié à la main.

### Le Vault

**À quoi ça sert.** Ranger les clés et les mots de passe, au niveau du compte ou d'un projet. ADÈS s'en sert pour vous ; les agents ne les voient jamais.

**Pourquoi.** Tout ce qu'un modèle lit peut ressortir dans sa réponse. La seule manière sûre de ne pas faire fuiter une clé est de ne pas la lui donner.

**Comment on vérifie.**
- La liste du Vault affiche des noms, jamais de valeurs.
- Une commande qui imprimerait le secret le montre masqué : `***NOM***`.

**Test automatique.** Oui, sur Linux et Windows.

## Choisir ses outils

### Le Store

**À quoi ça sert.** Ajouter des modèles (abonnement, clé API, agrégateur), des compétences (fichiers `SKILL.md`, depuis un catalogue ou une adresse GitHub) et des outils (serveur MCP, clé API).

**Pourquoi.** Le meilleur modèle change tous les trois mois. ADÈS ne doit dépendre d'aucun.

**Comment on vérifie.** Assigner un autre modèle à un niveau d'agent, faire une demande : l'Historique affiche le nouveau modèle.

**Test automatique.** Non. La connexion d'un outil n'est pas encore testée auprès du service.

## Sortir

### Mettre en ligne

**À quoi ça sert.** Écrire « déploie ». ADÈS demande confirmation, puis pousse le code sur GitHub (dépôt privé), met le site sur Vercel et l'API sur Render, et range les adresses dans Liens.

**Pourquoi.** Un projet qui reste sur un ordinateur n'est pas fini. Mais mettre en ligne est irréversible : c'est donc toujours une personne qui le décide.

**Comment on vérifie.** Les trois adresses répondent. Chaque usage d'une clé est journalisé.

**Test automatique.** Non. Essayé en réel le 10 décembre sur un projet de boulangerie.

## Prévu

| Fonctionnalité | État |
|---|---|
| Rôles fins (TWO sur un projet, THREE sur des Spaces) | prévu : en auto-hébergé il y a déjà les comptes, le niveau ONE et les équipes partagées |
| Recherche par le sens sur tout le projet (Qdrant, Meilisearch) | spécifiée ; la mémoire du projet existe, sans ces services |
| OneBot : créer ou supprimer un Space, utiliser un secret, mode mains libres | pas construit |
| Modèle de décision pour juger le risque d'une commande OneBot | pas branché : une règle hors ligne décide |
| Space Mail, Spaces sur mesure | dans la maquette, pas branchés |
| Marketplace d'agents | plus tard |
