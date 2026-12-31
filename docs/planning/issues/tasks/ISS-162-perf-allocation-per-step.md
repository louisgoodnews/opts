---
id: ISS-162
type: task
title: "Allocation per traffic step and per bake: measure before choosing an allocator"
status: in-progress
resolution: null
priority: high
severity: null
milestone: M-0191
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-25
---

# ISS-162: Allocation per traffic step and per bake: measure before choosing an allocator

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0191](../../../src/roadmap/phase-20/M-0191.md) (phase 20) |
| **Status** | in progress: allocation counts per step recorded ([report](../../../dev/research/iss162-allocations-2026-12-25.md)); per-bake count and fix not started |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 8; §4 item 3 |

## Summary

The traffic step allocates `Vec` and `HashMap` values in every phase (`crates/opts-traffic/src/agent/step.rs:19-27`, `gaps.rs`); `flush` drains and sorts a `HashMap` per bake (`crates/opts-bevy-instancing/src/bake.rs:92-95`). `mimalloc` is not in the dependency list.

## Owner decision (2026-12-11)

R8 approved: go ahead with allocation and scratch-buffer reuse. Measure allocation counts before choosing an allocator.

## Acceptance

- Allocation count per step and per bake recorded before and after.
- No p50 or p99 regression in the traffic bench.
- Allocator decision recorded; no global allocator added without it.

## Research (2026-12-23)

Desk research note: [iss162-178-sim-data-structures-2026-12-23](../../../dev/research/iss162-178-sim-data-structures-2026-12-23.md).

- Answered: allocation sites per step and per bake, with file:line (section 2.1, 2.2); counting options and licences `stats_alloc` MIT, `dhat` MIT OR Apache-2.0 (section 2.3); unsafe: ISS-182 does not name bench code, precedent `fuzz_parsers.rs:18`.
- Proposed go: buffer reuse (already approved, R8). Measure first: allocator choice; no `mimalloc` without the count.
- Bench proposed: `crates/opts-benchmark/benches/traffic_alloc.rs` with `stats_alloc` (section 2.4).
- Open for the owner: whether a bench counter may use `unsafe` (ISS-182 scope). Open for measurement: allocation counts per step and per bake (idle machine).

## Measurement (2026-12-25)

[iss162-allocations-2026-12-25](../../../dev/research/iss162-allocations-2026-12-25.md): 1,181.5, 5,646.1 and 11,225.3 allocations and reallocations per step at 1k, 5k and 10k agents. Per bake: not measured.
