---
title: "Design system"
---

# Design system

The identity of ADES SYSTEM: **a violet night, a single accent colour, few words.** What is shown below is drawn from the project tokens (`app-manifest/design-tokens.json`, taken from the mock-up): if a token changes, this page changes.

<DesignSystem />

## The logo

Three linked hexagons forming an **A**. It also sums up the product: autonomous units, held together by a structure.

## The characters

The agents have a face: a head, and **as many eyes as their level**. You know who you are talking to before reading its name.

![The six levels of agents, recognisable by their number of eyes](../architecture/assets/ades-logique.webp)

When an agent works, its head animates. The animation stops if the system asks to reduce motion.

## Interface rules

| Rule | Why |
|---|---|
| Usable at 14 as at 65 | if a non-technical person hesitates, the screen is wrong |
| Few words, clear icons, no jargon | it must be understood without a manual |
| **Violet is the only status colour** | no red / orange / green code to learn |
| Everything else in grey | the project content must stand out, not the tool |
| An action appears only when it makes sense | "Export" shows only if something is selected |

## For an agent or a developer

- The visual reference is `design/Acrom.dc.html`, an interactive mock-up. The application renders it as it is and only plugs in the data.
- Think in semantic terms (`primary`, `surface`), never raw values.
- Never replace a block of the mock-up with a home-made interface. Every addition is noted in the decision log.
