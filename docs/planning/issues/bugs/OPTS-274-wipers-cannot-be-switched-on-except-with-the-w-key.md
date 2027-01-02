---
id: OPTS-274
type: bug
title: "Wipers cannot be switched on except with the W key"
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

# OPTS-274: Wipers cannot be switched on except with the W key

| Field | Value |
| :--- | :--- |
| **Status** | blocked: Ctrl+W has to be checked in the game (done-when 1 and 2) |

## Observed behaviour

Found on 2026-12-09 by the owner: the wipers cannot be switched on except with the W key. The wiper control is not reachable through the other inputs.

Finding of 2026-12-31, by reading the code and not proven in the game: the action `wiper` has the default key `none`. W is the bus throttle and is reserved, so OMSI's W binding is dropped. No gamepad path raises the wiper trigger. A cockpit click works only through the model's own hot spots.

## Expected behaviour

The wipers can also be switched on through the drive controls, not only with W.

## Done when

- [ ] The key the owner pressed, and what happened when W was pressed, are recorded; the owner decides which key the wipers get.
- [ ] The wipers switch on through a drive control other than W.
- [x] A test fails on the parent commit of the fix, with its assertion text in the commit body (BOARD DoD 10). (met: see the swarm note of 2027-01-02)

## Result

In progress: fixed 2026-12-31 in `6c764613`: the wipers have the default Ctrl+W on buses and trams (owner decision); Ctrl+W no longer presses the throttle. No gamepad path yet (M-0035). Open: the key press in the game.

## Decision brief (2026-12-31)

### Q1. Which key switches the wipers?

- The owner decided (ticket Result, 2026-12-31): Ctrl+W on buses and trams. Verified: `crates/opts-game/src/vehicle_keys/table.rs:41` holds `action!("wiper", "kw_wipermode_up", "Ctrl+W", false)`.
- **Options**
  - A. Ctrl+W (current). Benefit: matches the owner's decision; W stays for the throttle. Cost: a modifier key. Risk: a clash with a system shortcut on some platforms (not checked).
  - B. A free single key (for example a numpad key). Cost: a new default and a table check. Risk: clashes.
  - C. A drive-control trigger (gamepad, M-0035). Cost: the gamepad path does not exist yet. Risk: scope.
- **Recommendation: A**, with C recorded as the gamepad follow-up.

### Q2. Game check and the W key

- Not done: the game check of Ctrl+W, and the record of what W did before (the ticket says W was the throttle and its OMSI binding was dropped).
- **Owner provides:** one game check: Ctrl+W switches the wipers, and W does not press the throttle.
- **Options for the parent-commit test:** (A) record it in the commit body; (B) skip if it cannot be reproduced. Recommendation: A.

**Index hand-off:** Q2 (game check).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Ctrl+W; the gamepad follows later; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Record the parent-commit failure. The game check stays open; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Swarm note

2027-01-02 swarm b10: blocked, Ctrl+W has to be checked in the game (done-when 1 and 2)

Done-when 3: the body of `6c764613` records `ctrl_and_the_throttle_key_do_not_press_the_pedal` failing with "Ctrl+W pressed the throttle", left 0.41666663, right 0.0.
