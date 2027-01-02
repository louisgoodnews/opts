---
id: OPTS-160
type: task
title: "Tile-parse coordinator: `is_known` scans the queue on every request; in-flight limit is fixed at 2"
status: blocked
resolution: null
priority: critical
severity: null
milestone: M-0188
epic: null
blocked_by: []
relates_to: []
commits: [c2942f39, 95eaa2bd, 6efed867]
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-160: Tile-parse coordinator: `is_known` scans the queue on every request; in-flight limit is fixed at 2

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0188](../../../src/roadmap/phase-20/M-0188.md) (phase 20) |
| **Status** | blocked: the cold and warm times of the three maps need the game installation, and the coordinator bench needs an idle machine. |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 6; §7.2 item 3 |

## Summary

`coordinator.rs:77-81` linear scan, called from `:39-42`, quadratic for large maps. `PREFETCH_IN_FLIGHT` is 2 (`crates/opts-world-load/src/load_job.rs:25`) on a 16-thread machine. Cold-cache open item at `docs/planning/BOARD.md:320` (Köln cold about 4 s, warm 0.2 s).

## Owner decision (2026-12-11)

R6 approved: go ahead: key set for the queue lookup, in-flight prefetch limit from the logical core count.

## Acceptance

- Coordinator bench at 100, 1,000, 5,000 queued tiles shows no quadratic growth.
- In-flight limit from logical core count (`opts-hardware`), recorded.
- Cold and warm times of the three reference maps recorded (Q7).

## Research (2026-12-23)

Desk research note: [spawn cost and tile coordinator, 2026-12-23](../../../dev/research/iss157-161-170-spawn-cost-2026-12-23.md).

- Answered: the linear scan is real, but the game keeps the coordinator at no more than two keys per frame (`streaming.rs:24-30`), so it is quadratic only for a direct caller such as the existing bench (§5.1-§5.2).
- Answered: FIFO order must be kept by any key set; `cancel` and `retain` must update it too (§5.3).
- Answered: `PREFETCH_IN_FLIGHT` is a constant 2, not a core count; `opts-hardware` exposes `logical_cores`, but `opts-world-load` does not depend on it (§5.4-§5.5).
- Open for the owner: the bench run, and cold and warm timings of the three maps (§5.6).

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Priority P0. Evidence: Owner decision, Acceptance and Research (read). The ticket cites `load_job.rs:25` for the constant; in this pass the window is read from `job.parsed.max_in_flight()` in `prefetch_tiles` of the world-load `streaming.rs` (read, about lines 20-31); `load_job.rs` was not opened. The ticket's status says the in-flight limit now follows the core count (`6efed867`, half the logical cores, clamped 2 to 8). Not re-checked in this pass (unverified).

Open questions: 2.

### Q1. Cold and warm times of the three reference maps: who measures them?

The ticket's Acceptance asks for cold and warm times of three maps (BOARD line 320 gives Köln: cold about 4 s, warm 0.2 s). They need the game installation.

- **(a) Owner runs the cold and warm timing on the three maps on the machine with the install.** Benefit: the number is real. Cost: owner time. Risk: low.
- **(b) Agent runs it if the install is present on the agent machine.** Benefit: no owner time. Cost: the agent's machine may not match the owner's.
- **Recommendation: (a)**, recorded with the machine's core count, since the in-flight limit now depends on it. **If deferred:** the Acceptance item stays open; the merged change has no before-and-after number for cold loading.
- **Owner needs to provide:** the three timings (cold, warm) and the core count of the machine.

### Q2. Accept the in-flight limit "half the logical cores, 2 to 8" as the recorded rule?

The Acceptance says "recorded". The status says it is done (`6efed867`).

- **(a) Accept the rule as written and record it in the ticket.** Benefit: closes the item. Cost: none. Risk: the rule is a guess until Q1 measures it.
- **(b) Hold it until the bench at 100, 1,000 and 5,000 queued tiles is done.** Benefit: measured. Cost: time.
- **Recommendation: (a) now, checked by (b) in the bench.** **If deferred:** the clamp stays in code, unmeasured.
- **Owner needs to provide:** nothing beyond Q1.

### Decision order for this ticket
Q1 (the timings); the bench at 100 to 5,000 tiles needs no owner decision and can run in parallel.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The owner measures cold and warm times on the machine with the install and records the core count; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: Accept "half the logical cores, 2 to 8" as the recorded rule; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).

## Swarm b08 (2027-01-02)

2027-01-02 swarm b08: blocked, the cold and warm times of the three maps need the game installation, and the coordinator bench needs an idle machine. Checked on `origin/master`: the in-flight limit follows the core count (`6efed867`, used in `crates/opts-world-load/src/tile/streaming.rs:29`) and is recorded (decision [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md), Q2). Open: the bench figures at 100, 1,000 and 5,000 queued tiles (`crates/opts-benchmark/benches/coordinator.rs`) and the map times.
