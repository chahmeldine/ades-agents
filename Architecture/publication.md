---
title: "Publishing"
group: "Under the hood"
order: 9
---

# Publishing

How a project goes from "on my computer" to "online". Code: `apps/api/acrom/human.py`.

```mermaid
sequenceDiagram
  actor U as You
  participant T as TWO
  participant S as ADES SYSTEM server
  participant V as Vault
  participant G as GitHub
  participant W as Vercel
  participant R as Render
  U->>T: deploy
  T-->>U: shall I put it online? Yes / No
  U->>S: Yes
  S->>V: I need these accesses
  S->>G: private repository + push
  S->>W: deploys the site
  S->>R: deploys the API
  S-->>T: the three results
  T-->>U: ✓ addresses, filed in Links
```

## The guarantees

- **The request comes from a person.** No agent has a publishing tool.
- **Only approved files leave.** A single draft blocks publishing.
- **The repository created is private.** History is added to, never force-pushed.
- **Keys do not go through the model.** The server takes them from the Vault at call time.
- **Every step is reported**, success or failure, and the mission becomes "blocked" if one fails.
