---
title: "Modèles et coûts"
group: "Sous le capot"
order: 21
---

# Modèles et coûts

ADÈS ne dépend d'aucun fournisseur. Le choix du modèle est une configuration, pas du code.

```mermaid
flowchart LR
    A[Agent] --> R["Résolution<br/>niveau + choix"] --> P{Fournisseur}
    P --> S[Abonnement ChatGPT]
    P --> K[Clé API]
    P --> O[OpenRouter]
    P --> H[Hugging Face]
    P --> L[Modèle local, Ollama]
```

## Trois principes

1. **Le poids suit la responsabilité.** Gros modèle pour diriger, petit pour exécuter.
2. **Le modèle par défaut d'un agent est un plafond de coût.** Il peut descendre, jamais monter seul.
3. **Le coût est mesuré par tâche.** Chaque mission enregistre modèle, tokens lus et tokens écrits, par agent.

Avec ces mesures, on pourra rejouer une tâche avec un modèle plus léger et voir s'il suffit. Cette évaluation n'est pas encore construite.

## La passerelle LiteLLM : où elle en est

La décision de stack est que **LiteLLM est la passerelle** entre les harnais et les modèles. Le harnais choisit un modèle, la passerelle l'appelle, et le harnais ne sait pas chez qui. Elle tourne au niveau du compte, partagée par tous les harnais, comme le Vault. vLLM, Ollama ou un GPU loué sont des serveurs qu'elle appelle, pas des couches au-dessus.

**Ce qui n'est pas encore construit :**

| Sujet | Décidé | Aujourd'hui dans le code |
|---|---|---|
| Appel des modèles | Tout passe par LiteLLM | `apps/api/acrom/llm.py` appelle directement chaque serveur compatible OpenAI (`/chat/completions`), et l'abonnement ChatGPT passe par Codex |
| Coût d'un appel | Calculé par LiteLLM (Cloud : sert aux crédits) | Calculé dans `llm.py` à partir des prix du catalogue (`priceIn`, `priceOut`), à 0 pour l'abonnement |
| Service | `apps/agents` doit l'héberger | `apps/agents` le cite, son README dit « à venir » |
| Repli d'un modèle à l'autre | Porté par la passerelle | Non fait |

Le branchement devrait rester simple : l'appel actuel parle déjà le format `/chat/completions`, il suffirait de pointer vers la passerelle. À vérifier avant de le promettre.
