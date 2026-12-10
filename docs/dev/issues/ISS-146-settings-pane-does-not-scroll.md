# ISS-146: The in-game Settings pane does not scroll

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | not assigned (triage) |
| **Status** | open, 2026-12-08; investigated 2026-12-10: not reproduced in the headless layout, cause not found |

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
