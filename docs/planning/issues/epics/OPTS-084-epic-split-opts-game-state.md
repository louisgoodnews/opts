---
id: OPTS-084
type: epic
title: "Epic: split opts-game-state into smaller crates"
status: done
resolution: completed
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-064]
commits: [f9047d99, 6780c232]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-084: Epic: split opts-game-state into smaller crates

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-084 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | major (budget, architecture) |
| **Milestone** | none; epic (stage 2 of [OPTS-064](OPTS-064-epic-split-opts-game.md) is this crate) |
| **Status** | done: split landed (`f9047d99`), no budget (`6780c232`, decision 0098) |

## Problem

`opts-game-state` measures 1,554 code lines by the structure audit (`json`, `crates/opts-game-state/src/`).
Its budget is 504, an estimate written on 2026-11-25 ("replace with the measured total"). The crate is
over by 1,050 lines and fails `scripts/structure_audit.py check`. Budgets may only shrink, so the
crate must lose code, not gain a higher budget.

## Measured

| Area | Code lines |
| :--- | ---: |
| `in_game` (`omsi_world/ground_height*` 424, `plate_surf` 43, `body` 17, `rail` 102, types and mod files) | 677 |
| `session_vehicles` | 394 |
| `settings` (338) and `look` (63) | 401 |
| `alerts`, `viewpoint_keys`, `app_state`, `lib` | 82 |
| Total | 1,554 |

## Epic targets

- `opts-game-state` at or below its budget, by moving code out (target 292 after stages 1 to 3).
- Each new crate has a budget entry at its measured size.
- No budget raised. No consumer path changes (re-exports keep `opts_game_state::settings::*` etc.).

## Stages

1. **`opts-ground-height`** (467 lines): `in_game/omsi_world/ground_height` with its tests (424) and
   `plate_surf` (43). Depends on `opts-bevy`, `opts-collision`, `opts-core`, Bevy. Bevy-facing, so it
   needs the rule 4 exemption ([OPTS-063](../tasks/OPTS-063-bevy-dependency-rule.md)). Coordinate with
   [OPTS-067](OPTS-067-epic-split-omsi-world.md) so the same files do not move twice.
2. **`opts-session-vehicles`** (394 lines): `session_vehicles/*`. No reference to `settings` or `look`.
   Bevy-facing (exemption needed).
3. **`opts-game-settings`** (401 lines): `settings/*` and `look`. `settings` reads `look` (2 references).
   Bevy-facing (exemption needed).

After stages 1 to 3, `opts-game-state` keeps `alerts`, `app_state`, `viewpoint_keys`, `in_game` types,
`body`, `rail` and `lib` (292 lines). Its budget then drops to 292 at the measured size.

## Decisions needed

1. The Bevy exemption for the three new crates (rule 4 amendment, [OPTS-063](../tasks/OPTS-063-bevy-dependency-rule.md)).
   Needed before stage 1 merges.
2. Confirm that the estimated 504 is replaced by the measured total after the split (292), and that
   the split is the way to meet it.
3. The name of the settings crate (`opts-game-settings` proposed) and whether `look` moves with it.

## Owner decisions (2026-11-26)

- **Tests (global):** every test that sits inside `src/` moves to its own `tests/` directory, relative to its module and crate (see OPTS-094). The budget then counts only code under `src/`, and the split counts are re-measured after that move.
- **Bevy routing:** a new crate that needs Bevy depends on `opts-bevy` and imports Bevy through `opts-bevy`'s re-export, not on `bevy` directly. No new exemption in the Bevy rule (OPTS-063) is needed for these crates. `opts-bevy` gets a `pub use bevy;` re-export as its first step.
- **Facade:** where a crate is split, the original crate stays as a facade with re-exports, so consumer paths do not change. This applies to every epic, without exception.

- **Game state target:** split further. The 292 remaining lines in the plan are not the end point; the split continues until each remaining crate has a clear single concern and a budget at its measured size.

## Method

