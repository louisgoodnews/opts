---
id: OPTS-055
type: bug
title: "Key chips of different width push the Help table's descriptions out of line"
status: blocked
resolution: null
priority: low
severity: minor
milestone: M-0174
epic: null
blocked_by: []
relates_to: []
commits: [21aeec92]
labels: []
created: 2026-11-22
updated: 2027-01-02
---

# OPTS-055: Key chips of different width push the Help table's descriptions out of line

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-055. Owner report 2026-11-22, with screenshots (dark theme, Hilfe > Steuerung). Category QoL |
| **Severity** | minor |
| **Milestone** | [M-0174](../../../src/roadmap/phase-18/M-0174.md) UI alignment and spacing consistency (Help and Settings). Placed in the Phase 18 research backlog as a QoL item until the owner names a better phase |
| **Status** | blocked: needs a dated 1920x1080 screenshot of the Help table and the Settings key rows. |

## Problem

In the Help screen's controls table, each row is a key chip followed by its description. The chips have different widths, so the description column starts at a different x position from row to row. For example, `Ctrl+NumpadDivide` and `Ctrl+NumpadMultiply` push their descriptions to the right. The owner also finds that buttons and other UI elements of different size look untidy and asks for a general improvement.

The code gives the chips a minimum width only, so a chip grows with its text:

- `crates/opts-game/src/help/controls/spawn.rs`, `binding_row` (line 49): the chip of the fixed groups has `min_width: Val::Px(120.0)` and no fixed width. The description follows in a row with a 16 px gap.
- `crates/opts-game/src/help/vehicle_controls.rs` (line 72) calls `chip(row, &shown, 120.0)` for each vehicle action. The chip is built in `crates/opts-game/src/help/vehicle_controls/widgets.rs` (lines 28 to 32), again with `min_width` only. The key text comes from the player's bindings, so its width varies with the key name.

A chip wider than 120 px therefore moves its row's description. The rebindable key text (`ActionChip`, `crates/opts-game/src/help/controls.rs`) changes the width at run time as well.

## Scope limit

This is a layout issue. It changes no key, no action and no binding. The Settings screen was not inspected for this item; its key rows are to be checked when the fix is made.

## Fix direction

Give the key column one sizing rule shared by all Help rows: a fixed chip width sized to the longest default chip, or a column of its own in a grid, so that every description starts at the same x position. The same rule should be applied to the other fixed-size controls the owner named, where it reads better (for example, the Settings rows).

## Done when

- The description column of the Help table starts at the same x position in every row, for the default key names, at the 1920x1080 window size.
- The check is recorded with a dated screenshot path in this issue. Screenshots stay out of the repository.
- The Settings screen is checked and either shares the rule or the reason it does not is recorded.

## Status of the checks

- Fix (21aeec92): every key chip of the Help table and the vehicle list is `KEY_CHIP_WIDTH` (240 px) wide, in one shared key row (`help/vehicle_controls/widgets.rs`). Tests: `help::tests::chip_column` (2 tests). Removing the fixed width makes `every_key_row_has_the_same_description_offset` FAIL.
- The width-fit test is an estimate (9 px per character), not a measurement. The widest default chip (`F7 / Shift+F7 / Ctrl+F7`) is covered by it.
- Not verified: the 1920x1080 screenshot, the real text width of the chips, and the rebound (longer) key texts. No game was run. Screenshot path: not recorded.
- Settings screen: not checked and not changed. Its key rows still need the same review.

## Research (2026-12-24)

See the [research note](../../../dev/research/iss055-2026-12-24.md). The fixed 240 px key chip is on this branch and the cited line numbers are stale; the Settings rows still have no shared rule and the screenshot is not recorded.

## Decision brief (2026-12-31)

### Q1. Should the Settings key rows share the Help key-column rule?

- **Options**
  - A. Apply the same fixed key-column width to the Settings rows, after a screenshot check. Benefit: one rule across Help and Settings (the owner named both). Cost: a layout change on a second screen. Risk: long rebound key texts may need truncation.
  - B. Keep the fix to Help and record why Settings differs (its rows are not key chips). Benefit: smallest change. Cost: the owner's general complaint remains partly open. Risk: low.
  - C. Replace the fixed 240 px width with a measured column (grid track sized to the longest text). Benefit: no guessed width. Cost: more code. Risk: moderate layout change.
- **Evidence**
  - Fixed width `KEY_CHIP_WIDTH` (240 px) and tests `help::tests::chip_column` per ticket lines 55-56 (commit `21aeec92`). Not re-verified in this pass.
  - The width test uses an estimate of 9 px per character (ticket line 56): **not a measurement**.
  - Research note `docs/dev/research/iss055-2026-12-24.md` exists (69 lines, not read in this pass).
- **Recommendation: A after a dated 1920x1080 screenshot, with C as the fallback if a rebound key is wider than 240 px.** Also record the screenshot path in the ticket (the done-when needs it).
- **If the owner defers:** the Help table aligns for default keys; Settings and rebound keys stay unchecked.
- **Owner provides:** a screenshot at 1920x1080 (Help, default keys) and a choice A, B or C. Milestone M-0174 is still "proposed"; confirm it.

**Index hand-off:** one decision (Q1), plus the screenshot.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The Settings rows use the Help key-column width, after a dated 1920x1080 screenshot; if a rebound key is wider than 240 px, use the fallback option C; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Blocked (2027-01-02)

2027-01-02 swarm b01: blocked, needs a game run. The 240 px key chip and its tests are on `master` (`21aeec92`, `help::tests::chip_column`). Open: Done when point 2 (screenshot), and point 3, since decision 0099 applies the Help column width to Settings only after that screenshot (option C if a rebound key is wider than 240 px).
