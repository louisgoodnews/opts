---
id: OPTS-273
type: bug
title: "Doors 3 and 4 do not open with Shift+/ or Shift+*"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0141
epic: null
blocked_by: []
relates_to: []
commits: [6c764613]
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-273: Doors 3 and 4 do not open with Shift+/ or Shift+*

| Field | Value |
| :--- | :--- |
| **Status** | blocked: the key press for doors 3 and 4 has to be checked in the game (done-when 2 and 3) |

## Observed behaviour

Found on 2026-12-09 by the owner in the drive: Doors 3 and 4 do not open with Shift+/ or Shift+*. The other doors respond.

Finding of 2026-12-31, by reading the code and not proven in the game: the defaults are `Ctrl+NumpadDivide` and `Ctrl+NumpadMultiply` (`crates/opts-game/src/vehicle_keys/table.rs`, since `06ca63e5`), so Shift is not the modifier OPTS listens to.

## Expected behaviour

Doors 3 and 4 respond to the same keys as the other doors.

## Done when

- [x] The keys the owner pressed are recorded, and the owner decides whether the default should be Shift. (met: see the swarm note of 2027-01-02)
- [ ] The problem is reproduced in the game.
- [ ] Doors 3 and 4 open and close with the agreed keys.
- [x] A test fails on the parent commit of the fix, with its assertion text in the commit body (BOARD DoD 10). (met: see the swarm note of 2027-01-02)

## Result

In progress: fixed 2026-12-31 in `6c764613`: the defaults of doors 3 and 4 are Shift+Numpad / and Shift+Numpad * (owner decision). Before, OPTS listened to Ctrl. Open: the key press in the game.

## Decision brief (2026-12-31)

### Q1. Which keys open doors 3 and 4?

- The owner decided (2026-12-31 ticket Result) that doors 3 and 4 use Shift+Numpad `/` and Shift+Numpad `*`. The change is in `6c764613`.
- **Verified 2026-12-31:** `crates/opts-game/src/vehicle_keys/table.rs:63` and `:71` hold `Shift+NumpadDivide` and `Shift+NumpadMultiply`, as the owner chose; the door 1 and 2 defaults are at lines 47 and 55.
- **Options**
  - A. Keep Shift (current, owner decision). Benefit: matches the owner's keys. Cost: none. Risk: Shift+ combinations may clash with other defaults (not checked).
  - B. Return to Ctrl. Not recommended: the owner reported the problem with Shift, and the Ctrl defaults were the cause.
- **Recommendation: A.** Clash check not done: only lines 40-100 of the key table were read in this pass, so a full scan of `table.rs` for duplicate bindings is still needed.

### Q2. Verify in the game, and record the parent failure

- Not done: the key press in the game; the parent-commit test (BOARD DoD 10, assertion text in the commit body).
- **Owner provides:** one game check: Shift+Numpad `/` and `*` open and close doors 3 and 4.

**Index hand-off:** Q2 (one game check) closes it.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep Shift, and scan the whole key table for clashes; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Check doors 3 and 4 in the game; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Swarm note

2027-01-02 swarm b10: blocked, the key press for doors 3 and 4 has to be checked in the game (done-when 2 and 3)

Done-when 1: the reported keys and the owner decision for Shift are in this ticket and in decision 0099. Done-when 4: the body of `6c764613` records `rear_doors_use_shift_and_the_wipers_have_a_key` failing with "default of door_3", left "Ctrl+NumpadDivide", right "Shift+NumpadDivide". Table scan asked by decision 0099 (`vehicle_keys/table.rs`): the only chord used twice is `NumpadMultiply` (`door_2` on buses, `door_side` on trams, separate layouts); no clash.
