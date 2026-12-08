# ISS-146: The in-game Settings pane does not scroll

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | not assigned (triage) |
| **Status** | open, 2026-12-08 |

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
