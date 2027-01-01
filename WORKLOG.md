# Journal des décisions

À remplir au fil du projet.

## ADÈS, OS agentique (22 déc. 2026)

- ACROM adopte le nom ADÈS. Le moteur d’orchestration reste au cœur de l’OS agentique. `ades-agents` est le nom proposé pour le dépôt.
- La [nomenclature](Architecture/nomenclature.md) documente six responsabilités et leurs frontières. Les outils mentionnés restent des pistes. Le renommage public préserve les contrats et la compatibilité des installations.

## Auto-hébergement en Docker Compose

- **Quoi** : `docker compose up -d` lance une porte (Better Auth), un lanceur (seul à voir le socket Docker) et un conteneur par personne.
- **Pourquoi un conteneur par personne** : ça donne le multi-utilisateur et l'isolation des agents et du terminal sans réécrire l'app, qui reste mono-utilisateur.
- **Écarté** : ajouter un `user_id` partout dans l'app (le terminal aurait continué à partager la machine) ; donner le socket Docker au service exposé.

## Collaboration et abonnement ChatGPT en auto-hébergé

- **Quoi** : premier compte = niveau ONE ; équipes (un conteneur partagé par équipe) ; abonnement ChatGPT connecté par `codex login --device-auth`.
- **Pourquoi un conteneur par équipe** : le terminal donne accès à tout le conteneur, donc ce qui est partagé doit vivre à part de ce qui est privé. Partager un projet depuis l'espace personnel aurait ouvert le Vault et les fichiers du propriétaire.
- **État partagé** : fusion à trois voies côté serveur (`proto/merge.ts`). L'enregistrement en bloc de la démo faisait effacer le travail de l'autre.
- **Écarté** : niveaux TWO/THREE par projet ou par Space, à appliquer côté serveur route par route avant de les promettre.

## Backend FastAPI + LangGraph (17 déc. 2026)

- **Quoi** : tout le backend réécrit dans `apps/api` (FastAPI, missions en LangGraph, SQLite). L'interface Nuxt est compilée en statique et servie par FastAPI. Docker lance ce backend ; Infisical auto-hébergé passe dans un fichier compose optionnel.
- **Pourquoi** : un seul langage pour l'API et les agents ; LangGraph apporte la reprise après redémarrage et l'attente d'une validation humaine (`interrupt`).
- **Écarté** : NestJS + CrewAI (deux services, deux langages) ; LangGraph en TypeScript (écosystème en retard) ; Go ou Rust pour le backend (le temps est passé à attendre les modèles).
- **Décidé avec Cherif** : un Space = un dossier ; Vault Infisical Cloud par défaut ; le Store est un service cloud ; bureau (Tauri) et mobile (Flutter) plus tard.

## Tests de sécurité standardisés (18 déc. 2026)

