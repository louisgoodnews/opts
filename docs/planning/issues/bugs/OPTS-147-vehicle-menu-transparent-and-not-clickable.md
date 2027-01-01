---
id: OPTS-147
type: bug
title: "The in-game vehicle menu has no background, and its buttons do not respond to clicks"
status: done
resolution: completed
priority: high
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-154]
commits: [ff2777dc]
labels: []
created: 2026-12-08
updated: 2026-12-25
---

# OPTS-147: The in-game vehicle menu has no background, and its buttons do not respond to clicks

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | not assigned (triage) |
| **Status** | done: fixed in `ff2777dc` (same root cause as OPTS-154); the owner's in-game check passed, closed 2026-12-10 |

## Problem

The vehicle menu (Pause, or the vehicle menu key) draws its labels straight over the cockpit. There is no panel behind them, and the entries have no button fill. The entries do not respond to mouse clicks, so the menu can be used only from the keyboard, if at all.

Observed 2026-12-08 on the running game (MAN SD200, cockpit view, *Vehicle* page: *Spawn vehicle...*, *Jump to entry point...*, *Change map...*, *Setvars...*, *Configurations...*, *Line and destination...*, *Close*).

## Where the code is

- `crates/opts-game/src/in_game/vehicle_menu/build.rs:28` and `:30`: entries are built with `ButtonBuilder::filled` and `ButtonBuilder::tonal`. The screenshot shows neither fill.
- `crates/opts-game/src/in_game/vehicle_menu/actions.rs:37` and `:56`: clicks are read as `ButtonClicked` messages and mapped to actions.
- `crates/opts-game/src/in_game/vehicle_menu/select_page/vehicle_list.rs:39`: `BackgroundRole(ColorRole::SurfaceContainerLowest)`; the page panel background is set here, but the panel is not visible in the screenshot.

Working hypothesis, not confirmed: the menu root or its panel is not spawned with its background, and an invisible node above the entries takes the pointer, so the clicks never reach the buttons.

## Story 1.1: find the panel and the pointer target

- [ ] Dump the UI node tree of the open menu (names, `BackgroundColor`, `Node` size, `ZIndex`, `FocusPolicy`). Verified by: the dump attached to this issue.
- [ ] Find the node that is under the pointer when a click fails. Verified by: its name and size in the same dump.

## Done when

- The menu has its panel and button fills, a click on each entry runs it, and a test or a checked run shows it, and the owner has looked, and the gates pass.

## Closure (2026-12-10)

- The owner tested the menu in the game after `ff2777dc` and reports it works: the panel shows and the entries respond to the mouse.
- Story 1.1 (the node dump) was not taken: the fix was confirmed by the owner's check, not by the dump. The two checkboxes stay unticked for that reason.
- The regression test for the root cause is `actions/tests.rs::an_idle_action_pass_does_not_mark_the_menu_changed` (see OPTS-154).
