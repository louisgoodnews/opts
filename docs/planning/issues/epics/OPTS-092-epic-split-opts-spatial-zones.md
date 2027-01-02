---
id: OPTS-092
type: epic
title: "Epic: split opts-spatial-zones into smaller crates"
status: done
resolution: completed
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-061]
commits: [45a3f729, 6780c232]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-092: Epic: split opts-spatial-zones into smaller crates

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-092 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | minor (budget; 6-line overrun) |
| **Milestone** | none; epic (split of `opts-bevy`, [OPTS-061](../tasks/OPTS-061-split-opts-bevy.md)) |
| **Status** | done: core and model crates landed (`45a3f729`), no `-view` split (decision 0098) |

## Problem

`opts-spatial-zones` measures 952 code lines in `crates/opts-spatial-zones/src/` (audit `json`). Its budget
is 946, from 2026-11-25 (crate split from `opts-bevy`). It is over by 6 lines and fails the gate.

## Measured (code lines, `src/`)

| Module | Code lines (incl. tests) |
| :--- | ---: |
| `registry` (80 + tests 101) | 181 |
| `sampler` (77 + tests 69) | 146 |
| `ceiling` (87 + tests 81) | 168 |
| `overlay` (84 + tests 65) | 149 |
| `tracker` | 73 |
| `query` (40 + tests 40) | 80 |
| `model` | 31 |
| `tests`, `lib` | 124 |
| Total | 952 |

## Epic targets

- `opts-spatial-zones` at or below its budget (946). Stage 1 brings it to 635.
- The presentation (ceiling meshes and overlay) in its own crate with a budget entry at its measured size.
- `opts_spatial_zones::*` paths for the overlay and ceiling stay through `pub use` if the facade pattern
  is used (see decision 2).

## Stages

1. **`opts-spatial-zones-view`** (317 lines): `ceiling` and `overlay`, with their tests. Depends on
   `opts-spatial-zones` (model, registry, sampler, tracker, query). Bevy-facing.

## Decisions needed

1. The Bevy exemption for `opts-spatial-zones-view` ([OPTS-063](../tasks/OPTS-063-bevy-dependency-rule.md), rule 4).
2. Facade or consumer change: `opts-bevy` depends on `opts-spatial-zones` and uses the overlay and
   ceiling. A facade cannot re-export the view (the view depends on the base, and a re-export in the base
   would be a cycle). Either `opts-bevy` depends on the view directly (a consumer path change) or the
   base keeps the view types in another form. Decision D4 in the research.

## Owner decisions (2026-11-26)

- **Tests (global):** every test that sits inside `src/` moves to its own `tests/` directory, relative to its module and crate (see OPTS-094). The budget then counts only code under `src/`, and the split counts are re-measured after that move.
- **Bevy routing:** a new crate that needs Bevy depends on `opts-bevy` and imports Bevy through `opts-bevy`'s re-export, not on `bevy` directly. No new exemption in the Bevy rule (OPTS-063) is needed for these crates. `opts-bevy` gets a `pub use bevy;` re-export as its first step.
- **Facade:** where a crate is split, the original crate stays as a facade with re-exports, so consumer paths do not change. This applies to every epic, without exception.

## Method

1. Measure with the audit `json`.
2. Grep `use super::` and `crate::` in `ceiling` and `overlay` to find every module they read; confirm
   which of `model`, `registry`, `sampler`, `tracker`, `query` they use (the test files use
   `sampler` and `tracker`, the non-test files were not traced).
3. Move `ceiling` and `overlay` with their tests; add the dependency in `opts-spatial-zones-view`.
4. Workspace, `crates/opts-bevy/Cargo.toml` (new dependency if decision 2 says so), budget file at
   measured size, crate graph row.
5. Lower `opts-spatial-zones` to 635 (measured) after the merge; never raise it.

Research: [crate-splits-2026-11-26](../../../dev/research/crate-splits-2026-11-26.md), section 9.

## Done when

- [x] `opts-spatial-zones` is at or below its budget (measured). *Evidence: no budget exists; `scripts/structure_audit.py check` passes.*
- [x] `opts-spatial-zones-view` has a budget entry and a crate-graph row, and its Bevy use is exempt. *Evidence: withdrawn by decision 0098 Q2 (do not split off a `-view` crate); `-core` and `-model` have crate-graph rows.*
- [x] No consumer path changed, or the change is recorded with decision 2. *Evidence: `opts-spatial-zones/src/lib.rs` keeps the public paths.*

## Decision brief (2026-12-31)

**Number of open questions: 2.**

### Q1. Bevy exemption for `opts-spatial-zones-view` (rule 4)

**Not needed**, under the owner's Bevy routing rule of 2026-11-26: the view crate imports Bevy through `opts-bevy`. **Recommendation: record it as answered.**

### Q2. Facade or consumer change for the view crate

The view crate (`ceiling`, `overlay`) depends on the base; a re-export in the base would be a cycle, as the ticket says. Options:

- **A. `opts-bevy` depends on the view crate directly.** Benefit: the split is clean. Cost: the consumer edits in `opts-bevy` (the ticket says a few). Risk: low; the graph has no cycle because the view depends on the base and not on `opts-bevy`.
- **B. The base keeps the view types in another form** (for example, moves the overlay data types into the base). Benefit: no consumer change. Cost: the base gains code it should not have. Risk: the base grows back over budget.
- **C. Do not split; apply the global test rule.** Benefit: the ticket's numbers suggest the count falls well below budget. The tests inside `src/` total about 480 lines (the registry, sampler, ceiling, overlay, query and tests rows of the ticket's table), against a 6-line overrun. Cost: one move. Risk: the re-measure may differ (unverified).

**Recommendation: C first.** If the re-measure still fails the gate, A.

**If the owner defers:** the gate stays 6 lines over.

**Owner needs:** confirm Q1 (answered); a choice of A, B or C (C recommended).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: No exemption is needed; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: Do not split; apply decision 0094; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Swarm b03 (2027-01-02)

2027-01-02 swarm b03: done. No crate has a line budget (`6780c232`, decision 0098), so the budget wording is moot; no test module is inline (`move_inline_tests.py --check` passes), and decision 0098 Q2 says not to split.
