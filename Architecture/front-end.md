---
title: "Front end"
group: "Under the hood"
order: 6
---

# Front end

The front end has one particularity: **the mock-up is the application.** The interactive design file, `design/Acrom.dc.html`, is rendered as it is, and the code only replaces its dummy data with real data.

```mermaid
flowchart LR
  A["design/Acrom.dc.html<br/>screens, texts, styles"] --> B["proto/runtime.ts<br/>renders the mock-up"]
  B --> C["proto/live.ts<br/>plugs in real data"]
  C --> D["The application"]
  E["proto/workspace.ts<br/>Space editors"] --> D
  F["proto/importer.ts<br/>projects, History, Stats"] --> D
  G["proto/voice.ts<br/>dictation and reading"] --> D
  C <-->|"/api/ui/**"| H["Server"]
```

## Why

Recoding a mock-up always gives an "almost the same" application. Here the designer and the application cannot drift apart: there is only one file.

## The building blocks

| Need | Tool |
|---|---|
| Document editor | TipTap |
| Code editor | Monaco, the VS Code engine |
| Design canvas | Konva |
| Word, Excel | read and written server side |
| Adobe XD import | read in the browser (`proto/xd.ts`) |
| PNG, JPG, SVG, PDF export | `proto/export.ts` |
| Voice | browser speech recognition and synthesis (Chrome, Edge) |

## Known limits

- Some screens still show the sample data of the mock-up.
- This approach is good for validating the product. The target front end (`apps/web`) will be made of ordinary Vue components.
