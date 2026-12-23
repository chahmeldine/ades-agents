---
title: "Installer chez soi"
group: "Commencer ici"
order: 1
---

# Installer ADÈS chez soi

Il faut Docker et git. Une seule commande (macOS, Linux, ou Windows avec WSL) :

```sh
curl -fsSL https://ades-agents-docs.vercel.app/install.sh | sh
```

Elle télécharge ADÈS dans `~/ades`, le construit et le démarre. La relancer met à jour. [Lire le script](https://ades-agents-docs.vercel.app/install.sh) avant de l'exécuter est une bonne habitude. Le dépôt est privé pour l'instant : il faut y avoir accès (`gh auth login`).

À la main, la même chose :

```sh
git clone https://github.com/chahmeldine/ades-agents.git
cd ades-agents
docker compose up -d
```

Ouvre `http://127.0.0.1:3000`. ADÈS te fait créer le premier compte : c'est l'administrateur. Le premier lancement construit l'image, compte 5 à 10 minutes ; les suivants prennent quelques secondes.

## Ce qui tourne

```mermaid
flowchart TB
  N["Navigateur"] -->|"email + mot de passe"| P["La porte<br/>comptes et sessions"]
  P -->|"relaie vers TON conteneur"| A["Conteneur d'Alice<br/>projets, Vault, terminal, agents"]
  P -->|"relaie vers TON conteneur"| B["Conteneur de Bob<br/>projets, Vault, terminal, agents"]
  P -.->|"« démarre le conteneur de Bob »"| L["Le lanceur<br/>seul à parler à Docker"]
  L -.-> A
  L -.-> B
```

- **La porte** vérifie le mot de passe (Better Auth) puis relaie vers le conteneur de la personne connectée.
- **Chaque personne a son conteneur** et son volume : ses projets, ses clés, son terminal, ses agents. Le conteneur tourne sans droits root, en lecture seule hors de ses données, avec une limite de mémoire.
- **Le lanceur** crée ces conteneurs. C'est le seul à voir Docker, et seule la porte peut lui parler.

## Comptes et niveaux

Le premier compte est de **niveau 1 · ONE** : accès complet, c'est lui qui ajoute les personnes et crée les équipes. Personne ne peut s'inscrire seul.

Tout se passe sur `http://127.0.0.1:3000/compte` (ou le bouton en haut à droite d'ADÈS) : ajouter une personne, retirer un accès, changer ton mot de passe, te déconnecter.

## Travailler à plusieurs

Chacun a un espace personnel, privé. Pour collaborer, on crée une **équipe** : un espace de plus, partagé.

1. Sur `/compte`, le compte ONE crée une équipe et y ajoute des membres.
2. Chaque membre clique sur **Ouvrir** à côté de l'équipe.
3. Ils voient les mêmes projets, Spaces, fichiers, agents et Vault. Un projet créé par l'un apparaît chez l'autre en quelques secondes.

Chacun est seul maître de son espace personnel : personne d'autre ne le voit, pas même les autres membres. Dans une équipe, le compte ONE donne à chaque membre un droit :

| Dans une équipe | Lecture seule | Peut modifier | Compte ONE |
|---|:---:|:---:|:---:|
| Voir les projets, les fichiers, l'historique | ✅ | ✅ | ✅ |
| Modifier les fichiers, valider un artefact | ❌ | ✅ | ✅ |
| Faire travailler les agents | ❌ | ✅ | ✅ |
| Terminal, clés du Vault, modèles, abonnement, mise en ligne | ❌ | ❌ | ✅ |

L'historique signe chaque modification du nom de la personne. Retirer quelqu'un d'une équipe coupe son accès à la requête suivante.

## Brancher un modèle

Il en faut un pour que les agents travaillent.

| Tu as | Comment |
|---|---|
| Un abonnement ChatGPT | Sur `/compte` : **Connecter mon abonnement ChatGPT**, ouvre le lien affiché, entre le code. Il vaut pour l'espace ouvert (le tien, ou une équipe : tous ses membres s'en servent) |
| Une clé d'API (OpenAI, Anthropic, Mistral, OpenRouter…) | Chacun met la sienne dans **son** Vault, puis choisit le modèle dans le Store |
| Une clé Anthropic pour le compte administrateur | `ANTHROPIC_API_KEY` dans un fichier `.env` à côté de `docker-compose.yml` |
| Ollama sur la machine | Rien à faire. Autre adresse : `ACROM_OLLAMA_URL` |

## Réglages

Tous facultatifs, dans un fichier `.env` à côté de `docker-compose.yml`.

| Variable | Rôle | Par défaut |
|---|---|---|
| `ACROM_PORT` | Port de l'application | `3000` |
| `ACROM_BIND` | Interface d'écoute. `0.0.0.0` pour ouvrir au réseau | `127.0.0.1` |
| `ACROM_HOSTS` | Noms de domaine ou IP acceptés, séparés par des virgules | `localhost` seulement |
| `ACROM_HTTPS` | `1` derrière un proxy HTTPS (cookies sécurisés) | `0` |
| `ACROM_USER_MEMORY_MB` | Mémoire maximale par personne | `2048` |

## Sur un serveur

Mets un proxy HTTPS devant (Caddy, Traefik, nginx), laisse ADÈS sur `127.0.0.1`, et ajoute dans `.env` :

```sh
ACROM_HOSTS=acrom.mondomaine.fr
ACROM_HTTPS=1
```

::: warning À savoir avant de l'ouvrir
Crée le compte administrateur **avant** de rendre l'adresse publique : le premier arrivé sur une installation vide devient administrateur. Et n'invite que des gens de confiance : les conteneurs isolent les personnes entre elles, ils ne remplacent pas une machine dédiée par client.
:::

## Au quotidien

| Pour | Commande |
|---|---|
| Arrêter | `docker compose down` |
| Relancer | `docker compose up -d` |
| Mettre à jour | `git pull` puis `docker compose up -d --build` |
| Voir ce qui se passe | `docker compose logs -f` |

Les comptes sont dans le volume `porte`, les données de chaque personne dans un volume `acrom-user-…`. `docker compose down` ne les efface pas.

## Le Vault

Sans rien configurer, chacun a un coffre chiffré local.

**Centralisateur OpenBao (le plus simple, tout en local ou sur ton serveur).** Une commande ajoute OpenBao : chaque compte et chaque équipe reçoit son espace isolé, et chaque personne un compte de connexion avec le même e-mail et mot de passe qu'ADÈS.

```powershell
docker compose -f docker-compose.yml -f docker-compose.openbao.yml up -d
```

**Veille des espaces.** Un espace sans activité depuis `ACROM_IDLE_MIN` minutes (30 par défaut, `0` pour jamais) est arrêté, sauf si un agent ou le terminal travaille. Ses données restent ; il redémarre à la visite suivante. Un espace au repos pèse environ 72 Mo.

**Centralisateur de secrets Infisical (rien à faire pour les utilisateurs).** Une organisation Infisical Cloud, la tienne, sert de centralisateur : crée-y une identité machine de rôle *Admin* (Universal Auth), puis ajoute dans `.env` :

```sh
ACROM_INFISICAL_ADMIN_CLIENT_ID=
ACROM_INFISICAL_ADMIN_CLIENT_SECRET=
ACROM_INFISICAL_ORG_ID=
```

**Chaque compte ADÈS (et chaque équipe) reçoit alors son coffre à sa création** : un projet Infisical et une identité machine qui ne voit que lui. Aucune action de la personne. Infisical ne permet pas de créer un vrai compte de connexion à la place de quelqu'un (l'inscription demande son e-mail) : le coffre est donc isolé par projet et par identité, et la personne n'a pas besoin de se connecter à Infisical. Attention au forfait : chaque coffre consomme une identité machine.

