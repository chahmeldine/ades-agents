---
title: "Mnemosys, the memory"
group: "How it is designed"
order: 12
---

# Mnemosys, the memory

Mnemosys is the name of the memory layer. [Component names](/architecture/nomenclature#mnemosys-knowledge-memory-engine) details the types of memory and the architecture options.

::: info
This page describes the design. Built: project memory for TWO and THREE (files, facts, decisions), live references between Spaces, tracking of what becomes outdated, facts confirmed before being true. Search by meaning (Qdrant) and by words (Meilisearch) has its services and adapters; it turns on only if both engines and the embedding service are configured, covers files only, and its end-to-end operation is still to be verified. Not built yet: the Memgraph graph.
:::

Two different needs, hence two mechanisms.

| Need | Mechanism | Why |
|---|---|---|
| What must never be missed: who has the right, which information is required | **Deterministic**: explicit rules and links | A similarity search must not decide a permission |
| Finding what may help | **Probabilistic**: hybrid search, meaning (Qdrant) + words (Meilisearch) | Nobody can list in advance everything that will be useful |

## Draft or truth

```mermaid
flowchart LR
    A[FOURTH produces] --> B["in progress<br/>draft"]
    B --> C[THREE has it checked]
    C --> D[The human approves]
    D --> E["stable<br/>source of truth"]
```

An agent never promotes its own production to source of truth on its own. Otherwise a mistake becomes a fact, and the next agents build on it.
