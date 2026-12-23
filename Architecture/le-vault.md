---
title: "Le Vault"
group: "Comment c'est pensé"
order: 5
---

# Comment le Vault est pensé

Le problème : pour mettre un site en ligne, il faut une clé. Mais tout ce qu'on donne à un modèle part chez un fournisseur, peut finir dans un log, et peut lui être soutiré par une page web piégée.

La réponse : **on ne donne jamais la clé à l'agent. On lui donne le résultat de ce que la clé permet.**

## Trois pièces

```mermaid
flowchart TB
  subgraph A["Côté agents"]
    AG["Agent<br/>ne voit ni clé, ni coffre"]
  end
  subgraph B["Côté serveur, du code sans IA"]
    BR["Le courtier<br/>choisit la clé, lance l'action, masque la sortie"]
  end
  subgraph C["Le coffre"]
    INF["Infisical"]
    LOC["ou un fichier chiffré<br/>AES-256-GCM"]
  end
  H["Vous"] -->|"1. oui, mets en ligne"| BR
  AG -->|"0. c'est prêt"| H
  BR -->|"2. donne-moi la clé Vercel"| INF
  INF -->|"3. la clé"| BR
  BR -->|"4. appelle"| EXT["Vercel, GitHub…"]
  EXT -->|"5. réponse"| BR
  BR -->|"6. « en ligne : https://… »"| AG
```

1. **Le coffre** garde les valeurs. C'est OpenBao, le centralisateur piloté par API (chaque compte ADÈS y reçoit tout seul un compte, un espace isolé et son jeton), le centralisateur Infisical, ton propre compte Infisical si tu l'as branché, ou un fichier chiffré sur la machine tant qu'il n'est pas branché. Chaque projet ADÈS y est un **dossier** ; une clé de projet passe avant la clé du compte.
2. **Le courtier** est du code ordinaire. Il est le seul à lire une valeur, au moment de s'en servir.
3. **L'agent** ne connaît que le résultat.

## Qu'est-ce qui voit quoi

| | Le nom de la clé | Sa valeur |
|---|:---:|:---:|
| L'interface | oui | non |
| La base de données | oui | non |
| Le prompt envoyé au modèle | non | **non** |
| L'historique des missions | non | **non** |
| Le courtier | oui | oui, le temps d'une action |
| Le coffre | oui | oui |

## Trois portées

Une clé n'est pas valable partout. Elle est rangée à l'un de trois niveaux, et le courtier prend toujours la plus précise.

```mermaid
flowchart TD
  G["Global<br/>valable pour tout : la clé du fournisseur de modèles"]
  G --> C["Compte<br/>un compte précis chez un service : GitHub perso, GitHub client"]
  C --> P["Projet<br/>valable pour un seul projet : la base de données d'Orbite"]
```

Ça évite l'accident classique : déployer le projet d'un client avec les accès d'un autre.

## Le moment où la clé existe

Quand une action a besoin d'une clé dans une commande :

```mermaid
sequenceDiagram
  participant S as Courtier
  participant V as Coffre
  participant P as Processus lancé
  S->>V: valeur de VERCEL_TOKEN, pour ce projet
  V-->>S: la valeur
  S->>P: démarre, avec la valeur dans son environnement et presque rien d'autre
  P-->>S: sortie de la commande
  Note over S: la valeur est cherchée dans la sortie<br/>et remplacée par ***VERCEL_TOKEN***
  P--xP: le processus se ferme, la valeur disparaît avec lui
```

Trois détails qui comptent :

- Le processus reçoit un **environnement vide**, plus le strict nécessaire pour tourner, plus cette clé. Il ne voit pas les autres.
- La commande est **écrite par le serveur**. Un agent ne choisit ni le programme ni ses arguments.
- La sortie est **masquée avant de remonter**, au cas où le programme afficherait la clé.

## Pourquoi un agent ne peut pas contourner ça

| Il essaie de | Ce qui l'arrête |
|---|---|
| lire le fichier `.env` | ses outils de fichiers refusent ce nom |
| lire les variables du serveur | il n'a pas de shell |
| sortir de son dossier | chaque chemin est vérifié avant l'accès |
| déployer tout seul | il n'a aucun outil de publication : c'est un bouton pour la personne |

## Dans le code

| Fichier | Ce qu'il contient |
|---|---|
| `apps/api/acrom/vault.py` | les trois coffres (OpenBao, Infisical, local chiffré) et le masquage |
| `apps/api/acrom/human.py` | les actions lancées par une personne avec une clé : publication, vérification d'un accès |
| `apps/api/acrom/tools.py` | les outils donnés aux agents et les chemins qui leur sont interdits |

## Les limites actuelles

- Le masquage cherche la valeur exacte. Une clé ré-encodée en base64 par un programme ne serait pas reconnue.
- Avec le coffre local, la clé de chiffrement est sur la même machine que le fichier chiffré. Ça protège d'une fuite du fichier, pas d'une machine compromise.
- Le terminal d'un Space Coding est un vrai shell : ce que la personne y tape a ses propres droits. C'est pour ça qu'en équipe il est réservé au compte ONE.

## Le centralisateur OpenBao

Infisical Cloud ne sait pas créer de compte à la place de quelqu'un (l'inscription demande l'e-mail). OpenBao, fork libre de Vault, se pilote entièrement par API : c'est lui qui fait le centralisateur.

À l'inscription, le lanceur crée seul, sans rien demander :

| Créé | Détail |
|---|---|
| Un **espace** `acrom/<compte>/` | un secret par projet (`projet/<id>`) plus un secret global |
| Un **jeton** | limité à cet espace, renouvelé tout seul ; le conteneur le lit puis le retire de son environnement |
| Un **compte de connexion** | même e-mail et même mot de passe qu'ADÈS (identifiant : l'e-mail avec `_at_` à la place de `@`, préfixé `u-`) ; le mot de passe est resynchronisé quand tu le changes |
| Trois **règles** par espace | tout (le conteneur), modifier et lire (les membres d'une équipe) |

Une équipe a son propre espace ; chaque membre reçoit sur lui la règle *lire* ou *modifier* selon son droit, et la perd quand il est retiré. Les clés d'ouverture d'OpenBao restent dans un volume que seul le lanceur voit. Aucune valeur ne passe par les journaux. Pour l'activer : `docker compose -f docker-compose.yml -f docker-compose.openbao.yml up -d`.

Limites du pilote : stockage Raft sur un seul nœud, ouverture automatique par une clé gardée dans le volume du lanceur (pour un service public, passer à une ouverture par KMS cloud et sauvegarder le volume).
