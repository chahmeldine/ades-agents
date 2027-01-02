---
title: "Projects, Spaces and missions"
group: "How it is designed"
order: 3
---

# Projects, Spaces and missions

## How things are filed

```mermaid
flowchart TD
    P["Project = a folder"] --> S1["Coding Space<br/>editor, terminal"]
    P --> S2["Design Space<br/>canvas"]
    P --> S3["Documentation Space<br/>documents"]
    S1 --> A1["files"]
    S2 --> A2["boards, images"]
    S3 --> A3["pages"]
```

A **project** is a real folder on disk. A **Space** is a subfolder with its tool, its agents and its specs. Everything can be opened without ADES SYSTEM.

## A mission

Every agent action is a mission. That is what answers "who did this, and what did it cost?".

```mermaid
stateDiagram-v2
    [*] --> InProgress: an agent or a person asks
    InProgress --> Approved: produced then checked by THREE, stable by itself
    InProgress --> ToApprove: you asked to see first, or protected Space
    InProgress --> Question: information missing, or stuck
    Question --> InProgress: you answer, the mission resumes where it stopped
    ToApprove --> Approved: the human accepts
    ToApprove --> InProgress: the human refuses, redo
    Approved --> [*]
```

**ADES SYSTEM works on its own.** What THREE has checked becomes `stable` without waiting for you: you can edit everything or go back to an earlier version. You step in only in three cases:

- **You asked for it**: "show me first", "I want to approve", or an instruction in the Space specs. The mission stops at "To approve".
- **Information is missing**: THREE asks you a precise question in its discussion (FOURTH never talks to you: it passes it to THREE). Your answer restarts the mission.
- **It is stuck**: after two redos refused by the check, THREE asks you what to change instead of giving up.

In a Space (or file, or fact) protected against writing, nothing becomes stable without you. `ACROM_VALIDATION=manual` restores human approval everywhere.

Each mission keeps: the request, who made it, the agent that ran it, the model, the tools called, tokens read and written, cost and duration. The **History** lists them, **Stats** adds them up.

## The glass box

Everything an agent produces can be edited by hand, in the same data model. There is no "agent" version and "human" version of a file.
