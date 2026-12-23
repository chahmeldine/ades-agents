---
title: "Publication"
group: "Sous le capot"
order: 9
---

# Publication

Comment un projet passe de « sur mon ordinateur » à « en ligne ». Code : `apps/api/acrom/human.py`.

```mermaid
sequenceDiagram
  actor U as Vous
  participant T as TWO
  participant S as Serveur ADÈS
  participant V as Vault
  participant G as GitHub
  participant W as Vercel
  participant R as Render
  U->>T: déploie
  T-->>U: je mets en ligne ? Oui / Non
  U->>S: Oui
  S->>V: j'ai besoin de ces accès
  S->>G: dépôt privé + push
  S->>W: déploie le site
  S->>R: déploie l'API
  S-->>T: les trois résultats
  T-->>U: ✓ adresses, rangées dans Liens
```

## Les garanties

- **La demande vient d'une personne.** Aucun agent ne possède d'outil de publication.
- **Le dépôt créé est privé.**
- **Les clés ne passent pas par le modèle.** Le serveur les prend dans le Vault au moment de l'appel.
- **Chaque étape est rapportée**, succès ou échec, et la mission passe en « bloqué » si l'une échoue.
