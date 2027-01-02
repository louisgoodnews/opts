---
id: OPTS-165
type: task
title: "N1: frame work-budget ledger across systems"
status: backlog
resolution: null
priority: critical
severity: null
milestone: M-0186
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-165: N1: frame work-budget ledger across systems

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0186](../../../src/roadmap/phase-20/M-0186.md) (phase 20) |
| **Status** | open: adopted by the owner 2026-12-11; no design or code yet (M-0186 not started) |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N1; §6 C4 |

## Summary

Every system that spawns or computes work registers a cost class with a per-frame budget in microseconds, derived from measured p90 of recent frames; work that does not fit is queued, not dropped. Extends `opts-stream-budget` (`cap.rs`, `frame.rs`).


## Owner decision (2026-12-11)

N1 decided 2026-12-11: adopt, as the frame ledger of M-0186. Changed 2026-12-11: replaces the earlier "research spike first". C4 (OPTS-177) follows once the N1 design is signed off.
## Falsification

- Falsified if p99 does not fall on the 60 s drive, or time to the last tile grows beyond the owner's threshold.
- Deterministic order from `opts-stream-budget/src/order.rs` kept.

## Research (2026-12-24)

[Desk research note](../../../dev/research/iss165-2026-12-24.md): the only budget today is the 8 ms wall-clock streaming budget, and frame times are already held in the render stats. The written design still needs the frame target, the cost classes and the p90 window.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. The frame target is decided (OPTS-185); the ledger design is not written, and the baseline has changed since the ticket was written.

**Premise check.** The ticket and OPTS-157 cite 40 to 80 ms spawn frames. The current docs give the worst Spandau frame as 166 ms at the 2026-10-18 baseline, 61 to 81 ms after step 1, and 36.9 ms after step 2 (`docs/src/architecture/streaming-performance.md:31` and §9; the 36.9 ms figure is from the state note, second-hand). The entity cap is in code: `TILE_SPAWN_ENTITY_CAP = 500` at `crates/opts-stream-budget/src/frame.rs:7` (verified). Its first slice landed on 2026-12-25 (commit `fbaab6c7`, per state note). So the ticket's premise is stale.

### Question 1. Is a full ledger needed, or does the measured baseline already meet the target?

- **(A) Write the ledger design now** (frame target, cost classes, p90 window), as the ticket's owner decision says. Benefit: follows the adopted direction. Cost: design and code in a new or extended crate (OPTS-177 decides that). Risk: building a mechanism for a problem that may already be smaller.
- **(B) Re-baseline on current master first, then decide** (state note §2.5 and §3). Benefit: a decision from real numbers: worst frame, p99, frames above 50 ms, and time to last tile on the Spandau flight, five repetitions. Cost: one owner run. Risk: none.
- **(C) Close the ledger if the baseline meets the 50 ms milestone** (the milestone in `streaming-performance.md:45` is "no frame above 50 ms from streaming"). Risk: the owner's p99 target may be stricter than the milestone.

**Recommendation: (B).** Write the design only after the baseline. **If the owner defers:** M-0186 stays not started; the cap already limits spawn work per frame.

**Owner provides:** one five-repetition run of the Spandau flight on the owner's machine, and confirmation that the 50 ms milestone is the p99 target, or a different number.

### Question 2. What metric does the 30 % time-to-last-tile rule use?

The owner set 30 % growth as the threshold (OPTS-181, 2026-12-12). No metric exists yet; the state note says time to last tile is not in the trace. Options: (A) wall-clock time from the first streaming request to the last tile spawned, on a fixed flight, median of five runs (recommended); (B) a frame count; (C) no metric, keep the threshold as a placeholder.

**Recommendation: (A).** Add the span in a later build (one small change). **If the owner defers:** the 30 % rule cannot be applied to any change.

**Owner provides:** confirmation of the flight and of the definition.

**Evidence gaps.** The 500-entity cap and the ledger's absence are verified. The state note's p99 and frame figures were not re-measured.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Measure the baseline again, then decide on the full ledger; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: Wall clock from the first streaming request to the last tile spawned, fixed flight, median of five; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
