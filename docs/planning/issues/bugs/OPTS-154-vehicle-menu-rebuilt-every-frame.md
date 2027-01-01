---
id: OPTS-154
type: bug
title: "The in-simulation vehicle menu is rebuilt every frame: no background, clicks do not register"
status: done
resolution: completed
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [ff2777dc]
labels: []
created: 2026-12-09
updated: 2026-12-25
---

# OPTS-154: The in-simulation vehicle menu is rebuilt every frame: no background, clicks do not register

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | not assigned (triage) |
| **Status** | done: fixed in `ff2777dc`, regression test in place; the owner's in-game mouse check passed, closed 2026-12-10 |

## Problem

With the vehicle menu open (Alt in the drive), the card has no background: the bus and the scene show through, and the buttons float over the 3D view. Buttons do not react to the mouse.

## Cause

`menu_actions` (`crates/opts-game/src/in_game/vehicle_menu/actions.rs`) takes a mutable borrow of the menu resource on every frame, even when there is no click and no remote command. Bevy counts a mutable borrow as a change, so the menu counts as changed every frame, and `rebuild_menu` despawns and respawns the whole menu every frame. A rebuilt button loses the pointer state of its last frame, so a click never completes, and the card's background is not drawn before the next rebuild.

Evidence (2026-12-09, Wuppertal2, control protocol and a per-frame probe): the modal root's entity id changed on every frame (frames 16 to 27 all differed). After the fix it stays the same, and the Change map page renders with its background.

## Fix

- `actions.rs`: `menu_actions` returns early when there is no click and no remote command, before any mutable borrow.
- Regression test `actions/tests.rs::an_idle_action_pass_does_not_mark_the_menu_changed`: runs the pass for four frames with no input and asserts the menu is not changed. Without the early return the test fails with `an idle action pass marked the menu changed: [true, true, true, true]` (run on this branch).

## Open

- Resolved 2026-12-10: the owner's real mouse check in the game passed (the protocol click worked before; hover through the protocol still reports not hovered, which is a protocol limit, not the menu).
- Other per-frame writers may exist elsewhere in the menu. This fix covers the one the probe found.
