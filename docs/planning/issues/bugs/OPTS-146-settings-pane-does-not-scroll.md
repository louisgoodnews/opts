---
id: OPTS-146
type: bug
title: "The in-game Settings pane does not scroll"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [b1aa8c72, b2425a45, dd73c7b7]
labels: []
created: 2026-12-08
updated: 2027-01-02
---

# OPTS-146: The in-game Settings pane does not scroll

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | not assigned (triage) |
| **Status** | blocked: the owner's real-mouse wheel check on the Graphics page is open (decision 0099, OPTS-146 Q1) |

## Problem

On the Graphics page of the in-game Settings (Pause, then Settings), the lower rows, such as *Shadow distance (m)* and the rows after *View distance*, cannot be reached. The list is cut off at the bottom of the window and the mouse wheel does not move it. The player cannot reach the settings below the cut.

Observed 2026-12-08 at 1920 x 1080, windowed, by the project lead on the running game.

## Where the code is

- `crates/opts-game/src/settings_screen/page/systems.rs:82`: `scroll_pane` reads `MouseWheel` messages and moves the `ScrollPosition` of the `PagePane` entities under the pointer. Not yet checked whether the pane under the pointer is the one that scrolls.
- `crates/opts-game/src/settings_screen/page/frame.rs:59`, `:66`, `:73`: `Overflow::scroll_y()` on the pane and `opts_gui::patterns::scroll::wheel_scroll` on the categories.
- `crates/opts-game/src/settings_screen/info.rs:97`: the help text `settings-key-scroll` names a key for scrolling; check whether the key path works.

## Story 2.1: find out which scroll path fails

- [ ] Reproduce on the Graphics page with the wheel over the list, and with the keys named in `settings-key-scroll`. Verified by: a note with the result of each input.
- [ ] Check whether `scroll_pane` finds the pane (its `UiGlobalTransform` and `ComputedNode`) at the pointer position. Verified by: a test or a logged value.

## Done when

- The whole Graphics page can be reached with the wheel and with the keys, and the owner has looked, and the gates pass.

## Investigation 2026-12-10 (headless layout)

Tests in `crates/opts-game/src/settings_screen/tests/scroll.rs` lay out the page in a 1920 x 1080 window at 100 % and 200 % UI scale, on the Settings screen and in the *Pause -> Settings* overlay, and send a wheel event over the pane. All four pass: the pane is shorter than its content and the wheel moves it (for example 1722 x 1000 pane with 2756 content at 100 %; 862 x 820 with 3666 at 100 % in the overlay).

Ruled out in this layout:
- the wheel hit test (`scroll_pane`, `contains_point`) at 100 % and 200 %;
- the overlay host's height: giving it `flex_basis: 0` changed nothing, so it is not made (reverted);
- the page and body heights on the Settings screen.

Not covered, so the report may still come from them:
- the shell path of the Settings screen (`spawn_screen_root` with a shell), which the tests do not build;
- the real viewport and window cursor of a running game (the test layout has no viewport: percentage roots collapse to 0 px, so the tests size the root in pixels).

Open: an in-game check on the Graphics page at 1920 x 1080 (windowed, with the wheel over the list and the keys named in `settings-key-scroll`), with a dump of the pane's size if it still fails. The tests stay as regression coverage; they do not show a fix.

## Live check and key cause, 2026-12-10

In-game record: [ui-checks/2026-12-10-settings-scroll.md](../../../dev/ui-checks/2026-12-10-settings-scroll.md). The pane scrolls when asked (300 px), so the layout is fine. Page Down moves the pane once (29 px, the focus reveal) and not again, so the lower rows of the Graphics page (Light distance and below) are unreachable with the keys. The help text promises Page Up/Down, Home and End, but no system applied the paging actions to the pane.

Fix: `key_scroll_pane` in `settings_screen/page/systems.rs` (Page Up/Down by a page, Home and End to the ends, stick and line steps by a row), registered next to `scroll_pane`. The headless test `page_down_scrolls_the_settings_pane` (`tests/scroll_keys.rs`) fails on `master` and passes with the fix.

Still open: the mouse wheel in game. The protocol cannot set the window cursor, so a wheel test through it shows nothing; a real-mouse check or a protocol cursor command is needed.

## Re-check in game with the fix, 2026-12-10

The fix (`b2425a45`) does not change the game's behaviour yet. In the game the key reaches the action mapping, but the handler `key_scroll_pane` never runs on the Pause -> Settings overlay. The headless overlay test passes, so the difference is in the running game. The wheel handler is in the same chain and is probably affected too. Record: [ui-checks/2026-12-10-settings-scroll.md](../../../dev/ui-checks/2026-12-10-settings-scroll.md), section *Re-check with the paging fix*.

## Cause and fix, 2026-12-10

The pane's scroll systems (wheel and paging keys) ran under `not_modal_active`. The vehicle menu sets `MenuModalActive` while the pause menu is open, so on *Pause -> Settings* the systems never ran. The fix gates them on the report modal only (`no_report_modal`). Live: Page Down scrolls the pane to its end. The wheel is covered by a headless test with the flag set; a real-mouse check in the game is open.

Record: [ui-checks/2026-12-10-settings-scroll.md](../../../dev/ui-checks/2026-12-10-settings-scroll.md), section *Cause found and re-check with the gate fix*.

## Decision brief (2026-12-31)

### Q1. How is the real mouse wheel in the game checked?

- **Options**
  - A. The owner runs one real-mouse wheel check on the Graphics page at 1920x1080. Benefit: closes the last open item. Cost: one session. Risk: low.
  - B. Add a cursor command to the control protocol and test the wheel headless. Benefit: repeatable. Cost: a protocol change. Risk: moderate.
  - C. Close with the headless tests and the key check as evidence. Cost: the wheel is unverified in game. Risk: a wheel-only defect could remain.
- **Evidence:** `key_scroll_pane` at `crates/opts-game/src/settings_screen/page/systems.rs:117` and `scroll_pane` at `:89` (verified 2026-12-31). The paging test file `crates/opts-game/src/settings_screen/tests/scroll_keys.rs` exists (verified). The gate fix (`dd73c7b7`, no-report-modal) is per the ticket (unverified here).
- **Recommendation: A.** Cheaper than B.
- **If the owner defers:** keys work (confirmed in game 2026-12-10); the wheel is unconfirmed.
- **Owner provides:** one real-mouse wheel check.

**Index hand-off:** Q1 (one wheel check).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The owner makes one real-mouse check on the Graphics page at 1920x1080; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

2027-01-02 swarm b07: blocked, the wheel check needs the owner at a running game with a real mouse, 1920x1080, Graphics page (decision 0099, OPTS-146 Q1)
