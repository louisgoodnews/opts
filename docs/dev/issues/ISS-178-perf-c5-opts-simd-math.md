# ISS-178: C5: new crate `opts-simd-math` (L1) for batched IDM and ground probes

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0200](../../src/roadmap/phase-20/M-0200.md) (phase 20) |
| **Status** | measure first (owner, changed 2026-12-11) |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §6 C5 |

## Summary

Batched IDM and ground probes over 8 lanes with AVX2 or `std::simd`; scalar reference kept. Replaces scalar paths in `opts-car-following/src/lib.rs:142` and the probes in `opts-ground-height`. Estimate 2× to 4× (not measured).


## Owner decision (2026-12-11)

C5 decided 2026-12-11: measure first. Changed 2026-12-11: replaces the earlier "create it now". Start with a scalar version and a Criterion bench; create the crate only if the bench shows the gain (recommendation 7). Q3 still holds if it is created: it is the one reviewed `unsafe` crate, each reviewed before merge.
## Decision needed

- ADR 0069 (not yet written; proposed number).
- FMA and `unsafe` consequences (§8) answered; bit-equality test against the scalar path.
