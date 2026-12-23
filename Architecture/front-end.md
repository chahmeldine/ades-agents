---
title: "Front-end"
group: "Sous le capot"
order: 6
---

# Front-end

Le front a une particularité : **la maquette est l'application.** Le fichier de design interactif, `design/Acrom.dc.html`, est rendu tel quel, et le code ne fait que remplacer ses données factices par les vraies.

```mermaid
flowchart LR
  A["design/Acrom.dc.html<br/>écrans, textes, styles"] --> B["proto/runtime.ts<br/>rend la maquette"]
  B --> C["proto/live.ts<br/>branche les vraies données"]
  C --> D["L'application"]
  E["proto/workspace.ts<br/>éditeurs des Spaces"] --> D
  F["proto/importer.ts<br/>projets, Historique, Stats"] --> D
  G["proto/voice.ts<br/>dictée et lecture"] --> D
  C <-->|"/api/ui/**"| H["Serveur"]
```

## Pourquoi

Recoder une maquette produit toujours une application « presque pareille ». Ici le designer et l'application ne peuvent pas diverger : il n'y a qu'un fichier.

## Les briques

| Besoin | Outil |
|---|---|
| Éditeur de documents | TipTap |
| Éditeur de code | Monaco, le moteur de VS Code |
| Canevas de design | Konva |
| Word, Excel | lecture et écriture côté serveur |
| Import Adobe XD | lu dans le navigateur (`proto/xd.ts`) |
| Export PNG, JPG, SVG, PDF | `proto/export.ts` |
| Voix | reconnaissance et synthèse vocales du navigateur (Chrome, Edge) |

## Limites connues

- Certains écrans affichent encore les données d'exemple de la maquette.
- Cette approche convient pour valider le produit. Le front cible (`apps/web`) sera en composants Vue classiques.
