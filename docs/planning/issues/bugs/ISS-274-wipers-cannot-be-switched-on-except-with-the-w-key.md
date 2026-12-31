---
id: ISS-274
type: bug
title: "Wipers cannot be switched on except with the W key"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0141
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-274: Wipers cannot be switched on except with the W key
## Observed behaviour

Found on 2026-12-09 by the owner: the wipers cannot be switched on except with the W key. The wiper control is not reachable through the other inputs.

Finding of 2026-12-31, by reading the code and not proven in the game: the action `wiper` has the default key `none`. W is the bus throttle and is reserved, so OMSI's W binding is dropped. No gamepad path raises the wiper trigger. A cockpit click works only through the model's own hot spots.

## Expected behaviour

The wipers can also be switched on through the drive controls, not only with W.

## Done when

- [ ] The key the owner pressed, and what happened when W was pressed, are recorded; the owner decides which key the wipers get.
- [ ] The wipers switch on through a drive control other than W.
- [ ] A test fails on the parent commit of the fix, with its assertion text in the commit body (BOARD DoD 10).
