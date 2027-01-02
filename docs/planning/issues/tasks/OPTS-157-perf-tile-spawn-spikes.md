---
id: OPTS-157
type: task
title: "Tile subtree spawn causes 40 to 80 ms frames: spread spawning with an entity budget"
status: blocked
resolution: null
priority: critical
severity: null
milestone: M-0186
epic: null
blocked_by: []
relates_to: []
commits: [a7bfeb65]
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-157: Tile subtree spawn causes 40 to 80 ms frames: spread spawning with an entity budget

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0186](../../../src/roadmap/phase-20/M-0186.md) (phase 20) |
| **Status** | blocked: the Spandau trace and the five-repetition frame-time measurement need the owner machine and a game run. |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 3; §5 N1 |

## Summary

The profile records 40 to 80 ms frames during a tile subtree spawn and 23 ms `propagate_parent_transforms` spikes (`docs/src/architecture/performance-profiling.md:33-36`); the doc names the fix at `:40`. The existing 8 ms streaming budget (`hybrid-streaming.md:65`) and the one-tile-per-frame rule (`load_job.rs:90-91`) are the starting point.

## Owner decision (2026-12-11)

R3 approved: go ahead with the tile spawn budget (frame ledger, C4); a visible spawn delay is accepted (Q2).

## Acceptance

- p99 and max frame time over a 60 s Spandau drive, with and without the ledger, five repetitions.
- Time to the last tile reported; growth threshold 30 % (owner, Q2, 2026-12-12).
- Spawn order deterministic for a fixed input.

## Research (2026-12-23)

Desk research note: [spawn cost and tile coordinator, 2026-12-23](../../../dev/research/iss157-161-170-spawn-cost-2026-12-23.md).

- Answered: spawn paths and the budget's coverage (FrameBudget is checked per step and per object, not inside a step; the one-tile-per-frame citation `load_job.rs:90-91` is stale, the rule is at `tile/streaming.rs:161-163`); a cap belongs in `opts-stream-budget/src/frame.rs` (§3.1-§3.3).
- Open: which step causes the 40 to 80 ms frame and the recording/apply split. Needs a Spandau trace on an idle machine (owner, §3.4, §6).
- Note: a single NF6D object can spawn about 1,500 entities, so an object-level cap is not enough; the cap must count parts (§3.2).

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Priority P0 (critical). Evidence: Owner decision, Acceptance and Research (read). The entity cap is merged in `a7bfeb65` (ticket status). Code pointers in the ticket (`opts-stream-budget/src/frame.rs`, `tile/streaming.rs:161-163`) were not re-read here (unverified).

Open questions: 2.

### Q1. Which step causes the 40 to 80 ms frame, and does the cap fix it?

The research cannot tell: it needs a trace of a Spandau drive on an idle machine. The cap is merged but its effect is not measured.

- **(a) Owner runs a trace on an idle machine, then the five-repetition measurement (p99 and max frame time over 60 s, with and without the ledger).** Benefit: the fix is measured; the step is found. Cost: owner machine time; one trace and ten runs. Risk: low.
- **(b) Accept the merged cap without measurement.** Benefit: none needed. Cost: the P0 claim is unverified.
- **Recommendation: (a).** **If deferred:** the cap stays merged and untested against the 30 % growth threshold; the frame spike question stays open.
- **Owner needs to provide:** an idle machine, the Spandau drive, and the trace.

### Q2. The acceptance threshold and the deterministic order check.

The owner set the growth threshold at 30 % (Acceptance, Q2, 2026-12-12 per the ticket). The ticket also asks for deterministic spawn order for a fixed input.

- **Recommendation:** keep 30 %; agent writes the order test. No owner decision needed beyond the run. **If deferred:** the order test is missing.
- **Owner needs to provide:** nothing beyond Q1.

### Decision order for this ticket
Q1: the measurement decides whether the cap is enough.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: A trace on an idle machine, then five repetitions with and without the ledger. The run is the owner's; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: Keep 30 %; an agent writes the order test; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).

## Swarm b08 (2027-01-02)

2027-01-02 swarm b08: blocked, the Spandau trace and the five-repetition frame-time measurement need the owner machine and a game run. Checked on `origin/master`: the entity cap `a7bfeb65` is there. No acceptance item on p99, max frame time or time to the last tile has a figure. The spawn-order test (decision [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md), Q2) is still to be written.
