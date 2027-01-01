# 0080: OPTS-047: career is in scope; the first slice is the money part and waits for M-0156

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the decision agent, under the owner's delegation of 2026-12-27
- **Scope:** [OPTS-047](../planning/issues/gaps/OPTS-047-career-and-progression.md); milestone [M-0167](../src/roadmap/phase-18/M-0167.md); relates to [M-0156](../src/roadmap/phase-16/M-0156.md) (cash desk)

## Context
The vision promises a single-player career with progression ([vision](../src/vision.md)). No milestone planned it until the owner put it in scope on 2026-11-22 (M-0167, proposed, scope confirmation pending). The code has a placeholder `career.rs` in `opts-game`, with no integration test. Two money fields exist; the cash-desk ledger on base is the desk model that M-0156 builds. The memo of 2026-12-27 recommends option B, with the money part on the cash-desk model.

## Options
- **A.** Career in the first slice with money, vehicles and shifts together. Medium cost; two money models risk.
- **B.** Career in scope, but only after M-0156; the first slice is the money part only, on the cash-desk model.
- **C.** Out of scope; the vision line is changed. Not chosen: it would change the vision, which is an owner-only change.

## Decision
Option B. Career is in scope. The first slice is the money part only: money in the state, fed from the cash desk of M-0156. It starts after M-0156 is done. Vehicles, shifts and rankings are not in the first slice.

The vision line is not changed. The decision is consistent with it.

## Consequences
- There is one money model: the cash desk of M-0156. The placeholder values in `career.rs` stay until the costs and the fare are set.
- Costs and the fare are still the owner's (the ticket's section 3.4). They are not decided here; they are an open owner question.
- The next step is the money-model page that M-0156 references (the ticket's first step). No code in this change.
- M-0167's scope confirmation is recorded here; its status line may be updated when the milestone is next edited.
- Economy numbers of any paid add-on are not used as a source (ADR-0002).
