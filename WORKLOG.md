# Journal des décisions

## Fiches des choses réelles (2 janv. 2027)

- **Quoi** : un artefact n'est plus seulement un fichier. Un client, une facture, un devis ou une assurance a sa fiche (`client_…#adresse`), lue sans modèle par `apps/engine/src/records.rs`, ou écrite à la main en JSON ou en Markdown. Un fact est une valeur, date de fin comprise.
- **Pourquoi** : la question « l'adresse de ce client » ne doit dépendre ni d'un fichier ni d'un agent.
- **Comment** : la table `records` garde ce que chaque document dit ; la valeur en vigueur s'en déduit (la plus récente). La fiche est une ligne d'`artefacts` au chemin caché, donc historique, confirmation, renvois et protection servent tels quels.
- **Émis = figé** : un document envoyé, payé ou signé garde ses valeurs. Seuls les documents marqués « brouillon » suivent le client ; un état inconnu ne bouge pas.
- **Écarté** : rattacher deux clients sur leur seul nom (risque de mélanger deux personnes) ; prendre les coordonnées hors du bloc client (ce sont souvent celles de l'émetteur) ; lire un sommaire qui cite des factures (essai réel : faux positif).
- **Référence** : `docs/SYSTEME.md` garde les règles et l'ordre de construction, amélioration du système comprise.

## Licence AGPL-3.0 (2 janv. 2027)

- **Quoi** : le dépôt est sous AGPL-3.0. Une version modifiée, même proposée en ligne, doit publier son code.
- **Pourquoi** : garder le produit ouvert tout en empêchant une copie fermée vendue en service. Le détenteur des droits peut assouplir plus tard, pas l'inverse.
- **Écarté** : MIT et Apache-2.0 (copie fermée permise), BUSL (pas une licence open source, alors que le site dit « open source »).

## Orphée et l'installateur Windows (2 janv. 2027)

- **Quoi** : le mode pilote s'appelle « Orphée » (celui dont la voix ouvre les portes des Enfers). Ce n'est pas un agent de plus : TWO ou THREE garde son nom sur le pointeur.
- **Écarté** : « Charon », déjà pris par la répartition des missions.
- **Installateur** : habillé par les réglages de Tauri et un fichier `apps/desktop/windows/habillage.nsh`, sans copier le modèle de Tauri. Écarté : un modèle complet à nous, à reprendre à chaque version de Tauri.
- **Illustration des six agents** : retirée de la documentation à la demande de Cherif.

## Interface en anglais (2 janv. 2027)

- **Quoi** : l'interface reste écrite en français ; sur un ordinateur réglé dans une autre langue, `apps/demo/proto/lang.ts` la traduit à l'affichage d'après `en.txt` (« français = anglais »).
- **Pourquoi** : une seule source de texte, aucun composant réécrit, et pas de réglage ajouté à l'écran.
- **Garde-fou** : un test vérifie que chaque bouton qui engage la personne (supprimer, envoyer, publier…) est aussi reconnu en anglais par le mode pilote.
- **Écarté** : une bibliothèque de traduction avec des clés, qui obligeait à reprendre la cinquantaine de composants et la maquette.
- **Limite** : les messages du moteur Rust et les pages que SIX range dans Knowledge restent en français.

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

## 2027-01-01 — Écrans revus après essai

- **Créer à la main** : retiré de l'interface pour l'instant, un projet se crée avec ONE. Le moteur garde `manual`.
- **Fil d'Ariane** : toujours affiché, à partir de « Projets » (« Projets / Atelier / Space »). Remplace la règle du §16 de la spec UX (pas de fil sur les pages racine, départ au nom du projet).
- **Space Design** : plus de panneau à droite, il doublait le chat de THREE. Une barre en haut du plan sert l'élément choisi ; « Prototype » est un mode de cette barre ; le détail et le CSS s'ouvrent par « Réglages ». Remplace « panneau de propriétés à droite » du §5 de la spec UX.
- **Space Knowledge** : le graphe des notes est l'écran d'accueil du Space.
- **Lecture d'une note** : modèle Notion. Le menu « ··· » en haut à droite porte le reste (validation, versions, facts…), plus de panneau sous la page ; la mise en forme apparaît à la sélection. Un renvoi `{{fichier#valeur}}` affiche la valeur, son écriture revient sous le curseur.
- **Space Knowledge sans widgets** : la note ou le graphe tient toute la place, comme Obsidian ou Notion. Un onglet garde une note. Le graphe a son entrée dans l'explorateur. À la place de « + Widget » : « Publier », puis « Voir », « Partager » et « Mettre à jour » dès qu'une note a changé. Remplace, pour ce type, les widgets du §5 de la spec UX.
- **Seuls Coding, Office et Custom ont des widgets** (décidé par l'utilisateur) : Knowledge, Communication, Image, 3D, Movie et Audio montrent ce qui est ouvert en pleine page, sous leurs onglets ; Design garde sa maquette ; la messagerie n'a pas d'onglets, elle est un seul écran. Une seule liste, `isPlein`, dans `design/Acrom.dc.html`. Remplace le tableau des widgets du §5 de la spec UX.
- **Space Coding : où est le code** : au-dessus des fichiers, plus dans le widget IDE. On y lit la machine (cet ordinateur ou le serveur), le dossier cloud relié, le dépôt, la branche et le nombre de fichiers pas encore envoyés. La branche s'affiche aussi chez THREE, à droite de « Élément », avec le même état (`proto/repo.ts`). THREE et FOURTH reçoivent la même information (`code_place`). Rien ne part vers le dépôt sans « Envoyer ».
- **Une branche par mission** : quand un dépôt est relié, THREE ouvre `acrom/<mission>` en confiant le travail à FOURTH, depuis l'état actuel du Space, et le travail y est enregistré à la fin. C'est une règle du code, pas un choix du modèle. Les agents n'écrivent donc jamais sur `main`. L'envoi et la fusion restent à la personne. Pendant qu'une mission écrit, changer de branche, récupérer et envoyer sont refusés. Deux missions simultanées du même Space partagent une branche : elles ont les mêmes fichiers. Écarté : un dossier par mission (worktree), car l'écran et les agents ne verraient plus les mêmes fichiers.
- **Vault en deux carrés** : « Secrets » (Ajouter : écrire, en coller plusieurs, fichier .env) et « Identifiants de connexion » (Importer mes mots de passe, Ajouter). Les filtres Tout / Secrets / Identifiants / Mots de passe navigateur disparaissent : les carrés les remplacent. Là où aucun navigateur n'est accessible (version web), l'import passe par le fichier exporté.
- **Importer des mails (Space Communication).** Depuis les dossiers de Thunderbird sur l'ordinateur, choisis par la personne, ou un fichier `.eml` / `.mbox`. On lit les fichiers de mails, jamais les mots de passe ; 200 derniers mails par dossier ; un mail déjà là n'est pas doublé ; un mail importé ne déclenche aucune automatisation.
- **Importer un projet Figma (Space Design).** Par son lien, avec un token rangé dans le Vault (`FIGMA_TOKEN`) que seul le moteur utilise. Le module Figma et le fichier `.figacrom` restent, pour qui n'a pas de token.
- **Sculta fabrique les modèles du Space 3D** (MIT, Rust ; three.js reste l'affichage). THREE et ses agents écrivent un script `nom.sculta`, le modèle sort à côté en `nom.glb` (et .stl, .3mf, .step, .obj, .usdz sur demande) ; la personne modifie le script et le modèle se refait à l'enregistrement. Programme à part plutôt que bibliothèque Rust liée au moteur : le projet a moins d'un mois, on doit pouvoir le remplacer. Version 0.6.0 figée, empreinte vérifiée, téléchargée au premier modèle ; lancé sans accès aux fichiers (`--no-fs`), sans les variables de la machine, arrêté après 2 minutes. Ne fait pas d'animation.
- **Studio son (Space Audio)** : pistes, volume, gauche/droite, sélection sur l'onde, coupe, effets, export. Onde dessinée par nous et Web Audio : wavesurfer.js, essayé, est retiré, il ne gère qu'un son à la fois.
- **Studio vidéo (Space Movie)** : disposé comme CapCut, à la demande de l'utilisateur : barre à icônes et médias à gauche, grand lecteur avec barre flottante sur la sélection, réglages sur son bord droit, timeline dessous. Seules les fonctions qui existent ont un bouton. Un plan se pose où on le lâche : `gap` (secondes de noir avant le plan) est lu par l'écran et par le rendu. Tous les curseurs d'ADÈS passent par `Slide.vue`. Un seul format, `.montage.json`, pour la personne, les agents et le rendu FFmpeg : l'aperçu et l'export donnent la même image. Ouvrir une vidéo ou un son ne le modifie pas ; la première retouche crée `<nom>-retouche.montage.json`. Un titre suit son plan et raccourcit avec lui.
- **Atelier 3D (Space 3D)** : les nombres du script Sculta deviennent des curseurs, avec matières, vues, mesures, modèles de départ et export. Le script reste la source ; l'onglet Code le montre.
- **Raccourcis classiques dans Design** : copier, couper, coller, dupliquer (Ctrl+D, ou Ctrl / Alt / les deux + glisser), Ctrl+L verrouiller, Ctrl+G grouper, ordre, alignement, zoom, annuler. Sélection à plusieurs, guides, dégradés réglables sur le plan et gardés à l'export SVG et à l'import Figma et XD. Movie, Audio, 3D et Image ont aussi les leurs.
- **Les fichiers Photoshop s'ouvrent dans Image** avec ag-psd (MIT) : calques à montrer ou masquer, mêmes retouches, copie enregistrée en `.psd` avec ses calques. Les groupes sont dépliés ; masques et effets ne sont pas redessinés, donc l'image finale de Photoshop reste affichée tant qu'aucun calque n'est changé.
- **Éditeur de Knowledge : le meilleur de Notion et d'Obsidian.** La page mise en forme de TipTap reste ; on ajoute le menu `/` et les cases à cocher (Notion), la liste des pages en tapant `[[` et le collage de Markdown (Obsidian). Le fichier reste du Markdown. Écarté : CodeMirror + PurrMD, qui aurait remplacé la page mise en forme par du code Markdown.
- **Graphe des notes par force-graph** (MIT) à la place du placement maison ; mêmes gestes, mêmes couleurs, notes toujours accessibles au clavier.
- **Mots de passe du navigateur** : proposé dans le projet, plus dans Coding. Un bouton « Autoriser » ; sur Windows, ADÈS ouvre la page d'export du navigateur, puis repère, importe et supprime le fichier tout seul.
- **Écarté** : lire directement les mots de passe de Chrome, Edge ou Brave sur Windows. Ils sont chiffrés pour que seul le navigateur les lise ; passer outre est la technique des logiciels voleurs de mots de passe, et un antivirus bloquerait ADÈS.
- **Widgets d'un Space : la place se partage toute seule.** Un widget prend tout, deux se placent côte à côte, trois donnent une grande colonne et deux cases ; le partage se refait à chaque ajout ou retrait. Élargir un widget rétrécit son voisin. Raccourcir, réduire ou agrandir fige les tailles jusqu'au prochain ajout ou retrait.
- **Signatures de mail** : un fichier par signature dans `Signatures/`, lisible par les agents. Elle se place avant le message cité. « Répondre à tous », et réponses rangées dans le même fil (`In-Reply-To`).
- **Mode pilote** : un clic sur la tête de TWO ou de THREE, on lui parle, il pilote l'écran (`Pilot.vue`, `proto/pilot.ts`, `pilot.rs`). Le modèle reçoit la liste des éléments affichés, pas une image : moins cher, et les champs de mot de passe n'y figurent pas. Envoyer, publier, supprimer ou valider attend un « oui », imposé par l'interface et non par le modèle. Un clic de la personne l'arrête. Chaque demande est une mission de l'Historique. THREE reste dans son Space. La tête quitte la conversation, descend, et y retourne quand on ferme.
- **Widget Navigateur : un vrai navigateur** (`live.rs`, `LiveWeb.vue`). Chrome ou Edge de la machine tourne sans fenêtre, un par Space, avec son propre profil ; son image s'affiche dans le widget, la souris et le clavier y vont. L'agent y clique et y remplit les champs par de vrais événements, comme Playwright. Envoyer un formulaire attend un « oui » ; un mot de passe ou une carte n'est ni lu ni rempli par l'agent. Ce navigateur n'atteint ni les fichiers de la machine, ni l'interface d'ADÈS. Écarté : le cadre (iframe), où un autre site est intouchable et souvent refusé ; Playwright lui-même, qui ajoutait Node et un navigateur à télécharger. Limite : un site peut refuser un navigateur automatisé, et on ne contourne pas ses contrôles.
- **Dictée sur l'ordinateur**, à la manière d'OpenWhispr (`whisper.rs`, `Dictee.vue`) : whisper.cpp et le modèle « small » (200 Mo), installés à la première parole, versions figées et empreintes vérifiées, téléchargement repris s'il est coupé. La voix ne sort pas de la machine. Ctrl + Maj + Espace dicte dans n'importe quel champ d'ADÈS. En attendant l'installation, et sur Mac (pas de programme publié), la dictée du navigateur. Écarté : embarquer OpenWhispr, qui est une application Electron à part ; dicter hors d'ADÈS, qui demande l'application de bureau.
- **Page Agents : TWO, puis une grille des Spaces.** Un clic sur un Space montre dessous sa hiérarchie (THREE, FOURTH, FIVE et SIX). La rangée de chefs d'équipe est retirée. Chaque agent ouvre sa fiche, où l'on change son modèle : ordre de choix = modèle de la conversation, modèle de cet agent (`agent_models`), niveau dans le Store, défaut.
- **Historique : un bouton « i » par ligne** donne dates, durée, boucles, agent qui a fait, agents qui ont évalué (modèle et skills) et critères. Une boucle = une production puis sa vérification, séparées par l'heure du verdict : une vérification sans conclusion compte aussi. Les skills ne sont notés qu'à partir de maintenant.
- **Écran étroit** : les barres passent à la ligne au lieu d'être coupées (Valider, Versions, 3D, montage, mails).

## Knowledge rangé, Design vectoriel (2 janv. 2027)

- **Knowledge** : `shelves.rs` range, sans modèle, les fichiers des Spaces non protégés en pages Tech (Web, Mobile, Desktop), Design (Brand, Design system), Office, Médias, Personnages. Une page n'existe que si elle a de la matière. Rien n'est copié : `{{space:fichier}}` montre le fichier, `[[space:fichier]]` y mène, un clic ouvre l'original dans son Space. Les liens entre pages (Frontend vers Design system et Contrat d'interface) sont écrits par règle.
- **Personnages** : un dossier `Personnages/<nom>/` dans Image, Design, 3D, Office ou Movie donne une fiche dans Knowledge. Ce que la personne écrit sous les images reste.
- **Publication** : les images citées sont incluses dans la page publiée, pour qu'elle se suffise ; les fichiers protégés n'en sortent pas.
- **Design** : Paper.js (MIT, sans dépendance) fait les calculs de courbes, Konva reste l'écran et `.acrom` le format. Écarté : OpenPencil à cette étape (beaucoup de dépendances, son propre format, alors que les agents, l'historique et l'import XD et Figma dépendent de `.acrom`).
- **Retouche non destructive** : recadrage, réglages et gomme sont des données du plan ; le fichier image ne change pas.
- **Limites connues de Design** : un texte ne se fusionne pas et ne se retourne pas ; la gomme n'agit ni sur les textes ni sur les lignes.
- **Space renommé** : sa page Knowledge suit le nouveau nom, l'ancienne part à la corbeille (sauf ce que la personne y a écrit).

## Éditeur SVG de Grida (2 janv. 2027)

- **Quoi** : un fichier SVG (logo, icône, personnage) s'ouvre dans `SvgFile.vue`, bâti sur `@grida/svg-editor` 1.0.0 (MIT, sans React, version figée car annoncée expérimentale). Les maquettes `.acrom` gardent l'éditeur Konva et Paper.js.
- **Pourquoi** : il modifie le fichier lui-même et ne réécrit que ce qui change, donc Knowledge et les plans montrent la nouvelle version sans copie. Écarté : l'éditeur Grida complet (site Next et React, format `.grida`, modules non publiés séparément) et OpenPencil.
- **Ouvrir** : double-clic sur le SVG, dans l'explorateur ou sur le plan. Un clic simple le pose ou le choisit sur le plan, comme avant.
- **Sécurité** : l'éditeur insère le SVG tel quel dans la page. `svg.ts` (`inspect`) refuse donc avant ouverture tout script, `on…`, HTML, adresse extérieure ou style qui déborderait ; le fichier s'affiche alors en image. Ne jamais appeler `createSvgEditor` sur un texte non examiné.
- **Limites connues** : pas de plume ni de fusion de formes dans cet éditeur ; un dégradé se remplace par une couleur unie mais ne se règle pas.

## Se déplacer et regarder dans Knowledge (2 janv. 2027)

- **Fil d'Ariane** : en haut de chaque page, `Accueil / dossiers / page`. Un dossier ouvre la liste de ses pages, la page ouvre celle de ses voisines. Il suit les dossiers, rien n'est à ranger en plus.
- **Aperçu sur place** : cliquer une image, une vidéo ou un son cité (dans une page ou dans le graphe) l'affiche dans Knowledge, avec un bouton « Ouvrir dans <Space> ». Avant, le clic quittait la page. Les autres fichiers (document, code, 3D) s'ouvrent toujours dans leur Space. C'est l'original qui est lu, sans copie.

## Fiche d'un agent (2 janv. 2027)

- **« Lui parler » retiré** : le chat de TWO et de THREE est déjà à droite de l'écran, le bouton ne faisait qu'y renvoyer.
- **Skills par agent** : la fiche de THREE et de FOURTH liste leurs skills, avec ajout (catalogue et Mes skills) et retrait. Un skill ajouté depuis une fiche ne va qu'à cet agent ; un skill ajouté depuis le Store va toujours à tous, sauf retrait sur une fiche. Le moteur applique la même règle quand l'agent travaille (`agent_skills`).

## Vue d'ensemble d'un projet en réseau (2 janv. 2027)

- Les Spaces sont des cubes translucides, **Knowledge au centre**, posés sur une grille vue de biais. Sous le nom donné par la personne : « Space Coding », « Space Audio »…
- Les liens suivent les arêtes des cubes, avec des coudes arrondis, sans traverser un autre cube. Chaque Space tient au centre et à ses deux voisins (gris) ; un lien violet avec une flèche marque un vrai échange de fichiers et son sens.
- **Chaque point est une mission réelle.** Interne, elle est posée dans le cube de son Space, sans bouger. Si elle a lu dans un autre Space (`sources`, tiré de la table `inputs`), elle passe entre les deux ; si elle attend ou bloque, elle s'arrête au milieu, en blanc. Au survol : tâche, état, date, qui, et où elle a lu ; au clic, son détail. Quand rien ne circule, l'animation s'arrête.
- Écarté : des liens courbes, puis des traits droits de centre à centre : pas assez rigide, puis pas beau, jugé à l'écran par la personne.
- Retirés de cette page, comme sur la maquette fournie : les objectifs (toujours dans la Vue d'ensemble du compte), les compteurs à vérifier / à valider / bloqué (toujours dans l'Historique) et les cartes des Spaces (page Spaces). « Quoi de neuf » reste.
- Dessin en SVG, sans bibliothèque en plus ; placement et routes dans `proto/network.ts`, testés.
- Corrigé au passage : une mission d'un Space jamais renommé (« 3D ») était rangée dans Coding, aussi dans l'Historique et les Stats. Elle va maintenant à son Space (`spaceNamed`).

### Accueil de chaque Space

- Un Space s'ouvrait sur « Choisis un fichier à gauche ». Il s'ouvre maintenant sur son **accueil** (`SpaceHome.vue`, `proto/home.ts`) : une synthèse comptée sur ses vrais fichiers (modèles 3D, films, logos, documents…), puis ses fichiers à ouvrir. Une sorte vide n'apparaît pas ; cliquer un chiffre ne garde que cette sorte.
- **Coding** : applications (chaque dossier avec sa fiche : `package.json`, `pubspec.yaml`, `Cargo.toml`… ou un site seul), dépôt relié, commits et branches, cinq derniers commits. `git_status` rend `commits` et `recent`, lus sur la machine, sans appeler GitHub.
- **Design** n'ouvre plus tout seul son dernier plan et n'en crée plus un d'office. **Knowledge** garde son graphe, **Communication** sa messagerie : ce sont déjà leurs accueils.
- Le bouton « Accueil » de l'explorateur y ramène, comme « Graphe » dans Knowledge.
- **Coding, Office et Custom** ont des widgets : leur accueil est un premier onglet à part, en page entière, qui ne se ferme pas. Cliquer une application ouvre son onglet (IDE, terminal, navigateur), limité à son dossier ; chaque onglet retient son fichier, a son propre terminal (qui démarre dans le dossier de l'application) et n'affiche que sa page. En entrant dans le Space, on arrive toujours sur l'accueil. Un fichier choisi depuis l'accueil s'ouvre dans l'onglet de son application. Écarté : l'accueil dans le widget IDE (premier essai), noyé au milieu des petits carrés.

## Site de présentation (2 janv. 2027)

- `apps/site` : les quatre pages dessinées par la personne dans Claude Design (accueil, EnginOps, glossaire, téléchargement), reprises telles quelles dans `pages/*.dc.html`. `build.mjs` les écrit en HTML complet, puis Vue les reprend dans le navigateur ; la page se lit donc sans JavaScript.
- Remplacé, car factice ou périmé : la capture de l'accueil (vraie vue d'ensemble d'Atelier Luciole), les douze dessins de « Virtual Spaces » (dix vraies captures, une par type de Space), une adresse mail nominative, « accès privé » et « prochainement ».
- Téléchargement : la page lit la dernière version publiée sur GitHub et propose ses fichiers. Écarté : des liens écrits dans la page, qui auraient pointé vers l'ancienne version à chaque sortie. Tant qu'aucune version n'est publiée, la carte dit « Bientôt ».
- Écarté : réécrire les pages en composants Nuxt. Une page retouchée dans Claude Design se recopie ici sans traduction.
- Captures : projet d'exemple Atelier Luciole, sans donnée réelle. Pour les refaire, 1440 × 900 en double définition, chat et explorateur repliés, puis WebP de 1800 px.

## Le produit s'appelle ADES SYSTEM (2 janv. 2027)

- Décidé par la personne : le nom affiché passe de « ADÈS » à « ADES SYSTEM » (application, messages, installeurs, site, doc). « ADES Connect » reste le nom de la fonction.
- Gardés tels quels : l'identifiant de l'application, le dossier de données, le dossier de synchronisation `ADES/`, l'auteur des commits et les variables `ADES_*`. Les changer aurait coupé les projets existants de leurs fichiers.
- Version 0.6.1 : les installeurs 0.6.0 portent l'ancien nom et n'ont jamais été publiés.
- Site : hébergé sur Cloudflare Pages (`npm run deploy` dans `apps/site`), à la demande de la personne, au lieu de Vercel.
- Site : « chiffré de bout en bout » retiré pour ADES Connect, car ce n'est pas encore construit.

## Vrais écrans, vraies technologies, sources citées (2 janv. 2027)

- Les captures de la doc viennent du projet d'exemple « Atelier Luciole », jamais d'un vrai projet.
- La doc ne parlait que de FastAPI et LangGraph : c'est la version serveur. L'application de bureau a son moteur en Rust (`apps/engine`). Les deux sont maintenant distingués.
- Licences : inventaire de toutes les dépendances. Aucune n'impose de licence au projet. MIT, Apache, BSD et les autres demandent de garder leur mention : `THIRD-PARTY.md` (lisible) et `THIRD-PARTY-LICENSES.txt` (textes complets, généré).
- FFmpeg est sous GPL : il reste un programme séparé, téléchargé et lancé tel quel, jamais intégré au code.
- Le SDK d'Anthropic (ancien serveur Node, `apps/demo/server`) n'est pas open source ; il n'est livré ni dans l'application ni dans l'image Docker.

## Les facts se trouvent tout seuls (2 janv. 2027)

- Demandé par la personne : ce n'est pas à elle de déclarer les facts. SIX les lit dans chaque document, sans modèle, et les range dans une fiche JSON cachée (`.ades/<fichier>.json`) du même Space. Code : `apps/engine/src/sheets.rs`.
- Le document est la source, la base l'index, la fiche une copie lisible qui se refait. Écarté : la fiche comme seule source (deux endroits modifiables, donc deux vérités) ; un agent qui extrait (des tokens, et une erreur possible à chaque lecture).
- Lecture par identifiant (`art_x#prix`) : outil `get_fact`, renvoi `{{art_x#prix}}`, route `GET /api/ui/fact`. Écarté : laisser un agent ouvrir la fiche d'un autre Space, ce qui aurait contourné les protections et la trace des lectures.
- Une valeur change : un renvoi suit seul ; une copie mot pour mot est corrigée sans token ; un doute (valeur reformulée, même valeur sous deux noms, fichier protégé) va à un agent. Mieux vaut un token de trop qu'un remplacement faux.
- Un fact lu dans un document n'est plus « à confirmer » un par un : valider le document suffit. Le formulaire d'ajout à la main a disparu.
- Pas encore dans la version serveur (`apps/api`).