**Option : ton propre compte Infisical.** Pour garder tes secrets chez toi plutôt que dans le centralisateur, tu peux brancher ton compte depuis ta page compte (« Mon Vault »), une fois, en deux minutes :

1. Crée ton compte gratuit sur app.infisical.com.
2. Crée un projet « ADÈS » et copie son **Project ID**.
3. Dans ce projet, ajoute une identité machine (rôle *Member*), ouvre Universal Auth, copie le **Client ID** et crée un **Client Secret**.
4. Colle les trois valeurs dans « Mon Vault ». ADÈS vérifie, copie les clés déjà saisies en local, puis range tout dans ton compte.

**Chaque projet ADÈS est un dossier dans ce même compte Infisical** (`nom-du-projet--identifiant`), créé tout seul. Une clé rangée à la racine vaut pour tous tes projets ; une clé dans le dossier d'un projet passe avant celle de la racine pour ce projet seulement. Une équipe a son propre compte Infisical, branché par le compte ONE.

Pour **héberger Infisical toi-même**, avec un coffre par personne et par équipe :

```sh
docker compose -f docker-compose.yml -f docker-compose.infisical.yml up -d
```

## Pour développer, sans Docker

Il faut Python 3.12 et Node 24. On compile l'interface une fois, puis le backend la sert.

```sh
cd ades-agents/apps/demo
npm install
npx nuxt generate

cd ../api
python -m venv .venv
. .venv/bin/activate              # Windows : .venv\Scripts\activate
pip install -r requirements.txt
ACROM_WEB=../demo/.output/public uvicorn acrom.main:app --port 3000
```

Sans compte ni mot de passe, pour une personne, sur `127.0.0.1`. Les tests du backend : `pytest` dans `apps/api`.

## Pas encore fait

- En équipe, les droits valent pour toute l'équipe. Les niveaux plus fins de la maquette (un seul projet, certains Spaces) ne sont pas appliqués.
- Pas d'édition simultanée d'un même fichier façon Google Docs : le dernier qui enregistre l'emporte.
- Postgres et stockage objet (SeaweedFS) à la place de SQLite et du disque.
- Stockage des fichiers : en service hébergé, un espace R2 (Cloudflare) isolé créé sans rien faire pour chaque compte ; en local, le disque. La personne pourra brancher à la main sa propre source (Google Drive, dossier local, autre S3). Pas encore construit. Les bases en direct (SQLite, OpenBao, Qdrant, Meilisearch) restent sur le disque.
- Service hébergé pour d'autres personnes : demande un serveur avec Docker, une ouverture d'OpenBao par KMS cloud et des sauvegardes. Reporté (voir l'Historique).
