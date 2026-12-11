# ISS-162: Allocation per traffic step and per bake: measure before choosing an allocator

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0191](../../src/roadmap/phase-20/M-0191.md) (phase 20) |
| **Status** | approved 2026-12-11 by the owner (not started) |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §1.1 item 8; §4 item 3 |

## Summary

The traffic step allocates `Vec` and `HashMap` values in every phase (`crates/opts-traffic/src/agent/step.rs:19-27`, `gaps.rs`); `flush` drains and sorts a `HashMap` per bake (`crates/opts-bevy-instancing/src/bake.rs:92-95`). `mimalloc` is not in the dependency list.

## Owner decision (2026-12-11)

R8 approved: go ahead with allocation and scratch-buffer reuse. Measure allocation counts before choosing an allocator.

## Acceptance

- Allocation count per step and per bake recorded before and after.
- No p50 or p99 regression in the traffic bench.
- Allocator decision recorded; no global allocator added without it.
