---
title: "Mnemosys, the memory"
group: "How it is designed"
order: 12
---

# Mnemosys, the memory

Mnemosys is the name of the memory layer. [Component names](/architecture/nomenclature#mnemosys-knowledge-memory-engine) details the types of memory and the architecture options.

::: info
This page describes the design. Built: project memory for TWO and THREE (files, facts, decisions), live references between Spaces, tracking of what becomes outdated, facts read automatically and kept in a hidden sheet per document. Search by meaning (Qdrant) and by words (Meilisearch) has its services and adapters; it turns on only if both engines and the embedding service are configured, covers files only, and its end-to-end operation is still to be verified. Not built yet: the Memgraph graph.
:::

Two different needs, hence two mechanisms.

| Need | Mechanism | Why |
|---|---|---|
| What must never be missed: who has the right, which information is required | **Deterministic**: explicit rules and links | A similarity search must not decide a permission |
| Finding what may help | **Probabilistic**: hybrid search, meaning (Qdrant) + words (Meilisearch) | Nobody can list in advance everything that will be useful |

## Facts and hidden sheets

An agent that needs a price should not ask another agent for it, nor reread a whole document: each step is a chance to get it wrong. So each Space keeps, next to its documents, what they say.

```text
Office/
├── offer.md                ← the document: what you read and edit
└── .ades/
    └── offer.md.json       ← its sheet, hidden from the explorer
```

```json
{
  "id": "art_3f2a91",
  "file": "offer.md",
  "version": 4,
  "stable_version": 3,
  "facts": [
    { "id": "art_3f2a91#prix", "name": "prix", "value": "129 €", "status": "stable", "from": "document" }
  ]
}
```

**The document is the source.** The database indexes it, and the sheet is a readable copy of that index: delete it, it is written again. Agents cannot write in it, and in a code repository Git ignores it.

### Where facts come from

SIX reads the document after each change, with no model and no token.

| File | What becomes a fact |
|---|---|
| Text, Word, PDF, PowerPoint, Excel | `Price: €129` lines, two-column tables, the header of the file, company numbers, emails, phone numbers, links, colours |
| Canvas (`.acrom`) | The colours, when there are twelve at most |
| Image, video, sound | Dimensions, duration, sound or not |
| 3D model (`.glb`) | Number of triangles and of materials |

Names have no accent and no space: `Prix de vente` gives `prix_de_vente`. A name given twice with two different values is ambiguous, so it is left out. A sentence such as "it costs a little over a hundred euros" gives no fact.

A fact follows its document: in progress like it, stable when it is approved. What you correct by hand stays yours.

### Real things: a client, an invoice, a quote

A fact is a value. What carries it is not always a file: a client has a name and an address, an invoice has an amount, a state and an end date. So there are two kinds of sheet, one for the file and one for the real thing.

```json
{
  "id": "facture_2027-010",
  "type": "facture",
  "facts": [
    { "id": "facture_2027-010#montant", "value": "€2,538", "source": "office/Sales/Invoice 2027-010.md" },
    { "id": "facture_2027-010#date_de_fin", "value": "2027-02-07", "source": "office/Sales/Invoice 2027-010.md" },
    { "id": "facture_2027-010#client", "value": "client_north-street-records", "source": "office/Sales/Invoice 2027-010.md" }
  ]
}
```

SIX creates these sheets when it recognises an invoice, a quote or an insurance certificate, then the client named in it. You can also write one yourself, as JSON or as Markdown:

```md
---
type: client
name: North Street Records
---
Email: hello@northstreet.test
Address: 14 North Street, Leeds LS2 7PN
```

The type can be `client`, `facture`, `devis`, `assurance`, `contrat`, `fournisseur` or `produit`, in French or in English (`invoice`, `quote`, `insurance`…). Dates are kept as `2027-02-07`, and "payable within 30 days" gives the end date.

| Question | Answer |
|---|---|
| Two documents disagree | The most recent one wins. A draft fills a gap, it does not replace a value |
| Is it the same client? | Same company number or same email: yes. Same name only: TWO asks you, and the answer is given in "To review" |
| The same invoice in Word and in PDF | One sheet, if the number, the amount and the client agree |
| The invoice has been sent | It is frozen: it keeps the values of that day. Sent by email from ADES SYSTEM, it takes the state `envoyé` and the date |
| The client moves | The client sheet and the drafts follow. Documents marked as issued do not move |
| The layout is too free to be read by rules | An agent reads it once and its values wait for your confirmation. Beyond five documents at a time, TWO only lists them |
| A document is protected | A value that only this document gives is not shown to the other Spaces |

### Reading a fact without an agent

Every fact has an identifier, `artefact#name`. Three ways to read it, all with the same answer:

- an agent calls `get_fact` with the identifier, with the name to see every match in the project, or with the thing (`North Street Records#adresse`). ONE can do it too, in any of your projects;
- a document writes <code v-pre>{{art_3f2a91#prix}}</code> or <code v-pre>{{office:offer.md#prix}}</code> and shows the value of today;
- the interface calls `GET /api/ui/fact`.

Protections apply: a protected fact is not given to another Space, and its value is not written in the sheet. An agent asks for the value through ADES SYSTEM rather than opening the sheet of another Space, so that the reading is checked and remembered. That memory is what makes the next step possible.

### When a fact changes

```mermaid
flowchart TD
  A["A document changes"] --> B["SIX reads it again<br/>and updates the sheet"]
  B --> C{"Which files used<br/>the old value?"}
  C -->|"they cite it by reference"| D["Nothing to do:<br/>the new value shows"]
  C -->|"they copied it word for word"| E["Replaced in place<br/>new version, no token"]
  C -->|"they rephrased it, or there is a doubt"| F["A task for an agent<br/>of that Space"]
  E --> G["History, and a message from TWO"]
  F --> G
```

Replacing is allowed only when it cannot go wrong: a precise value ("€129", not "blue"), found whole ("€1,129" is not touched), in a text file that is not protected, and that no other fact of the source shares. In every other case, an agent takes over. The previous version can always be restored, and the approved version does not move until the new one is approved.

::: info
Limits: a file is known to depend on a fact when an agent read the source while producing it, or when it cites it. A value you typed yourself in another file is not linked. The state of a document is known only if it is written in it or if ADES SYSTEM sent it. This is built in the desktop application; the server version (Python) does not have it yet.
:::

## Draft or truth

```mermaid
flowchart LR
    A[FOURTH produces] --> B["in progress<br/>draft"]
    B --> C[THREE has it checked]
    C --> D[The human approves]
    D --> E["stable<br/>source of truth"]
```

An agent never promotes its own production to source of truth on its own. Otherwise a mistake becomes a fact, and the next agents build on it.
