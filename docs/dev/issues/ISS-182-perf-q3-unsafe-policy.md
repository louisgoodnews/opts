# ISS-182: Owner decision Q3: is `unsafe` allowed in one reviewed crate for memory mapping and SIMD?

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0200](../../src/roadmap/phase-20/M-0200.md) (phase 20) |
| **Status** | decided 2026-12-11 by the owner |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §9 question 3; §8 |

## Summary

`[workspace.lints.rust] unsafe_code = "deny"` blocks mmap (C2) and intrinsics (C5). Decide before M-0190, M-0192, M-0197 and M-0200.

## Decision (owner, 2026-12-11)

`unsafe` is allowed in one reviewed crate only, for the memory-mapping (C2 `opts-omsi-view`) and SIMD (C5 `opts-simd-math`) work, each reviewed before merge. Note for the owner: the answer names two crates while saying 'one crate only'; the reading recorded here is one reviewed crate per milestone (M-0197 and M-0200). ADR 0071 records the exception.

The options list from the audit is kept below for the record.

