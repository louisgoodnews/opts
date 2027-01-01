# Settings pane: scrolling on the Graphics page, in-game check, 2026-12-10

Build: `opts-game` debug binary from `master` (`7740cf5a`), before the paging fix. Berlin-Spandau, MAN SD200 - SD77, `--autostart --windowed --camera ego --traffic 0 --pedestrians 0 --no-hot-reload`, windowed 1920 x 1080, control port 44201, driven through the control protocol on loopback with a token file. Shut down by `shutdown` at the end; no panics in the run log. Run under `game.lock`.

Question: OPTS-146, *the Settings pane does not scroll*: can the lower rows of the Graphics page be reached with the wheel and with the keys?

## Steps and results

| # | Step | Result |
| :-- | :--- | :--- |
| 1 | Pause (Escape), `ui.click pause.settings` | PASS: the Settings overlay opens on the Graphics page |
| 2 | Read the pane's scroll area (`ui.screen`) | content 862 x 3666, viewport 862 x 759, max offset 2907, at top |
| 3 | `ui.scroll --target settings/region:n1 --by 300` | PASS: the offset moves to 300 px (the pane can scroll) |
| 4 | Mouse wheel (`input.mouse.scroll --delta -10` and `-30`) over the pane (`input.mouse.position` 1043, 514) | NOT SHOWN: offset stays 0. The protocol's mouse move does not set the window cursor, and the wheel handler reads that cursor, so this run cannot tell a real mouse from the protocol. Open. |
| 5 | Focus the Shadow distance row (`ui.focus`), `input.key PageDown` | Offset moves 29 px (the focus reveals the row); the next Page Down does nothing |
| 6 | Tab through the page (40 presses) | Focus wraps to Window mode; the offset stays 29 px |

## Rows out of reach by the keys

The rows of the Graphics page (screen rectangles, physical px): Default FOV 688, View distance 775, Shadow distance 852, **Light distance 929, Detail distance 1016**, Rain intensity 1653, Snow intensity 1760, Light cone cap 2590, Mirror count 2774, Light governor target FPS 3259, Exhaust particles 3697. The pane's visible area ends at y 894, so from Light distance down the rows stay out of view while the keys leave the offset at 29 px.

## Reading of the result

- The pane scrolls when told to (step 3), so the layout is not the cause.
- Page Down is not handled on the Settings page. The help text (`settings-key-scroll`) promises Page Up, Page Down, Home and End; no system consumed the paging actions for this pane.
- The wheel is not decided by this run (step 4).

The headless tests added in the same work (`scroll_keys.rs`) confirm the paging gap: `page_down_scrolls_the_settings_pane` fails on `master` with `Page Down did not scroll the pane (position 0)`, and passes after the fix.

## Re-check with the paging fix (same day, `b2425a45`)

Debug build from `agent/settings-scroll-keys` with the fix. Same run setup, plus a temporary log line in the key mapping and in the new handler (removed before the commit).

| # | Step | Result |
| :-- | :--- | :--- |
| 7 | Pause, Settings, focus `graphics.default_fov/down` (`ui.focus`, focus confirmed by `ui.screen`), `input.key PageDown` / `End` | offset stays 0 px |
| 8 | Log line in `keyboard_actions` | End and Tab arrive: `key=End, in_text=false` (and `in_text=true` when focus is in the search field) |
| 9 | Log line at the top of `key_scroll_pane` | never printed in game: the handler does not run on the Pause -> Settings overlay |

So in the game the key reaches the action mapping, but the pane handler does not run. The same system chain holds the wheel handler (`scroll_pane`), so the wheel is probably not running either. Headless, the same overlay scrolls with End (`end_scrolls_the_pane_in_the_pause_overlay`), so the difference is in the running game and is not found yet.

The fix is therefore not confirmed in game. Next: find why the `SettingsPagePlugin` chain (`settings_screen/page.rs`) does not run in the game, for example with a log at the head of `scroll_pane` and `rebuild_page`.

## Cause found and re-check with the gate fix

The probe (temporary, removed) showed the cause. The vehicle menu sets `MenuModalActive` to true whenever the pause menu is open (`in_game/vehicle_menu/plugin.rs`, `open = ... || pause.open`). The pane's scroll systems ran only under `not_modal_active`, which that flag disables, so while the pause menu was open neither the wheel nor the paging keys reached the pane. On the Settings screen the flag is false, so the pane scrolls. The headless tests never set the flag, which is why they passed.

Fix: the pane's scroll systems now run under `no_report_modal` (only the report modal stops them). Headless tests with the flag set fail before the fix and pass after it (`end_scrolls_the_pause_overlay_while_the_pause_menu_gate_is_up`, `the_wheel_scrolls_the_pause_overlay_while_the_pause_menu_gate_is_up`).

Live, with the fix (debug build of the branch, same run setup):

| # | Step | Result |
| :-- | :--- | :--- |
| 10 | Pause, Settings, focus `graphics.default_fov/down`, `input.key PageDown` | offset 0 -> 723 px |
| 11 | Three more Page Downs | offset 2892 px, `at_bottom=false` (the maximum is 2907) |
| 12 | Rectangles of the lower rows | Exhaust particles at y 834 (inside the pane, 135..894); Light distance scrolled above the pane |

The wheel is still not checked live: the protocol cannot set the window cursor. The headless wheel test with the flag set passes.
