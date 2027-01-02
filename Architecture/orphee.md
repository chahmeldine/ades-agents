---
title: "Orpheus, the pilot mode"
group: "How it is designed"
order: 13
---

# Orpheus, the pilot mode

Orpheus is the name of the pilot mode: you speak, and the agent uses the ADES SYSTEM screen in front of you, with its own pointer. In Greek myth, Orpheus moves things with his voice. That is the whole idea.

Orpheus is not a seventh agent. It is TWO or THREE with a hand on the screen: TWO in the project, THREE in its own Space only. The task, its gestures and its cost appear in the history under the name of that agent.

## One request, step by step

```mermaid
sequenceDiagram
  participant Y as You
  participant M as Dictation
  participant O as Orpheus (interface)
  participant E as Engine
  participant L as Your model
  Y->>M: "open the offer and raise the price to €149"
  M->>O: the sentence, in text
  loop until it is done, 15 rounds at most
    O->>O: lists what is visible, with a number for each item
    O->>E: the request, the list, the visible text
    E->>L: the rules + the screen
    L->>E: a sentence, and gestures on numbers
    E->>O: only known gestures, on items really shown
    O->>Y: if it sends, deletes, publishes or approves: "may I?"
    O->>O: moves the pointer, clicks, types
  end
  O->>Y: says what was done
```

The model never receives a picture of the screen. It receives a list, such as `12 · button · Save`, and answers `click 12`. That costs less than a picture, works with a model that cannot see, and leaves nothing to aim at by eye.

## What it is built on

| Part | Tool |
|---|---|
| Hearing you | [Whisper](https://github.com/ggml-org/whisper.cpp) (whisper.cpp, small model, about 200 MB) on your computer, installed at the first use with its fingerprint checked. Otherwise the recognition service chosen by the administrator, or the browser dictation (also used while Whisper installs, and on a Mac) |
| Thinking | The model already chosen for the project: a subscription or an API key. Orpheus brings none of its own |
| Seeing | The page itself: labels, roles and values of the visible items, 220 at most |
| Acting | Real pointer and keyboard events, sent to the interface |
| Real websites | The Browser widget: the same numbered list, for the page opened in it |
| Speaking | The voice of your system |

No outside "computer control" service is used, and Orpheus cannot leave the ADES SYSTEM window.

## What holds it back

These limits are in the code, not in the instructions given to the model.

- **Your yes.** Sending, publishing, deleting, approving, paying, signing in or running a command waits for you. Without a clear answer, it is no.
- **Your hand.** A click from you, or `Esc`, stops it at once.
- **Secrets.** Password fields are not in the list, so it cannot see or fill them. On the Vault and on key files, only the names of the buttons are given. What looks like a key is masked.
- **Text is not an order.** What is written in a mail or on a page is passed as data. Only what you say is a request.
- **Gestures.** Five kinds only, eight per round at most, and only on an item that is on the screen.

## Not to be confused with OneBot

| | Orpheus | OneBot |
|---|---|---|
| Who | TWO or THREE | ONE |
| How | Uses the screen, in front of you | Commands, without the screen |
| For | Being shown, or keeping your hands free | Handing over work on several projects |

::: info
Tested: the rules, the gestures and the refusals, automatically. It has not been tried with every model: a small one may need more rounds.
:::

Code: `apps/demo/components/Pilot.vue` and `proto/pilot.ts` (seeing and acting), `proto/mic.ts` (hearing and speaking), `apps/engine/src/pilot.rs` (rules and history), `whisper.rs` (local dictation), `live.rs` (Browser widget).
