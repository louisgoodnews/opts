---
id: ISS-273
type: bug
title: "Doors 3 and 4 do not open with Shift+/ or Shift+*"
status: in-progress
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
updated: 2026-12-31
---

# ISS-273: Doors 3 and 4 do not open with Shift+/ or Shift+*
## Observed behaviour

Found on 2026-12-09 by the owner in the drive: Doors 3 and 4 do not open with Shift+/ or Shift+*. The other doors respond.

Finding of 2026-12-31, by reading the code and not proven in the game: the defaults are `Ctrl+NumpadDivide` and `Ctrl+NumpadMultiply` (`crates/opts-game/src/vehicle_keys/table.rs`, since `06ca63e5`), so Shift is not the modifier OPTS listens to.

## Expected behaviour

Doors 3 and 4 respond to the same keys as the other doors.

## Done when

- [ ] The keys the owner pressed are recorded, and the owner decides whether the default should be Shift.
- [ ] The problem is reproduced in the game.
- [ ] Doors 3 and 4 open and close with the agreed keys.
- [ ] A test fails on the parent commit of the fix, with its assertion text in the commit body (BOARD DoD 10).

## Result

In progress: fixed 2026-12-31 in `6c764613`: the defaults of doors 3 and 4 are Shift+Numpad / and Shift+Numpad * (owner decision). Before, OPTS listened to Ctrl. Open: the key press in the game.
