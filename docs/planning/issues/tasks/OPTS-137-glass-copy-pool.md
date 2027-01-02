---
id: OPTS-137
type: task
title: "Pool the glass copies per base material"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: M-0176
epic: null
blocked_by: []
relates_to: []
commits: [2f8a66cf]
labels: []
created: 2026-12-04
updated: 2027-01-02
---

# OPTS-137: Pool the glass copies per base material

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-137 (Epic 1 of [M-0176](../../../src/roadmap/phase-12/M-0176.md)) |
| **Severity** | minor (visual; AO on only) |
| **Milestone** | [M-0176](../../../src/roadmap/phase-12/M-0176.md) |
| **Status** | in progress: pool in code (`2f8a66cf`), both stories ticked; the [research note](../../../dev/research/iss137-2026-12-24.md) says it misses when `OPTS_INSTANCING` is off and the loader path has no test |

## Goal

Each glass part currently adds a new copy to the glass store (`glass_copy_of` has no cache), so respawns and tile reloads accumulate assets.

## Story 1.1: the pool

- [x] Add a pool (`GlassCopyPool`, `crates/opts-bevy/src/glass/ext.rs`) keyed by the base material id, held in the session cache (`ContentCache.glass_copies`). Done: unit tests `the_pool_makes_one_copy_per_base_and_reuses_it` and `a_failed_make_pools_nothing` pass.
- [x] Keep the registry link (`register_extension`) on the first copy only. Done: the link is made inside the pool's `make` closure; the 17 glass tests pass.

## Done when

- All stories above are checked, and the gates pass.

## Research (2026-12-24)

[Research note](../../../dev/research/iss137-2026-12-24.md)

The pool exists and is per load job; it reuses copies within a job when the parts cache returns the same handles, but misses on new base ids when `OPTS_INSTANCING` is off, and no test covers the loader path.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Research section (read); the pool is described as per load job, with a gap when `OPTS_INSTANCING` is off (ticket, line 45). Not re-read in code in this pass (unverified).

Open questions: 2.

### Q1. Fix the pool gap for the `OPTS_INSTANCING`-off path now, or accept it for M-0176?

- **(a) Fix: key the pool so it also reuses copies when the instancing switch is off, and add a loader-path test.** Benefit: no duplicate copies on respawn in that path. Cost: a small change plus test. Risk: low.
- **(b) Accept and document the gap; close the story.** Benefit: no change. Cost: duplicate copies remain when instancing is off.
- **Recommendation: (a)**, since the ticket's own goal (no asset accumulation on respawn) is not met on that path. **If deferred:** the accumulation stays on the instancing-off path only.
- **Owner needs to provide:** nothing, unless the owner wants instancing off as a supported mode.

### Q2. Add a test for the loader path (no test covers it).

- **Recommendation:** yes, with Q1. **If deferred:** the gap has no test.
- **Owner needs to provide:** nothing.

### Decision order for this ticket
Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Fix the pool on the path without instancing; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Yes, with the fix; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
