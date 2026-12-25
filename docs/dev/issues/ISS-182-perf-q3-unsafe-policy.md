# ISS-182: Owner decision Q3: is `unsafe` allowed in one reviewed crate for memory mapping and SIMD?

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0200](../../src/roadmap/phase-20/M-0200.md) (phase 20) |
| **Status** | done: owner decided 2026-12-11: `unsafe` allowed in one reviewed crate; recorded in `docs/src/roadmap/phase-20/M-0200.md` |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §9 question 3; §8 |

## Summary

`[workspace.lints.rust] unsafe_code = "deny"` blocks mmap (C2) and intrinsics (C5). Decide before M-0190, M-0192, M-0197 and M-0200.

## Decision (owner, 2026-12-11)

`unsafe` is allowed in one reviewed crate per milestone: one for memory mapping (M-0197, C2 `opts-omsi-view`) and one for SIMD (M-0200, C5 `opts-simd-math`), each reviewed before merge. Wording confirmed by the owner on 2026-12-12 (the 2026-12-11 answer said "one crate only" while naming two). ADR 0071 records the exception.

The options list from the audit is kept below for the record.


## Research (2026-12-24)

Note: [iss182-2026-12-24.md](../research/iss182-2026-12-24.md). Not carried out: `Cargo.toml:170-171` still denies `unsafe_code`, and no ADR records the exception. ADR 0071 is the replay format, so the issue's reference to it is wrong.
