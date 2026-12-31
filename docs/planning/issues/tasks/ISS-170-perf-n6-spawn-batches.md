---
id: ISS-170
type: task
title: "N6: pre-serialised spawn batches applied on the frame thread in chunks"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0189
epic: null
blocked_by: []
relates_to: [ISS-242]
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# ISS-170: N6: pre-serialised spawn batches applied on the frame thread in chunks

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0189](../../../src/roadmap/phase-20/M-0189.md) (phase 20) |
| **Status** | open: spike answered on desk 2026-12-27: no batch format until the apply cost is measured in [ISS-242](ISS-242-perf-spawn-batch-measurement.md). See "Spike answer, 2026-12-27" in the desk note |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N6 |

## Summary

Tile objects as a flat spawn batch built on the pool; the frame thread applies it per tile in chunks of about 500 entities (figure from `performance-profiling.md:40`).


## Owner decision (2026-12-11)

N6 decided 2026-12-11: research spike first (measure the apply cost before any batch format is built).
## Falsification

- Apply time per 1,000 entities falls by at least 40 % on Spandau, with the `profile` layer, or falsified.
- Handle indices stable across the batch; deterministic spawn order.

## Research (2026-12-23)

Desk research note: [spawn cost and tile coordinator, 2026-12-23](../../../dev/research/iss157-161-170-spawn-cost-2026-12-23.md).

- Answered: Bevy 0.20.x provides `Commands::spawn_batch` and `insert_batch`, with the bounds and the `ChildOf` case (§4.2). OPTS uses neither.
- Answered: transform static-subtree optimisation is on by default and not changed by OPTS (§4.3).
- Open: Bevy 0.20 release notes were not read (blocked). The 40 % falsifier needs the apply cost measured apart from recording: procedure in §4.5.
- Open for the owner: a micro bench, then a Spandau profile run on an idle machine.
