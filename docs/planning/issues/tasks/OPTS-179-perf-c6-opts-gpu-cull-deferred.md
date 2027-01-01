---
id: OPTS-179
type: task
title: "C6: custom GPU-driven culling (`opts-gpu-cull`) is deferred"
status: backlog
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: []
labels: [deferred]
created: 2026-12-11
updated: 2026-12-25
---

# OPTS-179: C6: custom GPU-driven culling (`opts-gpu-cull`) is deferred

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | not assigned: deferred (no milestone in phase 20; revisit after M-0183 and M-0189) |
| **Status** | deferred: by the owner 2026-12-11, no milestone (`docs/src/roadmap/phase-20/README.md`) |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §6 C6; §4 item 15 |

## Summary

Bevy's `GpuPreprocessingMode::Culling` already culls on the GPU when the device supports it (`instancing-research.md:46`). Revisit only if `render.stats` shows extraction or CPU visibility passes as the limit (`lod-culling.md:122-124`), after P0 items 3 and 5.


## Owner decision (2026-12-11)

C6 decided 2026-12-11: deferred, recorded as deferred. Not created in phase 20.
## Revisit condition

- Not created in phase 20. No ADR number reserved.
- Re-opened only by a measured extraction share in the `profile` layer (M-0183 protocol).

## Research (2026-12-24)

[Desk research note](../../../dev/research/iss179-2026-12-24.md): Bevy already picks GPU culling for the adapter and OPTS does not override it. Bevy's `NoCpuCulling` switch is unused and worth testing before any custom pass; the revisit needs a timing-layer share that `render.stats` does not give.

## Decision brief (2026-12-31)

No open question found. The owner deferred the item on 2026-12-11 and its revisit condition is already set: a measured extraction or CPU visibility share in the `profile` layer (M-0183 protocol). No decision is needed now.

For the record (not a question): the research note says Bevy's `NoCpuCulling` switch is unused and worth testing before any custom pass. That is a future measurement, not a decision. Source: `docs/dev/research/iss179-2026-12-24.md` (not re-read by me).
