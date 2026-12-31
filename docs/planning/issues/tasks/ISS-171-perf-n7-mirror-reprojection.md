---
id: ISS-171
type: task
title: "N7: mirror image reprojection (render at low rate, reproject in between)"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0187
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# ISS-171: N7: mirror image reprojection (render at low rate, reproject in between)

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0187](../../../src/roadmap/phase-20/M-0187.md) (phase 20) |
| **Status** | open: adopted 2026-12-11 with the mirror refresh change; no reprojection code yet (M-0187 not started) |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N7 |

## Summary

A mirror image changes slowly; render at a low rate and reproject the last image onto the mirror plane using the player's movement. Estimate: under 0.5 ms per frame replacing 4.5 ms per mirror at rate 2 (`lod-culling.md:122-124`).


## Owner decision (2026-12-11)

N7 decided 2026-12-11: adopt, together with the mirror refresh change (Q1, ISS-180), checked visually (Q10, ISS-189).
## Falsification

- Frame CPU at rate 1, rate 2 and reprojection; visual diff against full-rate reference within the shadow-test noise floor.
- Falsified if a stale mirror is visible (`lod-culling.md:129`). Needs owner approval (Q10).

## Research (2026-12-24)

[Desk research note](../../../dev/research/iss171-2026-12-24.md): mirror pictures are plain render targets on a standard material, so reprojection needs a custom material and virtual panels must be excluded. A plane warp is exact only for rotation, so the visual check must include translation.
