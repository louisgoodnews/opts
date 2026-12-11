# ISS-170: N6: pre-serialised spawn batches applied on the frame thread in chunks

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0189](../../src/roadmap/phase-20/M-0189.md) (phase 20) |
| **Status** | approved: research spike first (owner, 2026-12-11) |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §5 N6 |

## Summary

Tile objects as a flat spawn batch built on the pool; the frame thread applies it per tile in chunks of about 500 entities (figure from `performance-profiling.md:40`).


## Owner decision (2026-12-11)

N6 decided 2026-12-11: research spike first (measure the apply cost before any batch format is built).
## Falsification

- Apply time per 1,000 entities falls by at least 40 % on Spandau, with the `profile` layer, or falsified.
- Handle indices stable across the batch; deterministic spawn order.
