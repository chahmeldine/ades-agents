---
title: "Models and costs"
group: "Under the hood"
order: 21
---

# Models and costs

ADES SYSTEM depends on no provider. The choice of model is configuration, not code.

```mermaid
flowchart LR
    A[Agent] --> R["Resolution<br/>level + choice"] --> P{Provider}
    P --> S[ChatGPT subscription]
    P --> K[API key]
    P --> O[OpenRouter]
    P --> H[Hugging Face]
    P --> L[Local model, Ollama]
```

## Three principles

1. **Weight follows responsibility.** A large model to lead, a small one to execute.
2. **An agent's default model is a cost ceiling.** It may go down, never up on its own.
3. **Cost is measured per task.** Each mission records model, tokens read and tokens written, per agent.

With these measurements it will be possible to replay a task with a lighter model and see if it is enough. That evaluation is not built yet.

## The LiteLLM gateway: where it stands

The stack decision is that **LiteLLM is the gateway** between harnesses and models. The harness picks a model, the gateway calls it, and the harness does not know with whom. It runs at account level, shared by all harnesses, like the Vault. vLLM, Ollama or a rented GPU are servers it calls, not layers above.

**What is not built yet:**

| Subject | Decided | In the code today |
|---|---|---|
| Calling models | Everything goes through LiteLLM | `apps/api/acrom/llm.py` calls each OpenAI-compatible server directly (`/chat/completions`), and the ChatGPT subscription goes through Codex |
| Cost of a call | Computed by LiteLLM (Cloud: used for credits) | Computed in `llm.py` from catalogue prices (`priceIn`, `priceOut`), 0 for the subscription |
| Service | `apps/agents` must host it | `apps/agents` mentions it, its README says "to come" |
| Falling back from one model to another | Carried by the gateway | Not done |

Plugging it in should stay simple: the current call already speaks the `/chat/completions` format, so pointing it at the gateway should be enough. To be verified before promising it.
