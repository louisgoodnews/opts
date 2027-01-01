---
id: OPTS-182
type: task
title: "Owner decision Q3: is `unsafe` allowed in one reviewed crate for memory mapping and SIMD?"
status: done
resolution: completed
priority: critical
severity: null
milestone: M-0200
epic: null
blocked_by: []
relates_to: []
commits: [47721893, 4d6b5650]
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# OPTS-182: Owner decision Q3: is `unsafe` allowed in one reviewed crate for memory mapping and SIMD?

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0200](../../../src/roadmap/phase-20/M-0200.md) (phase 20) |
| **Status** | done 2026-12-27: docs merged in PR #55 (`47721893`), gate on `4d6b5650` green; ADR reference corrected 2026-12-27 by the agent: the record is [0075](../../../decisions/0075-counting-allocator-via-stats-alloc.md). Decided 2026-12-11 (owner): `unsafe` allowed in one reviewed crate per milestone (M-0197 `opts-omsi-view`, M-0200 `opts-simd-math`). Docs aligned 2026-12-26: standards §2.10, M-0200. Open: none for the record; `Cargo.toml` lint unchanged until a crate is created. |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §9 question 3; §8 |

## Summary

`[workspace.lints.rust] unsafe_code = "deny"` blocks mmap (C2) and intrinsics (C5). Decide before M-0190, M-0192, M-0197 and M-0200.

## Decision (owner, 2026-12-11)

`unsafe` is allowed in one reviewed crate per milestone: one for memory mapping (M-0197, C2 `opts-omsi-view`) and one for SIMD (M-0200, C5 `opts-simd-math`), each reviewed before merge. Wording confirmed by the owner on 2026-12-12 (the 2026-12-11 answer said "one crate only" while naming two). The policy text is in standards §2.10. No ADR recorded the exception. ADR 0071 is the replay format and is not the record. Record, decided 2026-12-27 by the agent: [decision 0075](../../../decisions/0075-counting-allocator-via-stats-alloc.md).

The options list from the audit is kept below for the record.


## Research (2026-12-24)

Note: [iss182-2026-12-24.md](../../../dev/research/iss182-2026-12-24.md). Not carried out: `Cargo.toml:170-171` still denies `unsafe_code`, and no ADR records the exception. ADR 0071 is the replay format, so the issue's reference to it is wrong.
