# ISS-172: N8: arc-length lookup tables for lane geometry (research)

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0195](../../src/roadmap/phase-20/M-0195.md) (phase 20) |
| **Status** | approved: research spike first, against C1 (owner, 2026-12-11) |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §5 N8 |

## Summary

Each lane polyline gets a cumulative arc-length table and a 1 m sample table, so `point_at(s)` is one lookup and one interpolation. Used in `blocked_by_obstacle` and `add_phantoms` (`obstacles.rs:57-68`, `:88-112`). Estimate 5× to 20× on that pass (not measured).


## Owner decision (2026-12-11)

N8 decided 2026-12-11: research spike first, measured against the lane index of C1 (M-0196).
## Falsification

- Outputs agree to 1e-9 m; falsified if speed-up is below 3×.
- Memory per lane measured on the three maps.
