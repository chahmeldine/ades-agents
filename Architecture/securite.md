---
title: "Sécurité et secrets"
group: "Sous le capot"
order: 20
---

# Sécurité et secrets

La question de départ : comment laisser un agent déployer un site sans jamais lui donner la clé de déploiement ?

## Un droit d'usage, pas la valeur

```mermaid
sequenceDiagram
    participant A as Agent
    participant H as Humain
    participant B as Broker (code, sans LLM)
    participant V as Coffre
    participant S as Service externe
    A->>H: « prêt à publier »
    H->>B: valide
    B->>V: lit la clé
    B->>S: exécute avec la clé
    S-->>B: réponse
    B-->>A: résultat, clé masquée
```

Le modèle ne voit jamais la valeur. Elle ne passe ni dans un prompt, ni dans un log, ni dans la base, ni dans le front.

## Les garde-fous

| Risque | Réponse |
|---|---|
| Un agent lit un `.env` | Refusé par les outils de fichiers (testé) |
| Un agent sort du dossier du projet | Chemins confinés au projet (testé) |
| Un secret ressort dans une sortie de commande | Masqué avant de remonter (testé) |
| Un agent casse le code | Il travaille sur une branche `acrom/<mission>`, pas sur `main` (testé) |
| Une action irréversible | Validation humaine dans l'interface |
| Un secret part dans git | Scan gitleaks avant chaque commit |

## Ce qui n'est pas encore fait

- Pas de conteneur par Space : en auto-hébergé, l'isolation est par personne et par équipe (voir [Installer chez soi](/architecture/installer-chez-soi)).
- Sans Docker (backend lancé à la main), pas de compte ni de mot de passe : usage local, une personne.
