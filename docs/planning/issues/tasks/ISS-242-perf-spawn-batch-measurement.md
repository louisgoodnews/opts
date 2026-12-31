---
id: ISS-242
type: task
title: "measure the apply cost of tile spawns before any spawn batch"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0189
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-27
updated: 2026-12-27
---

# ISS-242: measure the apply cost of tile spawns before any spawn batch

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0189](../../../src/roadmap/phase-20/M-0189.md) (phase 20) |
| **Status** | open: not Ready. Micro bench first; the Spandau profile run needs the owner's machine |
| **Area** | performance, tile spawn |

## Summary

[ISS-170](ISS-170-perf-n6-spawn-batches.md) asks for a 40 % cut in apply time per 1,000 entities, measured on Spandau with the `profile` layer. OPTS uses no `spawn_batch` or `insert_batch` today (grep of `crates/`: no hit), and the 500-entity batch size comes from the profiling doc as a suggestion, not a measurement. The desk note `docs/dev/research/iss157-161-170-spawn-cost-2026-12-23.md` (sections 4 and 6) gives the procedure.

## Acceptance criteria

- Read the Bevy 0.20 release notes and migration guide (not read on 2026-12-23: bevy.org refused the connection). Record any change to `spawn_batch`, `StaticTransformOptimizations` or the hierarchy in the ISS-170 note.
- Micro bench in `crates/opts-benchmark`: 1,000 entities with three parts each, `spawn` per part against `spawn_batch`. Parents spawned first. Time the World apply only.
- Spandau baseline with `OPTS_SYSTEM_TIMING` (`profile` layer, five repetitions, `performance-measurement-protocol.md`). Record the `ApplyDeferred` systems and the `tile.elements.objects` span.
- Decision rule as in ISS-170: falsified if apply time per 1,000 entities falls by less than 40 %.

## Owner note

The Spandau profile run needs the owner's machine and game data. The agent cannot run it.

## Clean-room note

Spandau is run from the owner's installation; no OMSI asset is copied (ADR-0002).
