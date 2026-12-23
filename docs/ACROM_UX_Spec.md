# ADÈS — Spécification UX et fonctionnelle (état au 4 déc. 2026)

Source : prototype « Space Coding ADÈS » + décisions des échanges. Ce document ne contient que des décisions tranchées. Le prototype est une référence visuelle (données factices) ; la spec ci-dessous fait foi.

## 1. Principes

- Simplicité radicale : utilisable par un adolescent de 14 ans comme par une personne de 65 ans. Peu de mots, des icônes claires, pas de jargon.
- Une couleur : le violet #7B6EF6 (variantes #A79EFA, #D9D5FF). Tout le reste en gris. Aucune autre couleur de statut.
- Boîte de verre : tout ce que génère un agent est aussi modifiable à la main ; les agents voient l'historique des modifications.
- Chat toujours présent à droite, quel que soit le niveau (ONE, TWO, THREE).
- Ce sur quoi on travaille = un Space ; ce vers quoi on renvoie = un lien.
- Ce sont les agents ONE, TWO, THREE et FOURTH qui créent et exécutent. ADÈS désigne le logiciel, jamais un acteur.

## 2. Hiérarchie

- Projet > Space > Artefact > Fact.
- Agents : ONE (compte), TWO (chef du projet), THREE (chef du Space), FOURTH (agents du Space).
- Nom des agents : chaque agent porte son niveau et son contexte. TWO-<Projet> (ex. TWO-Orbite), THREE-<Space> (ex. THREE-Coding, THREE-Legal), FOURTH-<Rôle> (ex. FOURTH-Relecteur, FOURTH-Contrôleur). Ce nom s'affiche partout : chat, sidebar du Space, fiche de l'agent, historique, stats, revues de code, Vault. Les modèles d'agents du Store gardent un nom de rôle ; l'agent prend son nom à l'installation dans un Space.
- Le projet est un macro-harness ; chaque Space est un micro-harness. Mémoire, RAG, harnais et ontologie sont centralisés au niveau du projet et accessibles à chaque Space.
- Un artefact peut être lié à l'artefact source d'un autre Space (importé, pas copié) ; un fact est une donnée précise d'un artefact (SIREN, couleur principale, nom de l'app…).

## 3. Navigation

### Rail principal (gauche, icônes seules, infobulle au survol)
Accueil, Fichiers, Vault, Store, Historique, Réglages (en bas) + avatar. Aucun libellé sous les icônes.

### Fil d'Ariane
Accueil › Projet › Spaces › Nom du Space. Les pages globales n'affichent que leur nom.

### Accueil
Liste des projets (cartes sans contour : initiale, nom, menu « ··· », description, « N Spaces · N agents · Modifié … »), recherche, filtre, grille/liste, tri. Carte « Créer un projet » en pointillés.
La conversation avec ONE ne s'ouvre que depuis « Créer un projet » : « Salut Alex, quel projet on lance ? » + zone de saisie. Il n'existe pas d'autre page d'accueil ONE.

### Projet — seconde sidebar (repliable)
Vue d'ensemble, Spaces, Documentation, Historique, Stats, Monitoring, Revue de code, Vault, Fichiers. Chat TWO à droite sur toutes les sous-pages.

