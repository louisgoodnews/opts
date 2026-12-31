---
id: ISS-178
type: task
title: "C5: new crate `opts-simd-math` (L1) for batched IDM and ground probes"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0200
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# ISS-178: C5: new crate `opts-simd-math` (L1) for batched IDM and ground probes

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0200](../../../src/roadmap/phase-20/M-0200.md) (phase 20) |
| **Status** | open: owner 2026-12-11: measure first; not started; desk research 2026-12-23, see Research below |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §6 C5 |

## Summary

Batched IDM and ground probes over 8 lanes with AVX2 or `std::simd`; scalar reference kept. Replaces scalar paths in `opts-car-following/src/lib.rs:142` and the probes in `opts-ground-height`. Estimate 2× to 4× (not measured).


## Owner decision (2026-12-11)

C5 decided 2026-12-11: measure first. Changed 2026-12-11: replaces the earlier "create it now". Start with a scalar version and a Criterion bench; create the crate only if the bench shows the gain (recommendation 7). Q3 still holds if it is created: it is the one reviewed `unsafe` crate, each reviewed before merge.
## Decision needed

- ADR 0069 (not yet written; proposed number).
- FMA and `unsafe` consequences (§8) answered; bit-equality test against the scalar path.

## Research (2026-12-23)

Desk research note: [iss162-178-sim-data-structures-2026-12-23](../../../dev/research/iss162-178-sim-data-structures-2026-12-23.md).

- Answered: `std::simd` is nightly-only per search snippets (not fetched; `doc.rust-lang.org` did not resolve); pinned toolchain is 1.97.1 (section 6.1).
- Stable alternative `wide` 1.8.0: Zlib OR Apache-2.0 OR MIT, Rust 1.90 (section 6.2). Autovectorisable SoA scalar code needs no crate and no `unsafe`.
- Determinism: `powf` in IDM (`lib.rs:149`) must stay per lane or use one shared formula to keep bits; FMA rule not confirmed from a fetched source (section 6.3, 6.4).
- Proposed: measure first. Bench proposed: `crates/opts-benchmark/benches/idm_batch.rs` with a bit test (section 6.5). Open: the owner decision on ADR 0069 and the `unsafe` scope.
