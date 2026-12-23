---
title: "Mnemosys, la mémoire"
group: "Comment c'est pensé"
order: 12
---

# Mnemosys, la mémoire

Mnemosys est le nom de la couche de mémoire. La [nomenclature des composants](/architecture/nomenclature#mnemosys-knowledge-memory-engine) détaille les types de mémoire et les pistes d’architecture.

::: info
Cette page décrit la conception. Construit : la mémoire du projet pour TWO et THREE (fichiers, facts, décisions), les références vivantes entre Spaces, le suivi de ce qui devient obsolète, les facts confirmés avant d'être vrais. La recherche par le sens (Qdrant) et par les mots (Meilisearch) a ses services et ses adaptateurs ; elle ne s'active que si les deux moteurs et le service d'embeddings sont configurés, ne porte que sur les fichiers, et son fonctionnement de bout en bout reste à vérifier. Pas encore construit : le graphe Memgraph.
:::

Deux besoins différents, donc deux mécanismes.

| Besoin | Mécanisme | Pourquoi |
|---|---|---|
| Ce qui ne doit jamais être manqué : qui a le droit, quelles infos sont requises | **Déterministe** : règles et liens explicites | On ne laisse pas une recherche par similarité décider d'une permission |
| Retrouver ce qui peut aider | **Probabiliste** : recherche hybride, sens (Qdrant) + mots (Meilisearch) | Personne ne peut lister à l'avance tout ce qui sera utile |

## Brouillon ou vérité

```mermaid
flowchart LR
    A[FOURTH produit] --> B["en-cours<br/>brouillon"]
    B --> C[THREE fait vérifier]
    C --> D[L'humain valide]
    D --> E["stable<br/>source de vérité"]
```

Un agent ne promeut jamais seul sa propre production en source de vérité. Sinon, une erreur devient un fait, et les agents suivants construisent dessus.