### Chat
- Largeur réglable à la souris (de 300 px à 60 % de l'écran), partagée entre TWO et THREE.
- Repliable (bouton « › »), rouvrable par une bande latérale avec icône.
- Dans un Space, l'explorateur de fichiers est lui aussi repliable.

## 4. Vue d'ensemble du projet

- Nom et description.
- Liens : pastilles avec icône par type. Lien externe (« ↗ ») : s'ouvre dans un nouvel onglet Chrome (les iframes sont bloquées par beaucoup de sites). Lien vers un contenu d'ADÈS (documentation, localhost en self-hosted) : aperçu intégré. Ajout et retrait de liens.
- Objectifs : cartes KPI avec valeur, barre de progression, objectif modifiable. Par projet : utilisateurs actifs, téléchargements, sites, tâches terminées (selon le projet) ; carte « Abonnés sur les plateformes » avec total, objectif et barres par plateforme.
- « Les Spaces du projet » : mini-cartes (icône du type, nom, une ligne sur ce qui est en cours).
- « En ce moment » : trois éléments.

## 5. Spaces

### Liste (onglet Spaces)
Grille de cartes de même hauteur : nom libre (Cahier des charges, Identité visuelle, Application mobile…), pastille du type avec icône, puces « N Agents » et « N Tâches » ouvrant une liste. Pas de statut « en cours / terminé » sur les cartes. Carte « Ajouter un Space » (menu des types manquants).

### Page d'un Space
Gauche : explorateur à deux onglets, Fichiers et Agents. L'onglet Agents liste le chef (THREE) et les agents (FOURTH) du Space, avec leur modèle ; un clic ouvre la fiche de l'agent (modèle choisi et pourquoi, compétences, outils, mémoire, activité) et permet de changer de modèle parmi ceux compatibles. Centre : onglets + zone de widgets (ou, pour un Space Mail, le fil des mails). Droite : chat THREE. Quitter un Space = fil d'Ariane ou « ‹ Spaces ».

### Types de Space et widgets autorisés
| Type | Widgets disponibles | Démarrage |
|---|---|---|
| Coding | IDE, Terminal, Navigateur | IDE + Terminal + Navigateur |
| Administratif (Write, Legal, Finance, Comms, Marketing…) | Lecteur, Navigateur | Lecteur |
| Graphic / Design | aucun : tout l'espace est la maquette | Design |
| Mail | aucun : le centre est le fil des mails | Fil des mails |
| Custom | gérés par THREE, sans restriction de catalogue | — |

- Les widgets non autorisés restent visibles dans le menu « + Widget », grisés, avec la mention « Pas disponible dans ce type de Space ». Dans un Space Design le bouton est grisé et les onglets supplémentaires sont masqués.
- Il n'y a pas de widget Notes ni Tâches, et pas de widget Revue de code (la revue de code est une page du projet, voir section 6).
- Les droits restent attachés à l'identifiant du Space, pas à son type.

### Zone de widgets
- Onglets : « + » crée un onglet, « × » le ferme.
- Grille de 12 colonnes, zone qui défile, widgets qui se replacent pour combler les vides.
- Chaque widget : « – » réduire (barre de titre seule) / « ▢ » agrandir ; bouton de taille à trois états (plein écran → moitié → taille d'origine) ; « × » retirer ; coin en bas à droite pour ajuster à la souris.
- Plein écran = largeur et hauteur maximales ; moitié = demi-largeur, hauteur pleine (deux widgets se partagent l'écran).
- La disposition est propre à chaque utilisateur.

### Space Design (visuel)
Style Adobe XD / Figma : barre Design | Prototype, barre d'outils à gauche, plan de travail avec artboards, panneau de propriétés à droite. Exports SVG, PNG, JPEG.

### Space Mail
- Même logique qu'un Space classique : explorateur (la seconde sidebar) à gauche, fil des mails au centre, chat de l'agent THREE à droite.
- Une boîte mail par Space. Plusieurs boîtes (une par marque ou plateforme) = plusieurs Spaces Mail dans le projet.
- La synchronisation de la boîte passe par l'API du fournisseur (Gmail API, Microsoft Graph, pas d'IMAP brut) et tourne en Worker, sans token. Les accès sont des secrets du Vault au niveau Space.
- L'agent rédige les réponses à la demande ; l'envoi réel passe toujours par une validation humaine explicite, jamais d'envoi automatique.

### Explorateur de fichiers (dans chaque Space)
- Explorateur classique : chemin cliquable (Space › dossier › sous-dossier), flèche « dossier parent », dossiers avant fichiers.
- Actions : importer un ou plusieurs fichiers (sélecteur de l'ordinateur), nouveau dossier, renommer (l'extension est conservée si on l'oublie, nom déjà pris refusé, renommer un dossier garde son contenu), supprimer.
- Un nom déjà pris à l'import devient « nom (2).ext ». Un dossier vide affiche « Dossier vide ».
- Les Spaces administratifs ont des dossiers par défaut (ex. Legal : Contrats/2026, CGU, Mentions légales, Archives ; Finance : Factures, Budget, Devis, Archives).
- Les noms s'affichent toujours « nom.extension ».

## 6. Revue de code (niveau projet)

- Entrée « Revue de code » dans la seconde sidebar du projet, à côté de Monitoring. Ce n'est pas un widget.
- Le fournisseur de dépôt est un connecteur au choix : GitHub, GitLab ou un autre. Son jeton est un secret du Vault (niveau Compte, Projet ou Space).
- La page liste les PR/MR du dépôt du projet et affiche pour chacune ses différences, les commentaires de la revue et son statut.
- La revue est automatique : un agent FOURTH relecteur commente la PR/MR, puis un autre agent contrôle cette revue (producteur / validateur, jamais le même agent).
- Le merge peut se faire sans humain une fois la revue contrôlée. C'est l'utilisateur qui le configure (merge automatique ou validation humaine), par Space ou par dépôt.
- Chaque revue et chaque merge sont tracés dans l'Historique ; un merge en attente de validation humaine apparaît dans « À valider ».

## 7. Monitoring (niveau projet)

- Entrée « Monitoring » dans la seconde sidebar du projet. Elle couvre l'infra et l'application.
- Infra : état des services, des sites et des déploiements, relié à la topologie du Space Build.
- Application : erreurs et disponibilité de l'app en production.
- La collecte tourne en Workers (zéro token) ; THREE Build interprète à la demande et n'exécute jamais seul une action coûteuse.
- Une alerte apparaît dans l'Historique, onglet « Bloqué » ou « À valider ».

## 8. Documentation (niveau projet)

- Synthèse du projet dérivée de ses Spaces : la source de vérité reste les Spaces, une modification repart vers le Space source.
- Chapitres : Présentation (par TWO) + un chapitre par type de Space (Charte graphique, Architecture et tests, Informations légales, Ton et contenus, Budget, Communication, Marketing).
- Chaque chapitre indique sa source (« Alimenté par … · À jour il y a … »), un bouton Actualiser et sa visibilité Public / Privé.
- Panneau « Publier » : moteur Intégrée à ADÈS, Docusaurus ou MkDocs ; accès Privé, Avec le lien ou Public ; adresse. Les chapitres privés et les valeurs du Vault ne sont jamais publiés.

## 9. Historique

- Onglets Effectué | À valider | Bloqué, avec compteurs.
- Tableau : Tâche | Par qui (sans icône) | Date et heure | Statut | chevron.
- Un clic sur une ligne ouvre l'élément concerné (le Space et le fichier, ou les Fichiers du projet s'il n'y a pas de Space). Pas de « Revenir ici ».
- Niveau global : tous les projets ; niveau projet : ce projet seulement.

## 10. Stats

- Onglet Tâches : KPI, tâches par jour, répartition par Space, répartition par agent.
- Onglet Coûts : coût des tokens, par modèle, coût par jour, totaux, coût des dernières tâches.

## 11. Fichiers (global et projet)

- Façon Google Drive. Un clic ouvre un lecteur intégré (document, tableur, PDF, code, image) avec « Retour aux fichiers », « Ouvrir dans le Space », « Télécharger ».
- Les fichiers modifiables se trouvent dans les Spaces ; cette vue sert à retrouver et lire.

## 12. Vault

### Niveaux d'accès d'un secret
- Compte : tous les projets et leurs Spaces.
- Projet : tous les Spaces d'un projet.
- Space : un seul Space d'un projet.
Chaque secret affiche son nom et son accès (pastille Compte / Projet / Space + cible). Le niveau, le projet ou le Space se modifient via « Modifier l'accès ». Il n'y a pas de colonnes Test / Production.

### Vues
Liste, Par projet (Compte d'abord, puis chaque projet), Par niveau (Compte, Projet, Space).

### Ajout et import
- Ajouter : nom (mis en majuscules avec des « _ »), valeur, accès.
- Importer plusieurs secrets : coller ou choisir un fichier .env, .md ou .txt. Formats compris : NOM=valeur, export NOM="valeur", NOM: valeur, liste à puces, tableau Markdown ; commentaires, titres et lignes vides ignorés. Tous les secrets importés reçoivent le même accès. Un secret de même nom et même accès est mis à jour.
- Les valeurs ne sont jamais réaffichées. Un secret critique porte la mention « ta validation ».
- Dans le Vault d'un projet : les secrets de ce projet et ceux du niveau Compte.

### Règles de lecture
Un agent reçoit le droit d'utiliser un secret, jamais sa valeur. La lecture hors périmètre exige une validation humaine ; la modification et la suppression sont réservées aux niveaux TWO et ONE.

## 13. Store et Réglages

- Store : quatre onglets, Agents, Compétences, Modèles, Outils. Pas d'automatisations, pas d'onglet « Installés ». Les agents se trouvent dans le Store, pas dans le rail.
- Chaque fiche montre sa composition. Agent : modèle, compétences, outils. Compétence : étoiles GitHub, auteur, dernière mise à jour, contenu. Modèle : indicateurs par domaine, statut (Inclus, Crédits, Gratuit fournisseur), prix en crédits, niveau, contexte, vitesse. Outil : son icône.
- Le bouton « Créer mon agent » (onglet Agents) ouvre un formulaire : nom, description, choix du modèle, compétences, outils. Ce que l'utilisateur crée reste visible par lui seul.
- « Ajouter mon modèle » (onglet Modèles) : un modèle ajouté à la main passe obligatoirement par une clé API ou par un abonnement (ACP). Clé API : fournisseur, identifiant du modèle, clé (enregistrée dans le Vault, jamais réaffichée), adresse facultative. Abonnement (ACP) : fournisseur, connexion une fois. Dans les deux cas aucun crédit ADÈS n'est utilisé.
- Chaque rôle et chaque agent a un modèle par défaut. La fiche d'un agent montre le modèle utilisé et le modèle par défaut, permet d'en choisir un autre parmi les modèles compatibles et de revenir au défaut.
- Installer un agent : TWO le place dans un Space, ou l'utilisateur choisit le Space. Chaque installation est une copie avec sa propre mémoire.
- Installer une compétence ou un outil : l'utilisateur choisit la portée, compte (ONE), projet (TWO) ou Space (THREE), comme pour les secrets du Vault. L'élément est copié dans le harnais de ce niveau et utilisable à ce niveau et en dessous, jamais au-dessus. Le Store est unique : ouvert depuis un projet ou un Space, il propose la portée de ce niveau. Un agent s'installe toujours dans un Space seulement.
- Réglages : onglets Compte et Abonnement.

## 14. Droits d'accès

- Niveaux d'un utilisateur, absolus dans leur périmètre : ONE = un account entier ; TWO = un ou plusieurs projets ; THREE = un ou plusieurs Spaces. Les droits descendent du projet au Space ; lecture seule ou écriture possible à l'intérieur d'un Space.
- Agents : tous les agents d'un projet lisent les médias du projet ; seuls les agents du même Space écrivent dans ce Space. Ce qui sort du périmètre passe par une demande à l'agent THREE du Space concerné ; modification et suppression hors périmètre toujours validées par un humain.
- Spaces protégés (cadenas) : Finance et Legal. Lecture hors périmètre et écriture bloquées sauf validation humaine, via un widget « Validations ».

## 15. Design system

- Fonds : #0B0A12 (application, zone centrale, chat), #100F1A (rail, barres), #151423 (cartes), #1C1A2E (éléments interactifs), #252238 (éléments flottants).
- Texte : #E8E6F5, #C7C4DE, #A9A6C6, #9A97B5, #8C89A8.
- Polices : Syne (titres), DM Sans (interface), DM Mono (code et identifiants).
- Documents et maquettes de navigateur : fond clair #F3F2FA, texte #1A1830.
- Mascottes : cubes blancs à contour noir ; ONE un grand œil, TWO deux yeux, THREE trois petits yeux ; pas de bouche.
- Barres de défilement discrètes, visibles au survol.


## 16. Addendum — ajouts du prototype (10 déc. 2026)

Cette section **prévaut** sur les sections 1 à 15 en cas de conflit. Tout ce qui suit est dans `design/Acrom.dc.html`.

### Navigation et accueil
- Plus de pastille « Accueil » à droite du logo. Pages racine : pas de fil d'Ariane ; pages de projet et de Space : le fil commence au nom du projet.
- Vue d'ensemble d'un projet, dans l'ordre : KPI → « Historique récent » (5 lignes) → « Les Spaces du projet ».

### Nouveau projet, brouillon, menu projet
- Nouveau projet = chat avec ONE : texte, fichiers joints (bouton +, puces supprimables).
- **Brouillon** unique : persiste quand on quitte la page, apparaît en carte « Brouillon » (Reprendre / Supprimer) et dans l'arborescence de la barre latérale.
- « Générer le projet » : nom proposé (modifiable), crée un vrai projet, le brouillon disparaît. Le projet s'ouvre sur le **Brief**, qui est la synthèse de ce qui a été fait (dont « Ce que tu as demandé à ONE » et « Fichiers joints à la création »).
- Menu ⋯ sur chaque carte projet : **Dupliquer** (copie « X (copie) » sans fichiers, historique ni Vault) ; **Supprimer** (confirmation inline).
- À construire (non maquetté) : écran d'**import** d'un dossier existant avec questions de ONE, et carte de **validation humaine** dans le chat de TWO. Voir `ACROM_HARNAIS_ET_DEMO.md`.

### Agents, Brief, Liens
- Rubrique **Agents** du projet : fiche par agent (nom réel TWO-Orbite, THREE-Coding, FOURTH-Relecteur…), modèle, outils, droits.
- **Brief** en 5 onglets (objectif, légal avec « Juridiction applicable », etc.) : source de vérité du projet.
- Rubrique **Liens** sous Agents.
- Les noms réels des agents sont affichés partout.

### Chat
- Entête d'agent : avatar et nom seulement (plus de sous-titre).
- Liste de **conversations par agent** (panneau).
- Barre d'outils sous le nom : **Zone** (rectangle glissé) et **Élément** (survol et clic), Échap annule ; la sélection devient une puce au-dessus de la saisie et accompagne le message (cible : l'agent reçoit une description HTML de l'élément ou une capture de la zone).

### Historique, coûts, valeur (TJM)
- Colonnes : Tâche | Agent | Demandé par | Créée | Terminée | Coût | Statut. Bandeau KPI : Missions, En cours, Bloquées, Coût, Valeur TJM, Solde.
- Onglets : Effectué, En cours, À valider, Bloqué, Valeur (TJM).
- Panneau de détail d'une mission : chaîne de commande, déroulement, coût, heures équivalentes, TJM, valeur, solde, « Ouvrir dans le Space ».
- TJM (taux journalier moyen) par agent, ajustable ; total par demandeur. Valeur = heures équivalentes ÷ 7 × TJM, missions terminées uniquement. Hypothèse : « TGM » = TJM ; chiffres de la maquette fictifs.

### Space : widgets
- Widgets **déplaçables** (boutons ‹ ›, ou glisser l'entête sur un autre widget pour échanger). Les Spaces de type Design masquent ces contrôles.
- Widget Navigateur : un **menu déroulant** de tailles d'écran (Adapté au widget par défaut, Ordinateur 1440, Portable 1280, Petit portable 1024, iPad 768, iPad mini 744, iPhone 14 Pro Max 430, iPhone 14 390, iPhone SE 375, Android 360, Petit mobile 320), par Space.

### Vault, outils, stockage, monitoring
- **Connexions fusionné dans le Vault** : plus de rubrique Connexions. Le Vault propose « + Accès à un outil du Store » (panneau « Ajouter un accès à un outil » : étape 1 outil du Store, ou serveur MCP) ; chaque secret affiche des pastilles d'outil (GitHub·Code, Grafana·Monitoring, Stripe·Paiement…).
- **Stockage** : dans Réglages (onglet Stockage).
- **Monitoring** : schéma d'architecture + sources branchées (alimentées par les accès Vault de type monitoring), bouton « + Ajouter un accès monitoring ».
- Portées du Vault retenues pour la tranche démo : voir `ACROM_HARNAIS_ET_DEMO.md` §4.

### Réglages
- Onglets : Compte, Équipe, Stockage, Abonnement.
- **Localisation** (Compte) : pays (France, Sénégal, Autre UE, Royaume-Uni, États-Unis, Autre), ville ; règles affichées selon le pays (fuseau, données personnelles, droit applicable, TVA, hébergement, mentions légales). **Les textes juridiques de la maquette sont des brouillons, à faire valider.**

### Non validé (ne pas considérer comme décidé)
- Modèle de droits (équipe, classes, invitations, écran Membres, protection) : maquetté, **à valider** avant d'être écrit en §14.
- Qui peut voir ou modifier Brief, Vault et Stockage.
- Bridges : hors V1, tranché dans `ACROM_DECISIONS_V1.md` (la rubrique « Liens » n'est pas un Bridge).
