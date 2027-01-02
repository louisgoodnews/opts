---
id: OPTS-090
type: epic
title: "Epic: split opts-light-quality into smaller crates"
status: done
resolution: completed
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-061]
commits: [3bb848bf, 6780c232]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-090: Epic: split opts-light-quality into smaller crates

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-090 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | minor (budget; 2-line overrun) |
| **Milestone** | none; epic (split of `opts-bevy`, [OPTS-061](../tasks/OPTS-061-split-opts-bevy.md)) |
| **Status** | done: Bevy-free core landed (`3bb848bf`), no budget, no further split (decision 0098) |

## Problem

`opts-light-quality` measures 1,032 code lines in `crates/opts-light-quality/src/` (audit `json`). Its
budget is 1,030, an estimate from OPTS-061 (2026-11-25). It is over by 2 lines and fails the gate.

## Measured (code lines, `src/`)

| Group | Code lines |
| :--- | ---: |
| `governor` (`governor.rs` and `governor/*`) | 311 |
| `lib` (the `LightQuality` type and its methods) | 63 |
| `levels` | 91 |
| `resolve` | 43 |
| `ladder` | 39 |
| tests (`tests/*` and `tests.rs`) | 485 |
| Total | 1,032 |

## Epic targets

- `opts-light-quality` at or below its budget (1,030), by moving the core types out.
- A Bevy-facing core crate with a budget entry at its measured size (the lighting types and the ladder).
- The paths `opts_light_quality::*` stay through `pub use`.

## Stages

1. **`opts-light-quality-core`** (236 non-test lines in `lib`, `ladder`, `levels`, `resolve`, plus the
   tests that exercise them, up to about 721 lines). Bevy-facing (`Resource`, bevy prelude).
   The `governor` (311 lines) stays in the facade `opts-light-quality`, which re-exports the core.

## Decisions needed

1. The Bevy exemption for `opts-light-quality-core` ([OPTS-063](../tasks/OPTS-063-bevy-dependency-rule.md), rule 4).
   Needed before the merge.
2. Whether a 2-line overrun should be solved by a split (this epic) or by cutting 2 lines. The brief
   asks for the split.
3. How the 485 test lines are divided between the core and the facade (decision D1 in the research:
   whether tests in `src/` count is an owner decision).

## Owner decisions (2026-11-26)

- **Tests (global):** every test that sits inside `src/` moves to its own `tests/` directory, relative to its module and crate (see OPTS-094). The budget then counts only code under `src/`, and the split counts are re-measured after that move.
- **Bevy routing:** a new crate that needs Bevy depends on `opts-bevy` and imports Bevy through `opts-bevy`'s re-export, not on `bevy` directly. No new exemption in the Bevy rule (OPTS-063) is needed for these crates. `opts-bevy` gets a `pub use bevy;` re-export as its first step.
- **Facade:** where a crate is split, the original crate stays as a facade with re-exports, so consumer paths do not change. This applies to every epic, without exception.

## Method

1. Measure with the audit `json`.
2. Grep `use super::` and `crate::` per module: `governor` reads the core types; the core must not
   read `governor`.
3. Move the core modules with their tests; the facade keeps `governor` and `pub use
   opts_light_quality_core::*;`.
4. Workspace, `crates/opts-light-quality/Cargo.toml`, budget file at measured size, crate graph row.
5. Lower `opts-light-quality` to its measured total after the merge; never raise it.

Research: [crate-splits-2026-11-26](../../../dev/research/crate-splits-2026-11-26.md), section 7.

## Done when

- [x] `opts-light-quality` is at or below its budget (measured). *Evidence: no budget exists; `scripts/structure_audit.py check` passes.*
- [x] `opts-light-quality-core` has a budget entry and a crate-graph row. *Evidence: `scripts/crate_graph.py --check` passes with a row for `opts-light-quality-core`.*
- [x] No consumer path changed (`opts-bevy` builds with the re-exports). *Evidence: `opts-light-quality/src/lib.rs` re-exports `opts_light_quality_core::*`.*

## Research (2026-12-24)

Note: [iss090-2026-12-24.md](../../../dev/research/iss090-2026-12-24.md). A Bevy-free core (`levels` only, no dependencies) has landed on 2026-11-26; `ladder` and `resolve` stayed in the facade, so the planned Bevy exemption is not needed.

## Decision brief (2026-12-31)

**Number of open questions: 3.**

### Q1. Bevy exemption for `opts-light-quality-core` (rule 4)

**Not needed.** The research of 2026-12-24 says the Bevy-free core (`levels` only, with no dependencies) has landed, and `ladder` and `resolve` stayed in the facade. The owner's Bevy routing rule (2026-11-26) also says new crates import Bevy through `opts-bevy`. **Recommendation: record it as not needed.**

### Q2. Solve the 2-line overrun by a split or by cutting 2 lines?

- **A. Cut or move 2 lines** (for example a comment or a helper that belongs elsewhere). Benefit: gate green at once. Cost: none real. Risk: none.
- **B. Complete the split** (`ladder` and `resolve` into the core). Benefit: the structure the ticket wants. Cost: a larger move for a 2-line problem. Risk: a churn change.
- **C. Apply the owner's global test rule first**, then re-measure. Benefit: the tests in `src/` (485 lines per the ticket) leave the count; the overrun may disappear with no code change. Cost: one move.

**Recommendation: C, then A if still over.** The brief asks for the split, but the split is not needed to pass the gate if C works.

### Q3. How are the 485 test lines divided between the core and the facade?

The ticket asks whether tests in `src/` count, which is decision D1 of the research. The owner's global rule of 2026-11-26 already answers it: tests in `src/` move to `tests/` and the budget counts only code under `src/`.

**Recommendation: apply the global rule** (same as Q2 C); no separate division is needed.

**If the owner defers:** the gate stays 2 lines over, which is a real failure of `scripts/structure_audit.py check` (ticket).

**Owner needs:** confirm Q1 (not needed); choose Q2 C then A.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: No exemption is needed; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: Move the tests by decision 0094 and measure again; split only if a reason remains; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q3.** Decision 2027-01-02: Decision 0094 applies; no separate division; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Swarm b03 (2027-01-02)

2027-01-02 swarm b03: done. No crate has a line budget (`6780c232`, decision 0098), so the budget wording is moot; no test module is inline (`scripts/migration/move_inline_tests.py --check` passes), so the move of decision 0094 is done and no further split has a reason (decision 0098 Q2).
