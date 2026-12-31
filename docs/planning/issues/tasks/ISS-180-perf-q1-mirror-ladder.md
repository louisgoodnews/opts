---
id: ISS-180
type: task
title: "Owner decision Q1: approve a mirror-refresh change on the ladder?"
status: in-progress
resolution: null
priority: critical
severity: null
milestone: M-0187
epic: null
blocked_by: []
relates_to: [ISS-158]
commits: [8e925e37]
labels: []
created: 2026-12-11
updated: 2026-12-26
---

# ISS-180: Owner decision Q1: approve a mirror-refresh change on the ladder?

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0187](../../../src/roadmap/phase-20/M-0187.md) (phase 20) |
| **Status** | in progress: owner decided 2026-12-11: halve the mirror refresh from level 1 or 2; in code from level 1 (`8e925e37`, ISS-158), measurement open with ISS-158 ([reconciliation](../../../dev/research/iss180-189-reconciliation-2026-12-25.md)); recorded in `docs/src/roadmap/phase-20/M-0187.md` |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §9 question 1 |

## Summary

Should the mirror refresh halve from ladder level 1 or 2 (option 1, `lod-culling.md:122-124`), or should the current ladder stay?

## Decision (owner, 2026-12-11)

Mirror refresh is halved from ladder level 1 or 2 (option 1). Implement in M-0187.

The options list from the audit is kept below for the record.


## Research (2026-12-24)

Note: [iss180-2026-12-24.md](../../../dev/research/iss180-2026-12-24.md). Not carried out: the ladder in `crates/opts-light-quality/src/ladder.rs:44-45` is unchanged. Open: start at level 1 or 2, and whether ambient panes follow the ladder.

## Mirrors on other vehicles (2026-12-26)

Answered from the code ([decision record](../../../dev/decisions/2026-12-26-open-decisions.md), section 4): from level 1 the player's mirrors refresh every 4th frame and the mirrors on other vehicles every 8th (`mirror_every` 4 times `AMBIENT_EVERY_FACTOR` 2, `crates/opts-bevy/src/mirrors/ambient/mod.rs:45`, `:129-132`). The behaviour is kept.
