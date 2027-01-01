---
id: OPTS-187
type: task
title: "Owner decision Q8: accept the existing 4 GiB limit for all derived data?"
status: done
resolution: completed
priority: high
severity: null
milestone: M-0193
epic: null
blocked_by: []
relates_to: []
commits: [315f62bd, 078867d1]
labels: []
created: 2026-12-11
updated: 2026-12-26
---

# OPTS-187: Owner decision Q8: accept the existing 4 GiB limit for all derived data?

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0193](../../../src/roadmap/phase-20/M-0193.md) (phase 20) |
| **Status** | done 2026-12-27: docs merged in PR #54 (`315f62bd`), gate on `078867d1` green. Decided 2026-12-11: keep the 4 GiB limit; recorded in `docs/src/roadmap/phase-20/M-0193.md`. Docs aligned 2026-12-26. Open follow-up (not part of the decision): one 4 GiB total across products, or one cap per store (see research note) |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §9 question 8; §5 N4 |

## Summary

Is a derived-data cache up to the existing 4 GiB limit (`docs/planning/BOARD.md:136`) acceptable across all derived products?

## Decision (owner, 2026-12-11)

Q8 decided 2026-12-11: keep the existing 4 GiB limit. Changed 2026-12-11: replaces the earlier "raise the limit above the current 4 GiB".

The options list from the audit is kept below for the record.


## Research (2026-12-24)

Note: [iss187-2026-12-24.md](../../../dev/research/iss187-2026-12-24.md). Partly carried out: the 4 GiB cap is `DEFAULT_CAP_BYTES` (`crates/opts-bevy/src/texture/chain_cache.rs:32`), for the DXT chain cache only. Open: whether 4 GiB is one total across products or per store.
