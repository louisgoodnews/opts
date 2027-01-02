---
id: OPTS-068
type: epic
title: "Epic: split opts-game's shell and pause functions into smaller crates"
status: blocked
resolution: null
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-064]
commits: [e11e408e, ca46dd7b]
labels: []
created: 2026-11-25
updated: 2027-01-02
---

# OPTS-068: Epic: split opts-game's shell and pause functions into smaller crates

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-068 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | major (architecture, budget) |
| **Milestone** | none; epic under [OPTS-064](OPTS-064-epic-split-opts-game.md) |
| **Status** | blocked: shell and pause are 2,031 code lines; the pause menu depends on `save`, `settings_screen` and `help` of `opts-game`, which must move first. |

## Problem

The shell (`crates/opts-game/src/shell`, about 1,100 code lines, its own keys, dialogs, calendar and
navigation) and the pause menu (`crates/opts-game/src/pause`, about 850 lines) hold most of the
game's screen flow. The help screen (1,572 lines) and the save UI depend on them, which blocks the
feature modules listed in OPTS-064 stage 3. They have to be split before stage 3.

## Targets

- Each sub-area that becomes a crate has a budget entry at its measured size.
- The shell and pause code left in `opts-game` is at most 800 code lines together.
- No behaviour change; re-exports keep the paths.
- One merge at a time, each checked with `scripts/structure_audit.py check` and `scripts/crate_graph.py --check`.

## Dependencies

- The key and label types the shell uses come from the shared state crate `opts-game-state`
  (OPTS-064 stage 2). Leaves that do not use those types can move first.

## Stages

1. **Leaves now:** the shell key maps (already moved on the OPTS-062 branch as `opts-shell-keys`,
   merge that first), the calendar field, the dialog and notification helpers, and the pause
   report-state helpers if they do not use the screen tree. Measure each first.
2. **Shell navigation and screens (after the state crate):** the home, drive and settings
   navigation, moved as one crate with its systems behind a plugin in `opts-game`.
3. **Pause menu:** its pages and overlay moved; the plugin and the leave flow stay in `opts-game`.
4. **Help (about 1,570 lines, OPTS-064 stage 3):** moves once shell and pause expose the functions it
   calls (`spawn_screen_root`, `ensure_report_state`) through their crates.

## Decisions

- None beyond the shared-state decision already approved (OPTS-063, OPTS-064 stage 2).

## Method

1. Measure with the audit's crate table, not by hand.
2. Check `crate::` references by grep; move a sub-area only when they are all inside it or in a crate
   already split out.
3. Move with its tests (tests are moved, not edited).
4. Add the crate to the workspace, to `crates/opts-game/Cargo.toml`, to the budget file at its measured
   size, and to the crate graph (node, edge and row).
5. Lower the `opts-game` budget only to a measured total after a stage is merged; never raise it.

## Done when

- The shell and pause code left in `opts-game` is at most 800 code lines.
- Every split-out crate has a budget entry and a crate-graph row.
- No consumer path changed (checked in the test phase).

## Research (2026-12-24)

[Research note](../../../dev/research/iss068-2026-12-24.md).

The shell is about 370 lines and its leaves are done; the pause menu (about 1,660 lines) is the remaining work, and the two calls from the help screen can be re-pointed first.

## Decision brief (2026-12-31)

**Number of open questions: 1. The ticket says "none", but one conflict needs the owner.**

### Q1. Was the shared-state decision approved? (OPTS-064 stage 2)

OPTS-068 says: "None beyond the shared-state decision already approved (OPTS-063, OPTS-064 stage 2)". OPTS-064 says the same decision "needs the owner's decision". The two tickets disagree.

- **A. Confirm it as approved, citing the OPTS-084 split and the 2026-11-26 owner decisions.** Benefit: the pause work can continue; the pause stage depends on the shell's key types, which are already in `opts-game-state`. Cost: one line in OPTS-064. Risk: low.
- **B. Leave it open.** Cost: the pause menu and the help screen wait.

**Recommendation: A**, and correct OPTS-064 so the two tickets agree.

**Evidence.** The shell leaves are done (commits `e11e408e`, `ca46dd7b`, per the ticket). The pause menu (about 1,660 lines per the ticket's research note) is the remaining work. Not re-measured here (unverified).

**If the owner defers:** the pause stage waits; the shell stage is not affected.

**Owner needs:** a yes to A.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The shared-state decision is approved; OPTS-064 is corrected to match; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Close-out (2027-01-02)

2027-01-02 swarm b02: blocked, the 800-line target needs the pause menu to move, and it cannot move alone. By grep on `b05bc714`, `crates/opts-game/src/pause` names `crate::save`, `crate::settings_screen`, `crate::settings_registry`, `crate::help` and `crate::new_game_screen`. These have to move to crates or be reached through traits first (OPTS-064 stage 3). The shell part (about 370 lines) is done.
