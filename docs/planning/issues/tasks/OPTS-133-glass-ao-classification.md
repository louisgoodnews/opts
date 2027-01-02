---
id: OPTS-133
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
updated: 2027-01-02
---

# OPTS-133: Pure mapping and classification of the AO override

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-133 (Epic 2 of [M-0175](../../../src/roadmap/phase-12/M-0175.md)) |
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

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Research section (read); `docs/dev/research/decision-memos-2026-12-27.md` (read in this pass; it lists OPTS-133 as "Recherche", no owner decision needed: "Reine Funktion mit Test"). Code: `glass_copy_of` in `crates/opts-bevy/src/model/o3d_loading/part_builder/glass_copy.rs` reads the runtime bindings (read, as in OPTS-132).

Open questions: 1.

### Q1. Write the pure classification function and its tests now?

- **(a) Yes: add the pure function in `glass/look.rs` and tests for glass, mirror, plain and water.** Benefit: the rule can be tested without a GPU; the exclusions get tests for the first time. Cost: a small refactor of `glass_copy_of`. Risk: low.
- **(b) No: leave the rule inside `glass_copy_of` and add only the tests through the function.** Benefit: no refactor. Cost: tests need the runtime bindings. Risk: medium.
- **Recommendation: (a)**, as the memo says. **If deferred:** the exclusions of mirror, plain and water stay untested; the visual result is not changed.
- **Owner needs to provide:** nothing; this is not a decision the owner must make (memo, section C).

### Decision order for this ticket
Q1 is a go-ahead only. No other owner input.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Write the pure classification function and its tests; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