- **Quoi** : `docs/SECURITY-TESTING.md` — couverture OWASP Top 10:2025, outils (Bruno, Trivy, ZAP, Cosign, Toxiproxy, SonarQube…), méthodologie 4×4 RSC (classer chaque route publique/privée/restreinte, tester 400/401/403/404 sur les privées et restreintes), Quality & Security Gate, feuille de route d'intégration.
- **Pourquoi** : le repo de base n'avait aucune méthode de vérification de sécurité reproductible. Un outil présent ne garantit pas la couverture d'un risque : chaque exigence doit avoir un contrôle, un test ou une preuve.
- **État** : branché dans la CI (`ci.yml`) : 4×4 RSC (Bruno, généré depuis l'OpenAPI et `routes.yml`), Trivy, ZAP, k6, Toxiproxy, SonarQube (si token), Cosign (branche par défaut), Dependabot, `check-security.mjs` (exigences ASVS avec preuve + modèle de menaces), job `gate-securite`. Vérifié en local : 4×4 RSC (109/109, et il casse bien quand on retire une protection), `check-security`, pytest. **Non exécutés avant la CI** : Trivy, ZAP, k6, Toxiproxy, Cosign (Docker local en panne).
- **Corrigé au passage** : un fichier absent renvoyait 400 ; il renvoie 404 (`raw`, `preview`, `table`, `text`, `html`, `artefact`).
- **Piège** : `api-lib.sh` doit lancer l'API avec `exec`, sinon le processus survit au script et un test suivant parle à l'ancien serveur.
- **Conception** : skill `security-tests` et étape 4 de `app-spec` ; une exigence sans preuve fait échouer la CI.
- **Décidé avec Cherif** : la méthode vaut pour le repo de base et pour tous les projets qui en dérivent.
- **Première CI réelle (PR #8)** : 4×4 RSC, ZAP, k6, Toxiproxy et la conception ont passé du premier coup. Trivy a trouvé de vraies failles, corrigées : lockfiles de `.docsite` (vite forcé en 6.4.6 par `overrides`, le site se construit toujours), `mcp-servers/figma` et `secrets-sync` (`npm audit fix`, zod 4 pour figma), 18 paquets Debian de l'image (`apt-get upgrade` dans le Dockerfile), Terraform GitHub (`vulnerability_alerts = true`).
- **Exception en attente de validation** : `GHSA-mrhx-c7xc-m3w5` (zod 3 figé par `@infisical/sdk@3`) dans `.trivyignore`, expire le 2027-03-18. Le seul correctif proposé est un retour en arrière de l'SDK.
- **Limite des sujets de commit** : `check-commits.sh` refuse plus de 100 caractères après le `: ` (un commit de la PR #8 a dû être reformulé).
- **SonarQube** : retiré de la CI. Le compte SonarQube Cloud est relié à GitHub par son application (analyse automatique, sans token) ; une analyse par la CI serait refusée en parallèle. À faire : vérifier que le projet est analysé et exiger son contrôle dans la protection de branche.
- **Dépendances Python verrouillées** : `apps/api/requirements.lock` (empreintes, généré par `pip-compile --generate-hashes --strip-extras -o requirements.lock requirements.txt`) est utilisé par la CI de sécurité avec `--require-hashes`. À régénérer quand `requirements.txt` change (SonarQube S8544 l'exige ; Dependabot ne met pas ce fichier à jour). Récupération des problèmes Sonar : par l'API (`/api/issues/search`) avec le token rangé dans Infisical, sans copier-coller.

## Mémoire du projet, orchestrateur, références dynamiques (19 déc. 2026)

- **Quoi** : `apps/api/acrom` gagne `memory` (recherche du projet pour TWO et THREE, sans service externe), `orchestrator` (plan par étapes, remise des données entre Spaces, étapes indépendantes en parallèle), `reactive` (ce qu'une mission a lu ; si la source change, ce qui en dépend est « à revoir »), `refs` (`{{chemin#fact}}` et `{{space:fichier}}` : la valeur ou le fichier d'aujourd'hui, jamais recopié), `graph` (dépendances entre Spaces), `ingest` (valeurs repérées dans les fichiers donnés à TWO), `learn` (apprentissages par Space : relevés, relus par un autre agent, validés par la personne), `conflict` et `obsolete`.
- **Un fact n'est un fact qu'une fois confirmé** : ce qu'un agent écrit ou repère reste `en-cours` ; la personne, ou un agent qui n'est pas le producteur, le confirme. Une autre valeur proposée pour un fact confirmé attend sa confirmation, la source de vérité ne bouge pas. Un fact retiré n'est plus servi et ses références apparaissent comme cassées.
- **Pas de seuil de durée** : l'obsolète se repère par un fait précis (valeur plus récente ailleurs, source changée, lien ou référence cassés), jamais parce qu'un élément est « vieux ». Écarté : « inutilisé depuis 30 jours », « brouillon de plus de 30 jours » (arbitraires, un brouillon est un état normal).
- **Pas de plafond de parallélisme ni de « un Space à la fois »** : avant de lancer une tâche, on regarde si une tâche semblable tourne déjà dans ce Space (on ne la refait pas) ou si elle écrit le même fichier (on attend). `ACROM_PARALLEL` n'existe que pour un fournisseur de modèle qui limite les appels simultanés.
- **Interface** : la barre d'artefact (`ArtefactBar.vue`) affiche le statut de chaque fact (« à confirmer », « proposé »), des boutons Confirmer / Refuser, et un bouton « À revoir (n) » qui liste ce qui attend la personne dans le Space. Rien d'autre n'a changé. Ajout hors maquette, demandé par Cherif.
- **Limites connues** : vérifié avec un modèle scripté, pas avec un vrai modèle ; recherche sémantique seulement sur les fichiers ; pas d'export PDF des documents à références ; l'interface n'a pas été vérifiée visuellement (composant compilé, pas rendu).


## OneBot, points de restauration et voix (19 déc. 2026)

- **OneBot** (`onebot.py`) : ONE en mode « Agir / Simuler / Guider », activé et coupé par la personne seule (routes réservées à la page). Il lit une carte de la fenêtre d'ADÈS (Spaces, fichiers, facts), répond en commandes JSON d'une ligne (`open`, `read`, `write`, `set_fact`, `run`, `ask_two`, `trash`, `snapshot`, `prepare`), chacune vérifiée puis tracée en mission fille. Les garde-fous sont dans le code : cible dans la carte et relue avant d'agir, données balisées non fiables, validation pour supprimer / sortir d'ADÈS / Space protégé, commande répétée ignorée, arrêt d'urgence (bouton et Échap deux fois), simulation, mode guide. Ce qu'il propose comme fact reste « à confirmer ». Il ne restaure pas, ne s'active pas lui-même, ne touche à aucun secret.
- **FIVE** : seule la question du risque est branchée, par une règle hors ligne. Un modèle de décision peut s'y ajouter (`onebot.five`) : réponse inutilisable = la personne décide ; trop lent = la règle seule ; le plus sévère gagne. Aucun modèle FIVE n'est connecté (Jev et Laya restent à tester).
- **Points de restauration** (`timemachine.py`) : Projet entier ou un Space ; manuel, régulier (une semaine, `ACROM_SNAPSHOT_DAYS`), automatique (activation de OneBot, avant une suppression), « avant restauration ». Les fichiers sensibles (`.env`, clés) n'y entrent pas et ne sont pas écrasés. Une restauration est une mission TWO (Projet) ou THREE (Space). Durée de conservation : non décidée, rien n'est supprimé.
- **Voix** (`voice.py`) : le son est transcrit par le modèle que l'administrateur choisit, au format de transcription d'OpenAI (`ACROM_STT_URL`, `_MODEL`, `_KEY`, `_LANG`) : Whisper en local (whisper.cpp, faster-whisper-server), Groq, OpenAI. Sans configuration, dictée du navigateur. Aucune redirection suivie ; l'interface dit si le son reste sur l'ordinateur. La voix de réponse reste celle du système.
- **Écartés** : Wispr Flow (payant, fermé, dicte dans tout le système : hors décision « pas de voix côté système »). Aucun code de Freefall n'est utilisé.
- **Interface** : un bouton « OneBot » en bas à droite (panneau Parler / Points de restauration, bouton Arrêt toujours visible quand il est actif). Ajout hors maquette, demandé par Cherif.
- **Pas fait** : créer ou supprimer un Space par OneBot (l'état des projets vit dans le navigateur) ; utiliser un secret par droit d'usage ; mode mains libres ; vérifié avec un modèle scripté et un faux serveur Whisper, pas avec un vrai modèle.


## Dix types de Space et protection par réglage (19 déc. 2026)

- **Décision de Cherif** : il n'y a pas de type Légal ni Finance. Ce sont des Spaces de type Office. N'importe quel Space, fichier ou fact peut être protégé en lecture, en écriture ou les deux. Les dix types : Office, Knowledge, Coding, Design, Image, 3D, Movie, Audio, Communication, Custom (`spacetypes.py`). Anciens noms lus comme : Administratif, Legal, Finance, Write = Office ; Graphic = Design ; Mail, Comms, Marketing = Communication ; Build = Coding ; Data = Custom.
- **Protection** (`protection.py`, table `protection`) : lecture protégée = invisible des autres Spaces (recherche, références, plans) ; écriture protégée = rien ne devient stable (`artefacts.promote` refuse un agent), un agent qui change un fact protégé le propose, OneBot demande la validation. Le plus restrictif gagne (Space, fichier, fact). Seule la page règle la protection (`POST /api/ui/protection`, `restreinte+page`).
- **Compatibilité** : un Space créé avant ce réglage sous les types Legal ou Finance (ou dont la clé le dit) reste protégé des deux côtés tant que la personne n'a pas écrit un réglage. Écarté : réécrire les données existantes.
- **Interface** (ajouts hors maquette, demandés) : dix choix dans « Nouveau Space », deux cases dans l'onglet Specs, un bouton Protection dans la barre du fichier. Un type sans exemple d'agents ni de tâches reprend ceux du type le plus proche (`LOOK` dans la maquette).
- **Pas fait** : les outils visuels des types Image, 3D, Movie, Audio, Knowledge, Communication (au-delà de la boîte mail de la maquette) et Custom ; Engine SDK ; choix des moteurs (ONLYOFFICE, Blender, etc. : licences à vérifier). Les docs de référence (`CLAUDE.md`, `ACROM_UX_Spec.md`) parlent encore de « Spaces protégés (Finance, Legal) » : à réviser avec Cherif.

## Le Space Knowledge (20 déc. 2026)

- **Décision de Cherif** : un seul Space de type Knowledge par projet, créé d'office. C'est un Notion du projet, consultable depuis ADÈS, un moteur de type Obsidian (Markdown, liens, graphe). Il structure toute l'information : design, architecture logicielle, infos légales, lore (plusieurs rubriques possibles), réseaux et stats, changelog et historique. **Son contenu vient de la mémoire et des harnais des autres Spaces et du projet**, et son historique vient de l'historique des autres Spaces. Publier = générer une documentation VitePress avec une adresse à partager (design doc du brand harness, contrats d'interface). Un élément protégé n'est pas publié. Le menu Documentation du projet l'ouvre.
- **Collecte automatique** (Cherif : « c'est censé être automatique ») : elle part quand un Space finit un travail (`db.set_mission`) et quand un fichier passe en stable (`artefacts.promote`), sans mission s'il n'y a rien de nouveau. J'avais inventé un bouton « Mettre à jour » : retiré. Les liens de réseaux et les stats viennent des Spaces Communication, rangés dans « Réseaux et stats ».
- **Publier** (Cherif : choisir où au clic, et ADÈS peut fournir une adresse nativement) : deux cibles. « Adresse d'ADÈS » : le serveur rend les pages en HTML (markdown-it-py, HTML brut refusé, CSP stricte) à `/docs/<jeton>/…`, jeton aléatoire gardé par projet ; derrière Docker la porte laisse passer `/d/<espace>.<jeton>/…` sans connexion (GET seulement, espace vérifié, mêmes droits qu'à l'ouverture). Ces routes sont hors OpenAPI, donc hors collection Bruno : couvertes par des tests pytest. « Vercel » : `human.publish_docs`. Ajout de `markdown-it-py` et `mdurl` au fichier verrou, avec leurs empreintes.
- **Pas tranché** : à la création, ONE écrit encore SPECIFICATIONS, TECHNOLOGIES, DEPLOIEMENT et STACK dans le Space Knowledge (`projects.py`), ce qui contredit « ONE n'exécute rien ». Proposition : Space vide, THREE-Knowledge produit la documentation.
- **Écarté** : des pages de départ inventées (index, charte, API) ; plusieurs Spaces Knowledge.
- **Défaut corrigé** : protéger un Space en lecture après sa collecte laissait ses pages dans le Knowledge et dans la documentation publiée (vérifié par un test jetable). Maintenant : changer une protection relance la mise à jour du Knowledge, qui retire le bloc automatique des pages venues du Space protégé (le texte écrit à la main reste, la corbeille reçoit une page qui n'avait que le bloc), et la publication écarte ces pages même reprises à la main. Reste : une documentation déjà publiée avant la protection reste en ligne jusqu'à la republication.
- **Fait** : `knowledge.py` (collecte, sources VitePress par rubrique, publication), `wiki.py` (liens `[[…]]`, graphe), routes `knowledge/{graph,links,site,publish,published}`, `human.publish_docs` (Vercel, framework vitepress), table `docs_sites`, éditeur Markdown, bande Knowledge (bouton Publier, liens, graphe).
- **FIVE et SIX** (idée du 19 déc., branche `docs/decision-onebot-timeshot`, pas encore fusionnée) : SIX est le Worker, sans modèle, et il porte le nom de son Space (`SIX-Knowledge`) ; ses missions ont le niveau `six` et pour vérificateur le THREE du Space. FIVE est assignable dans le Store (niveau `five`) mais rien ne l'appelle encore : `onebot.five` n'est branché nulle part. Pas tranché : « jamais de saut » entre FOURTH, FIVE et SIX ; la collecte appelle SIX directement depuis THREE.
- **Pas fait** : Vercel essayé avec un vrai compte (réponse simulée), adresse d'ADÈS essayée de bout en bout derrière la porte Docker (le code de la porte est seulement vérifié à la syntaxe), retrait d'une documentation publiée, suggestion de fichiers à la frappe de `[[`. Interface vérifiée seulement par compilation des composants, pas rendue dans un navigateur.

## Application de bureau : Rust et Tauri (29 déc. 2026)

- **Décision de Cherif** : un vrai logiciel installé sous Windows, macOS et Linux, **écrit en Rust**. Pas d'Electron, pas de Python.
- **Écartés** : Electron avec le moteur Python embarqué (commencé, puis retiré à sa demande) ; une coquille Tauri lançant le moteur Python (garde Python).
- **Conséquence** : le moteur `apps/api` (environ 9 000 lignes, 83 routes) est à porter dans `apps/engine`. Mêmes adresses et mêmes fichiers de données ; une route pas encore portée répond 501. La version Docker reste en Python jusqu'à la fin du portage.
- **Détection** : on interroge l'outil officiel (`claude auth status`, `codex login status`) et on ne garde que le code de sortie ; aucun jeton lu. Antigravity : pas de commande connue, état « non vérifiable ». Binaire `agy` supposé, pas essayé sur une vraie installation.

## Portage du moteur, tranche agents (29 déc. 2026)

- **Fait** : modèles, chaîne TWO → THREE → FOURTH → vérification → FIVE, missions, facts, liens, « stable », protection en Rust.
- **LangGraph remplacé** par les mêmes étapes écrites dans le code, enregistrées après chacune dans la table `engine_missions` (reprise après coupure, attente d'une réponse). Une mission ouverte par le moteur Python ne se reprend pas dans le moteur Rust.
- **Claude Code comme modèle** : `claude -p` avec outils, MCP, réglages et commandes coupés ; alias par poids (opus, opus, sonnet, haiku). Codex garde le modèle par défaut du forfait, comme en Python.
- **Contrôle** : `apps/engine/parity.py` compare les deux moteurs (59 requêtes, missions comprises, faux Codex).

## Portage du moteur, fin des écrans courants (29 déc. 2026)
Mémoire, apprentissages, compétences, points de restauration, voix, OneBot, tableur, Word, PDF, aperçu, relecture et terminal sont portés.
- Office sans Python : `calamine` et `rust_xlsxwriter` pour Excel, `pdf-extract` pour le PDF, lecture et écriture Word par le moteur lui-même (les images d'un .docx réécrit ne sont pas reprises ; l'original est gardé).
- Coffre local : même format de fichier que le moteur Python (AES-256-GCM par la bibliothèque `aes-gcm`), les clés déjà saisies restent lisibles.
- Une sandbox Tartaros demandée (`ADES_SANDBOX_KEY`) n'étant pas portée, le terminal refuse au lieu de lancer la commande sur la machine.

## Clé de fenêtre du moteur de bureau (29 déc. 2026)
Le port local répondait à tout compte de l'ordinateur, terminal compris. L'application tire 256 bits au lancement, ouvre `/ouvrir/{clé}` et le moteur exige ensuite le cookie `HttpOnly; SameSite=Strict`. Les aperçus, isolés et sans cookie, passent par `/apercu/{secret}/`. Restent ouverts : `/api/health` et `/docs/{jeton}`.
L'envoi de l'image Docker vers ghcr.io n'a jamais réussi (403 ou « denied », même sous un nom neuf, avec `Packages: write`). Cause : le paquet existant n’était relié à aucun dépôt ; réglé en ajoutant `ades-agents` avec le rôle Write dans « Manage Actions access » du paquet.

## ADÈS Connect : une liste fermée d'actions à distance (31 déc. 2026)
Un appareil relié lit, discute, écrit et envoie des fichiers. Vault, terminal, envoi de mail, mise en ligne et suppression restent sur l'ordinateur : une clé volée ne doit pas ouvrir ces portes. Écarté pour l'instant : passkey et chiffrement de bout en bout (le tunnel Cloudflare voit le trafic, et l'écran le dit).

## Import des mots de passe du navigateur (31 déc. 2026)
Lecture directe sur Linux et macOS avec la clé que le système remet à la personne ; sur Windows et Firefox, la personne exporte et ADÈS supprime le fichier après import. Les valeurs ne reviennent ni à l'écran ni à un agent.

## Les agents font tout ce que la personne fait dans un Space (31 déc. 2026)
Décision de Cherif : l'orchestration n'a de sens que si les agents agissent seuls, envoi de mail compris ; ils ne demandent un « oui » que là où c'est nécessaire. Gardés : connexion aux sites sensibles, envoi à une adresse jamais donnée ni écrite (risque d'injection par un mail reçu), commandes qui détruisent, publient ou sortent sur le réseau (liste de motifs, pas un bac à sable). Ce que la personne a demandé est lu dans la base, jamais dans le texte d'une mission. Un workflow répété est figé tel qu'approuvé : s'il change, la répétition s'arrête.
Remplace pour le mail la règle « envoi réel validé par un humain ».

## ffmpeg installé par ADÈS (31 déc. 2026)
Demande de Cherif : ne rien installer à la main. ADÈS télécharge au lancement le binaire du paquet PyPI imageio-ffmpeg de son système (version figée, SHA-256 vérifié), sans droit administrateur. Écarté : winget, brew ou apt (absents ou demandant un mot de passe) ; ffprobe (les durées se lisent avec ffmpeg seul).

## Premier essai installé sur Windows (31 déc. 2026)
Retours de la personne : pas de logo au démarrage, écran des abonnements peu clair, « OneBot » disgracieux, fausses données. Dans la vraie application : écran de démarrage avec le logo, accueil refait (« Avec quelle IA ? »), Réglages réduits à ce qui marche (les onglets Abonnement, Équipe, Stockage et la Localisation n'enregistraient rien de réel : retirés, la maquette les garde), bouton OneBot remplacé par « Laisser ONE agir » dans le menu du projet.

## Accueil animé et interactif (31 déc. 2026)
La page unique « Avec quelle IA ? » était jugée trop serrée et sans vie. L'accueil a quatre étapes : logo animé (des points se rassemblent, puis le logo prend son volume), détection réelle (abonnements et modèles Ollama), ajout d'une clé API ou d'un modèle local (`POST /api/ui/onboard` : la clé est contrôlée, rangée au Vault, et un modèle doit répondre), puis récapitulatif. Sans abonnement, le modèle ajouté sert les niveaux ONE à FOURTH ; avec un abonnement, rien ne change (pas de passage à un modèle payant sans choix). Pour essayer l'écran sans compiler : un aperçu à données d'exemple est généré à partir de `welcome.html`.

## Accueil, deuxième retour (31 déc. 2026)
Animation fidèle au logo (trois cubes transparents au contour violet, les cinq traits exacts, puis les cubes deviennent les hexagones) ; le logo voyage jusqu’en haut. Une seule page pour les IA (abonnements, modèles locaux, clés API), puis une barre de progression. Sélecteur FR/EN sur l’accueil (`ades-lang` dans le navigateur, textes dans `TEXT` de `welcome.html`). Reste à traduire : l’application elle-même, encore en français seulement.

Animation retenue (version C) : cubes, puis cinq traits en même temps (trois depuis le centre, deux sur les côtés), puis les traits s’épaississent jusqu’au logo exact. Les versions A et B restent dans l’historique Git.

Accueil, étape 2 : les trois abonnements, une carte « Autre modèle » (clé API par liste déroulante, ou modèle sur l’ordinateur avec téléchargement par Ollama, POST/GET /api/ui/pull), « Continuer » fixé en bas.

Essais rapides : `tester.cmd` (Windows) lance le moteur depuis les sources et ouvre le navigateur ; l’installateur n’est compilé qu’après validation.

Référentiel de ONE (apps/engine/referentiel/, trois YAML fournis par Chérif, copiés tels quels). space-types.yaml est branché : ONE écrit un manifeste, le serveur le vérifie (inconnu refusé, Knowledge d’office), les Spaces en découlent, et « Générer le projet » exige un objectif et au moins un besoin reconnu. mission-types.yaml et six-tools.yaml ne sont pas encore branchés dans le moteur Rust, malgré leur en-tête (écrit pour le moteur Python).

Fiche projet (apps/engine/referentiel/fiche-projet.yaml), demandée par Chérif : ce que ONE doit savoir avant de créer ou d'importer un projet. Elle se remplit depuis la conversation, les pièces jointes, les liens et les notes du dossier ; le serveur refuse la création tant qu'un champ obligatoire manque ou que la personne n'a pas validé. Les types de Space découlent des besoins cochés (vérifié côté serveur). La fiche devient le Brief (Réglages) et est transmise à TWO, THREE et FOURTH : avant cela les agents ne lisaient pas le Brief du projet. Déterministe : champs, contrôles, barrière, choix des types. Non déterministe : ce que le modèle extrait et rédige, d'où la relecture par la personne.

Fiche projet 0.2.0 (choix de Chérif) : ajout des instructions du harnais, des configurations (noms de comptes seulement, une valeur de clé est refusée) et du contexte métier. Autonomie « Prudent » : le moteur impose la validation humaine de chaque mission.

Fiche projet 0.3.0 (Chérif : « trop de questions si la personne n'a pas les réponses ») : deux niveaux. Minimum pour créer : nom, ce que c'est, objectif, ce qu'on veut faire, nouveau projet ou activité existante (alors site et société, « aucun » accepté). Tout le reste est facultatif, marqué « À compléter » dans le Brief ; les agents le demandent quand une mission en a besoin. ONE lit le site donné (accueil et jusqu'à 4 pages de présentation) et cherche la société dans l'annuaire officiel recherche-entreprises.api.gouv.fr (préféré à societe.com, qui n'offre pas d'accès libre aux programmes) : le nom de la société part vers ce service. Reste à faire : ONE ne relance pas de lui-même après la création.

Relève par TWO (Chérif : « un peu comme Dot ») : après la création, TWO écrit de lui-même dans le chat du projet (accueil, nouvelles des missions, une question à la fois). Moment et contenu calculés par le moteur, sans appel de modèle : pas de coût, pas de dérive. Limites : nouvelles au plus toutes les 15 min, question seule au plus une par jour, jamais de relance tant qu'une question reste sans réponse, « plus tard » et « arrête les questions » respectés. TWO range les réponses dans la fiche (outils save_project_info, skip_project_info, pause_questions). Il ne lance pas de mission de lui-même.

Dans un projet, c'est TWO qui agit (Chérif) : le bouton « Laisser ONE agir » et son panneau (OneBot.vue : agir, simuler, guider, points de restauration) sont retirés de l'écran ; les routes du moteur restent. ONE ne sert qu'à créer le projet. Nouvelle rubrique « Automatisations », au compte (tout voir) et au projet (ajouter : toutes les heures, chaque jour, chaque semaine, ou quand une page web change) : TWO reçoit la consigne et répartit entre les Spaces. Une consigne ne part pas tant qu'une question attend une réponse. Rien ne tourne quand l'application est fermée.

Mise à jour en chaîne (Chérif : « quand un fact est modifié, tout ce qui en dépend doit avoir de nouvelles tâches »). Avant : les dépendants passaient « à revoir » et il fallait demander à TWO ; la suppression d'un fichier ou d'un fact ne propageait rien. Maintenant : changement ou suppression d'un fact, suppression d'un fichier, nouvelle version stable → après 20 s de calme, le moteur crée une mission TWO et une tâche par artefact dépendant, dans l'ordre, et le dit dans le chat. Garde-fous : rien pendant qu'un agent travaille ou attend une réponse ; Spaces protégés laissés à la personne ; 3 mises à jour au plus par artefact et par heure. Limite : la dépendance n'est connue que si elle a été lue par une mission, liée ou citée ; un fichier modifié à la main ne propage qu'une fois validé.

## Écarts documentation / code (1er janvier 2027)

- **Fait** : `required_info` est injecté à chaque mission d'un Space (`required.rs`, par nom, sans recherche approchée) et ses sources vont dans `inputs`, donc dans la reprise en chaîne ; THREE peut en ajouter (`require_info`, table `space_needs`). `mission-types.yaml` donne la limite de reprises, `missions.trigger` et `missions.family`, et une mission finie ne repart plus ; `six-tools.yaml` donne `check_ref`. Liste tenue dans `docs/ECARTS.md`.
- **Écarté** : imposer toute la machine à états de `mission-types.yaml` d'un coup (les statuts sont lus par l'interface) ; retrouver une information obligatoire par ressemblance (le document la veut déterministe) ; remettre Documentation, Monitoring et Revue de code au menu sans l'accord de Chérif.

## La documentation, c'est le Space Knowledge (1er janvier 2027)

- **Décidé par Chérif** : pas de page Documentation ; Monitoring et Revue de code plus tard, dans le Space Coding. Les trois écrans de la maquette sont retirés.
- **Fait** : note `Accueil.md` tenue par la collecte (liens vers toutes les notes non protégées) ; `components/editors/wiki.ts` répare ce que TipTap réécrivait (liens, renvois, repères `auto`) ; un clic sur un lien ouvre la note.
- **Écarté** : ajouter les liens dans chaque note générée (une page d'entrée suffit et reste lisible) ; remplacer TipTap.

## 2027-01-01 — Colonne vertébrale de la création et visite guidée

- **Spaces calculés par le code** depuis les besoins de la fiche (`creation_criteria`), annoncés avant la création ; le modèle les nomme, il n'en ajoute ni n'en retire. Écarté : le laisser composer la liste puis la contrôler (il pouvait échouer deux fois et bloquer la création).
- **Fiche** : formats vérifiés par le serveur (site, SIREN, domaine), définition JSON Schema par champ partagée avec le formulaire, historique `sheet_log` avec statut (dit, trouvé, conseillé, inconnu).
- **Visite guidée** par un curseur dessiné dans l'application, sur un scénario écrit (`apps/demo/proto/tour.ts`) : sans modèle, donc exacte, gratuite et hors ligne. ONE présente l'application, TWO le projet, THREE le Space. Un clic de la personne la met en pause.
- Corrigé : tant qu'aucun projet n'existait, l'application ne relisait pas ce que le serveur avait gardé.
- Reste : guidage des champs difficiles (domaine, RGPD, rentabilité), plan intérieur et règles d'écran par type de Space.

## 2027-01-01 — Créer un projet sans ONE

- La création ne dépend plus de ONE : « Remplir la fiche moi-même » et « Importer un projet existant » n'appellent aucun modèle (vérifié : zéro requête). ONE reste une aide, pas un passage obligé.
- L'import crée un Space par besoin de la fiche et par sorte de fichiers trouvée, au lieu de cinq Spaces fixes. Un projet fait à la main n'est pas prérempli ensuite par ONE.

## 2027-01-01 — La création à la main a sa page

- Décision de Chérif : la création sans ONE ne se fait pas dans la conversation avec ONE. Page Projets : « Créer avec ONE » ou « Créer à la main », chacune avec sa propre fiche.
- L'import manuel est retiré de l'écran pour l'instant (le moteur le permet toujours). L'apparence de la page sera travaillée plus tard.

## 2027-01-01 — Suivre les changements en direct

- Chérif doit voir et essayer ce qui change, pas seulement le lire. `suivre.cmd` (scripts/suivre.ps1) affiche les nouveautés poussées, reconstruit et relance ADÈS tout seul ; il reste à recharger la page. Testé avec PowerShell 7 sous Linux, pas encore sous Windows.
