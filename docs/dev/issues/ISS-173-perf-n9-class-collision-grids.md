# ISS-173: N9: static CSR collision grid and per-class traffic grids

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0196](../../src/roadmap/phase-20/M-0196.md) (phase 20) |
| **Status** | approved: research spike first (owner, 2026-12-11) |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §5 N9 |

## Summary

Static scenery in a read-only CSR grid built once per tile; traffic in a grid rebuilt per step with a generation counter. Current layout: `HashMap` of `Vec` per cell (`crates/opts-collision/src/grid.rs:10-12`).


## Owner decision (2026-12-11)

N9 decided 2026-12-11: research spike first (CSR grid against the current `HashMap` grid).
## Falsification

- Falsified if the CSR grid is not at least 1.5× faster per query at 10k static boxes.
- Rebuild cost per tile load recorded.