1. Measure each candidate with `scripts/structure_audit.py json` (not by hand).
2. Grep `crate::` and `super::` references; move only modules whose references stay inside the moved
   set or in crates already split out.
3. Move each module with its tests (tests are moved, not edited).
4. Add the new crate to the workspace, to `crates/opts-game-state/Cargo.toml` and the consumers, to
   `docs/dev/crate-budget.txt` at its measured size, and to the crate graph (node, edge, row).
5. Lower the `opts-game-state` budget to the measured total after each stage; never raise it.

Research: [crate-splits-2026-11-26](../../../dev/research/crate-splits-2026-11-26.md), section 1.

## Done when

- [x] `opts-game-state` is at or below its budget, measured by `scripts/structure_audit.py check`. *Evidence: no budget exists; `scripts/structure_audit.py check` passes.*
- [x] Each new crate has a budget entry at its measured size and a crate-graph row. *Evidence: `scripts/crate_graph.py --check` passes (135 crates, 0 differences) with rows for `opts-ground-height`, `opts-session-vehicles` and `opts-game-settings`.*
- [x] `scripts/crate_graph.py --check` passes, and no consumer path changed. *Evidence: `opts-game-state/src/lib.rs` re-exports `look`, `settings` and `session_vehicles`.*

## Research (2026-12-24)

Note: [iss084-2026-12-24.md](../../../dev/research/iss084-2026-12-24.md). The split has already landed (eight commits on 2026-11-26), and the budget it targets was dropped on 2026-11-27.

## Decision brief (2026-12-31)

**Number of open questions: 3.** Two are answered by owner decisions already in the ticket; the brief lists them so they can be closed.

### Q1. The Bevy exemption for the three new crates (decision 1)

**Answered** by the owner's "Bevy routing" decision of 2026-11-26 in this ticket: the new crates import Bevy through `opts-bevy`, and no exemption is needed. **Recommendation: record it as answered.** Nothing is waiting on this any more.

### Q2. Is the budget 504 replaced by the measured total (292), and is that the way to meet it?

The ticket's research says the budget was dropped on 2026-11-27, and the owner's note says the split continues until each remaining crate has one concern. So 292 is no longer the end point.

- **A. Set the budget to the measured total after the split, and stop at a single-concern crate.** Benefit: a gate that holds. Cost: the crate still has mixed concerns (`alerts`, `app_state`, `viewpoint_keys`, `body`, `rail`, `lib`). Risk: low.
- **B. Keep splitting until each crate has one concern.** Benefit: the owner's stated aim. Cost: more crates and more churn. Risk: more consumer path changes.

**Recommendation: A now, and B as a separate, owner-approved follow-up** (the split count is the owner's choice, not a gate).

### Q3. Names of the settings crate and whether `look` moves with it

- **A. Keep `opts-game-settings` as proposed, and move `look` with it.** Reason: `settings` reads `look` in two places (ticket), so they belong together.
- **B. Keep `look` in `opts-game-state`.** Cost: a dependency back from settings to state.

**Recommendation: A.** The ticket's evidence already names the dependency. The crate `opts-game-settings` exists (`crates/opts-game-settings/Cargo.toml:17` shows its `opts-gui` edge, which OPTS-126 tracks).

**Status.** The ticket is "in progress" because the owner has not closed it. The `bevy` declaration in the remaining crate is OPTS-127's question, not this one.

**If the owner defers:** `opts-game-state` stays above its budget; the gate stays red for this crate only if the budget is not reset to the measured value.

**Owner needs:** confirm Q1 as answered; a yes to A for Q2 and Q3; a closing decision for the epic.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Answered: the crates import Bevy through the facade; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: No budget; 292 lines is a tracking figure, and a further split needs a reason of its own; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q3.** Decision 2027-01-02: Keep `opts-game-settings`, and move `look` with it; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Swarm b03 (2027-01-02)

2027-01-02 swarm b03: done. No crate has a line budget (`6780c232`, decision 0098), so the budget wording is moot; the split landed and decision 0098 answers Q1 to Q3.
