---
id: ISS-133
type: task
title: "Pure mapping and classification of the AO override"
status: backlog
resolution: null
priority: low
severity: minor
milestone: M-0175
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-24
updated: 2026-12-27
---

# ISS-133: Pure mapping and classification of the AO override

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-133 (Epic 2 of [M-0175](../../../src/roadmap/phase-12/M-0175.md)) |
| **Severity** | minor (visual; blocks the AO deliverable of M-0122) |
| **Milestone** | [M-0175](../../../src/roadmap/phase-12/M-0175.md) |
| **Status** | open: proposed 2026-12-03; no classification commit found, only a desk note ([note](../../../dev/research/iss133-2026-12-24.md)) |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |

## Goal

Only glass receives the occlusion override, and the decision is a pure function that can be tested without a GPU.

## Story 2.1: which materials get the override

- [ ] Add a pure function in `glass/look.rs` that returns whether a material gets the override. Verified by: a unit test that glass gets it.
- [ ] Make the function read only the registry kind (Glass or Mirror). Verified by: a unit test over all kinds.

## Story 2.2: non-glass never gets it

- [ ] Add tests in `glass/tests` that a plain material, a mirror and a water surface never get the override. Verified by: the tests.

## Done when

- All stories above are checked, and the gates pass.

## Research (2026-12-24)

[Research note](../../../dev/research/iss133-2026-12-24.md)

No pure classification function exists in `glass/look.rs`: the decision is in `glass_copy_of`, which also reads the run-time bindings, and the mirror, plain and water exclusions have no tests.
