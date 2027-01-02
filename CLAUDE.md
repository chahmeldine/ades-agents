@AGENTS.md

# ADÈS — brief pour Claude Code

ADÈS est une plateforme open source, auto-hébergeable et agnostique au modèle, d'orchestration multi-agents (« Virtual AI Company OS »). Une personne décrit un besoin ; des agents créent un Projet, ses Spaces et leurs livrables ; la personne retouche tout à la main.

Positionnement : « un Roblox ou un n8n sans la complexité » — guidé et accessible par défaut, capable de produire un système très spécifique via un projet sur mesure.

Langue de travail avec Alex : français. Réponses directes, sans précaution oratoire.

## Où est la vérité

Ordre de priorité en cas de conflit : `docs/ACROM_DECISIONS_V1.md` > V1 (ce qu'on construit maintenant) > spec UX (comment ça se comporte) > prototype (à quoi ça ressemble) > docs de référence (architecture détaillée). Dans les docs de référence, le plus récent prévaut.

| Fichier | Contenu |
|---|---|
| `docs/SYSTEME.md` | Ce qu'est un artefact, un fact, une fiche ; les dix règles du socle ; l'ordre de construction (2 janv. 2027). |
| `docs/ACROM_V1.md` | Périmètre, parcours, règles, stack et planning de la première tranche (4 → 18 déc. 2026). **Commencer ici.** |
| `docs/ACROM_DECISIONS_V1.md` | **Lire en premier après la V1.** Réponses de Alex aux contradictions entre docs : onboarding réduit (le Brief reste, Research et ontologie hors V1), Bridges hors V1, statut `en-cours`/`stable` en base, défauts V1 des points ouverts. Prévaut sur les docs de référence. |
| `docs/ACROM_HARNAIS_ET_DEMO.md` | **Lire en second.** ADÈS = harnais emboîtés (ONE conseille, TWO = CEO du projet qui agit, THREE par Space), import d'un projet existant, Vault à trois portées, tranche démo du 10 déc. |
| `PROMPT_DEMO_19H.md` | Plan et prompt d'exécution de la tranche démo (ordre de travail, critères, coupes). |
| `docs/ACROM_UX_Spec.md` | Spécification UX et fonctionnelle complète (16 sections ; le §16 ajoute les ajouts du prototype du 10 déc. et prévaut). |
| `design/Acrom.dc.html` | Prototype visuel interactif (données factices). Référence de rendu, pas d'architecture. |
| `docs/reference/architecture-complete.md` | Agent Store, Skill Store, Model Store (taxonomie domaine × poids, résolution Agent ↔ Model), Missions (arbre, `output_schema`, producteur/validateur), Mémoire (graphe, RAG hybride, `en-cours`/`stable`, `required_info`, Agent vs Worker), Space UX et intégration technique, Space Build, Spaces OPS (Legal, Finance, Marketing, Comms). |
| `docs/reference/onboarding.md` | Du besoin au projet : ONE cadre, Space Research → Space Brief, passation à TWO, ontologie, scaffolding, classification autonome / validation humaine. |
| `docs/reference/ontologie.md` | Ontologie maison : socle à 8 types, ontologie par projet en YAML, règles (hors ontologie pas d'action, le plus restrictif gagne), actions, permissions, audit. |
| `docs/reference/bridges.md` | Ponts entre clusters de mémoire, index de compte, ingestion par upload, liens explicites / inférés, visualisation. |
| `docs/reference/tool-store.md` | Tool Store : MCP, CLI, browser, scripts natifs en sandbox ; Worker vs agent ; coût sandbox. |
| `docs/reference/vault-et-auth.md` | ADÈS Vault et Auth : broker, trois niveaux de secrets, exécuteur isolé, UX de demande de secret, licences. |
| `docs/reference/creditmodel.md` | Crédits (Cloud uniquement), formule, statuts de modèles, domaine `decision`, repli. |
| `docs/reference/concept-initial.md`, `types-de-space-v1.md`, `memoire-graph-initial.md`, `the-store-initial.md` | Docs d'avril 2026, historiques, remplacés par les versions ci-dessus. Gardés pour le contexte. |

## Anciens termes à ignorer

Next.js (sauf comme stack du projet Orbite de démo), Recharts, MinIO, Supabase, couleurs teal / amber / rose, onglets Chat / Canvas / Missions / Stats / Vault d'un Space.

## Anciens noms

Le produit s'appelle « ADES SYSTEM » (décidé le 2 janv. 2027) ; c'est le nom affiché partout. « ADÈS », Atta, Vollen, Anthrill et Acrom sont ses anciens noms dans les docs : lire « ADES SYSTEM ». La fonction d'accès à distance garde le nom « ADES Connect ». Les identifiants du code (`ACROM_*`, `.acrom`, `apps/api/acrom/`) gardent l'ancien nom. Dans les docs de référence, « matrice » = « Projet » à l'écran.

## Vocabulaire

- Modèle de données : matrice > Space > artefact > fact. À l'écran : **Projet**.
- Agents : ONE (cross-projets, MAX ; **conseille et construit, n'exécute rien**), TWO (chef du projet, XL), THREE (chef du Space, L), FOURTH (agents du Space, M/S). La hiérarchie est le poids du modèle.
- Noms réels des agents : TWO-<Projet> (TWO-Orbite), THREE-<Space> (THREE-Coding), FOURTH-<Rôle> (FOURTH-Relecteur). Affichés partout dans l'UI. Les modèles d'agents du Store gardent un nom de rôle jusqu'à l'installation dans un Space.
- Store : quatre onglets (Agents, Compétences, Modèles, Outils), formulaires de création par onglet, modèle ajouté à la main = clé API ou abonnement (ACP) uniquement. Détail dans `docs/ACROM_UX_Spec.md` §13.
- « ADÈS » désigne le logiciel, jamais un acteur. Ce sont les agents qui créent et exécutent.
- Communication niveau par niveau : ONE → TWO → THREE → FOURTH. Jamais de saut.
- `en-cours` = brouillon ; `stable` = source de vérité validée. La promotion passe par un validateur distinct du producteur, puis l'humain.
- Worker = tâche déterministe sans LLM (collecte, sync, calcul) ; Agent = jugement, création, décision.

## Règles non négociables

- Écriture : seuls les agents d'un Space écrivent dans ce Space. Tous les agents d'un projet lisent ses médias. Le reste passe par une demande à THREE du Space concerné. FOURTH n'écrit pas directement dans la mémoire : il remonte à THREE.
- Boîte de verre : tout ce qu'un agent génère est modifiable à la main ; les agents voient l'historique des modifications. Utilisateur et agents travaillent dans le même modèle de données, sans application externe en iframe.
- Validation : rien ne passe en `stable` sans vérification par un agent distinct du producteur (THREE, qui peut s'appuyer sur un FOURTH validateur ou un Worker), puis validation humaine. Toute mission a un exécutant et un vérificateur ; THREE rend compte des missions de son Space ; l'humain ne parle jamais à un FOURTH (voir `docs/ACROM_HARNAIS_ET_DEMO.md` §2 bis).
- Chaque action d'agent est tracée en mission (`parent_mission_id`, `history`).
- Hors ontologie, pas d'action. Le plus restrictif gagne. Un agent agit avec les droits de l'humain qui le commande.
- Vault : un agent reçoit un droit d'usage d'un secret, jamais sa valeur. Un broker déterministe exécute. Modification et suppression réservées aux niveaux TWO et ONE.
- Actions réversibles et scopées au projet : autonomes. Structurelles, financières, légales, envoi réel de mail, merge non automatisé par l'utilisateur : préparées par l'agent, validées par un humain.
- Spaces protégés (Finance, Legal) : lecture hors périmètre et écriture bloquées sans validation humaine.
- Points critiques déterministes (résolution agent → modèle, hiérarchie, `required_info`, bridges), découverte probabiliste (RAG).
- Un agent ne passe jamais de lui-même à un modèle plus cher que son défaut.
- Ne jamais écrire sa propre cryptographie.

## Stack (décidée)

| Besoin | Choix |
|---|---|
| Frontend | Nuxt (Vue) ; vue-echarts (remplace Recharts) |
| Mobile / desktop (hors V1) | Flutter hybride : Chat, Missions, Stats, Vault en natif ; Canvas et Output en WebView |
| API | FastAPI (Python), `apps/api` (décidé le 17 déc. 2026, remplace NestJS) |
| Agents | LangGraph (Python), dans le même backend (remplace CrewAI) |
| Base de données | SQLite en local, Postgres sur VPS |
| Authentification | Better Auth : géré sur Neon en cloud, auto-hébergé sur Postgres en self-hosted |
| Stockage | Cloudflare R2 ; SeaweedFS en auto-hébergé (remplace MinIO) |
| Mémoire / RAG | Qdrant (vectoriel, texte et images) et Meilisearch (lexical) **dès la V1** ; Memgraph (graphe, topologie) après |
| Workflow (après V1) | Inngest |
| Sandboxes de Space | Docker Compose en self-hosted ; Kubernetes / Firecracker plus tard pour le SaaS |
| GPU | dstack (multi-cloud) ; hébergeurs en Europe et en Afrique ; pas Azure ni AWS |
| Éditeurs | TipTap (Write), Monaco (Coding), Konva (Graphic, pas Penpot comme surface visible), WaveSurfer (Audio), DuckDB WASM (Data), Three.js (3D) |
| Vault | Infisical auto-hébergé en mode headless, interface ADÈS par-dessus ; OpenBao en alternative |
| Accès humains aux interfaces déployées | Vaultwarden auto-hébergé (pas pour le login à ADÈS) |
| Infra (provisioning) | CLI : github-cli, vercel-cli, railway-cli ; Terraform seulement pour des cas ciblés |

Vault : Infisical Cloud par défaut, Infisical auto-hébergé possible, coffre chiffré local en secours (décidé le 17 déc. 2026). Principe : briques auto-hébergées pilotables en CLI, avec l'interface d'ADÈS par-dessus. Offre hybride : cloud gratuit ou auto-hébergé, migration facile de l'un à l'autre. Même le service proposé à tous est du self-hosted.

## Modèle économique (décidé)

Hybride : SaaS + auto-hébergé (façon GitLab / n8n) + marketplace d'agents et de modèles. Crédits : Cloud uniquement, couche de facturation séparée au-dessus de LiteLLM, absente en auto-hébergé (voir `creditmodel.md`). Marketplace : des experts publient des agents adossés à leurs données privées et les vendent comme service ; la donnée n'est pas revendue, on vend l'action.

## Ce qu'on construit maintenant (V1)

Voir `docs/ACROM_V1.md`. Un parcours complet : une matrice, deux Spaces (Write, Graphic), la chaîne ONE → FOURTH, missions tracées, édition à la main et par agent, un lien d'artefact entre les deux Spaces, validation vers `stable`. Entrées de barre latérale hors tranche affichées désactivées.

Ordre : squelette (auth, projet, Spaces, navigation) → chaîne d'agents et missions → Spaces Write et Graphic → lien d'artefact, sélection au clic, validation → corrections et mise en ligne.

## Tranche démo du 10 déc. (exception à la V1 et à la stack)

Une tranche verticale réelle sur Orbite (import par ONE, TWO délègue aux Spaces Légal et Coding, Vault Infisical, Historique réel) est décrite dans `docs/ACROM_HARNAIS_ET_DEMO.md` et `PROMPT_DEMO_19H.md`. Elle utilise **Nuxt + Nitro + SQLite** au lieu de NestJS + FastAPI + Neon, derrière des interfaces remplaçables, et construit des éléments listés « hors V1 » (Spaces Coding et Légal, Vault, Historique). Elle ne change ni la V1 ni la stack décidée : après la démo, on migre derrière les interfaces.

## Hors V1, déjà décidé (ne pas construire maintenant, ne pas contredire)

Détaillé dans `docs/ACROM_UX_Spec.md` et `docs/reference/` :

- Spaces Coding (IDE, Terminal, Navigateur), Mail, administratifs (explorateur de fichiers), Design (style Figma), Build, Data, Audio, Movie, 3D, zone de widgets.
- Pages projet : Revue de code (pas un widget), Monitoring, Documentation, Historique, Stats, Fichiers, Vault à trois niveaux.
- Bridges (hors V1 : internes comme externes), Space Research, Tool Store, Agent / Skill / Model Store, ontologie par projet, crédits, applications mobile et desktop, marketplace.

Non spécifié, ne pas inventer : les Spaces Custom (ex. CRM, générateur). La spec dit seulement que leurs widgets sont gérés par THREE.

## Travailler avec le prototype

- `design/Acrom.dc.html` est un composant Claude Design (`<x-dc>`, bindings `{{ }}`, classe `Component` avec `renderVals()`). Il se lit comme une maquette : ne pas le porter tel quel.
- Reproduire : disposition, hiérarchie, libellés, comportements décrits dans la spec. Tokens : violet `#7B6EF6` (variantes `#A79EFA`, `#D9D5FF`), le reste en gris ; fonds `#0B0A12`, `#100F1A`, `#151423`, `#1C1A2E`, `#252238` ; polices Syne (titres), DM Sans (interface), DM Mono (code).
- Les données du prototype sont factices ; l'état n'y est pas persisté.
- Principe UX : utilisable à 14 ans comme à 65 ans. Peu de mots, icônes claires, pas de jargon, aucune autre couleur de statut que le violet.

## Méthode de travail

- Discuter avant de réécrire un document de référence ; les documents de référence ne contiennent que des décisions.
- Les sections « Points ouverts » des docs de référence ne sont pas des décisions : ne pas les implémenter sans trancher avec Alex.
- Ne rien ajouter qui ne soit pas dans la spec sans le signaler.
- Terminer chaque tranche par les critères de fin de `docs/ACROM_V1.md`.

## Logo

`design/logo/acrom-logo.svg` : logo vectorisé (trois hexagones reliés formant un A, violet #6A4BE2), utilisé dans l'en-tête du prototype. `acrom-logo-source.png` sa version recadrée.
