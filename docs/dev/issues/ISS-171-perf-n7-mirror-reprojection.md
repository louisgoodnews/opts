# ISS-171: N7: mirror image reprojection (render at low rate, reproject in between)

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0187](../../src/roadmap/phase-20/M-0187.md) (phase 20) |
| **Status** | approved: adopt with the mirror refresh change (owner, 2026-12-11) |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §5 N7 |

## Summary

A mirror image changes slowly; render at a low rate and reproject the last image onto the mirror plane using the player's movement. Estimate: under 0.5 ms per frame replacing 4.5 ms per mirror at rate 2 (`lod-culling.md:122-124`).


## Owner decision (2026-12-11)

N7 decided 2026-12-11: adopt, together with the mirror refresh change (Q1, ISS-180), checked visually (Q10, ISS-189).
## Falsification

- Frame CPU at rate 1, rate 2 and reprojection; visual diff against full-rate reference within the shadow-test noise floor.
- Falsified if a stale mirror is visible (`lod-culling.md:129`). Needs owner approval (Q10).
