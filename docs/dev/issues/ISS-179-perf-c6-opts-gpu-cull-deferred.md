# ISS-179: C6: custom GPU-driven culling (`opts-gpu-cull`) is deferred

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | not assigned: deferred (no milestone in phase 20; revisit after M-0183 and M-0189) |
| **Status** | deferred (owner, 2026-12-11) |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §6 C6; §4 item 15 |

## Summary

Bevy's `GpuPreprocessingMode::Culling` already culls on the GPU when the device supports it (`instancing-research.md:46`). Revisit only if `render.stats` shows extraction or CPU visibility passes as the limit (`lod-culling.md:122-124`), after P0 items 3 and 5.


## Owner decision (2026-12-11)

C6 decided 2026-12-11: deferred, recorded as deferred. Not created in phase 20.
## Revisit condition

- Not created in phase 20. No ADR number reserved.
- Re-opened only by a measured extraction share in the `profile` layer (M-0183 protocol).
