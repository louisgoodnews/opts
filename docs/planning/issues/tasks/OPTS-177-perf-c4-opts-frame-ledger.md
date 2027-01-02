---
id: OPTS-177
type: task
title: "C4: new crate `opts-frame-ledger` (L2) or extension of `opts-stream-budget`"
status: backlog
resolution: null
priority: critical
severity: null
milestone: M-0199
epic: null
blocked_by: []
relates_to: []
commits: []
labels: [deferred]
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-177: C4: new crate `opts-frame-ledger` (L2) or extension of `opts-stream-budget`

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0199](../../../src/roadmap/phase-20/M-0199.md) (phase 20) |
| **Status** | deferred: until the N1 design is signed off (owner, 2026-12-11, `docs/src/roadmap/phase-20/M-0199.md`) |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §6 C4 |

## Summary

Work-budget ledger (N1) replacing the fixed 8 ms streaming budget and the one-tile-per-frame rule (`load_job.rs:90-91`). Audit leaves crate versus extension to the owner.


## Owner decision (2026-12-11)

C4 decided 2026-12-11: follows once the N1 design (OPTS-165) is signed off, then decide.
## Decision needed

- ADR 0068 (not yet written; proposed number), recording crate or extension.
- p99 below 25 ms during streaming (estimate).

## Research (2026-12-24)

[Desk research note](../../../dev/research/iss177-2026-12-24.md): the only budget is `FrameBudget` (8 ms, one tile per frame at zero). Crate or extension depends on which systems call the ledger, and the N1 design it depends on is still missing.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. Deferred until the N1 design (OPTS-165) is signed off. Nothing is decided.

**Premise check (verified).** The only budget is `FrameBudget` in `crates/opts-stream-budget/src/frame.rs`, with the entity cap `TILE_SPAWN_ENTITY_CAP = 500` at line 7. Its consumers include `opts-world-load` (`tile_build.rs`, `load_job.rs`, `tile/streaming.rs`), `opts-tile-loading` and `opts-game` (`in_game/mod.rs`), verified by grep for the crate name.

### Question 1. New crate `opts-frame-ledger`, or an extension of `opts-stream-budget`?

- **(A) Extend `opts-stream-budget`** (recommended). Benefit: the budget type, its consumers and its tests already live there; no new ADR (ADR 0068 is then not needed). Cost: the crate grows across systems. Risk: moderate, because the ledger will call more systems than streaming.
- **(B) New L2 crate `opts-frame-ledger`.** Benefit: a clear boundary for several cost classes. Cost: a new crate, ADR 0068, and a move of the consumers. Risk: an early boundary before the N1 design exists.

**Recommendation: (A)**, revisited only if the N1 design needs a boundary the existing crate cannot hold. **If the owner defers:** no change.

**Owner provides:** the choice, after the N1 design.

### Question 2. What p99 target applies during streaming?

The ticket's estimate is p99 below 25 ms during streaming. The current worst Spandau frame is 36.9 ms after step 2 (`docs/src/architecture/streaming-performance.md` §9, second-hand from the state note). **Recommendation:** set the number from the OPTS-165 baseline, not now. **If the owner defers:** the 25 ms remains an estimate.

**Owner provides:** the target number after the baseline run.

**Evidence gaps.** The consumers list is from grep; I did not read each call site.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Extend `opts-stream-budget`; no new crate; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: The p99 target comes from the OPTS-165 baseline; 25 ms stays an estimate; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
