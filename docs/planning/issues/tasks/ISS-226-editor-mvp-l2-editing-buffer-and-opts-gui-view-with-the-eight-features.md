---
id: ISS-226
type: task
title: "Editor MVP: L2 editing buffer and opts-gui view with the eight features of strategy section 3"
status: in-progress
resolution: null
priority: medium
severity: null
milestone: M-0202
epic: null
blocked_by: []
relates_to: [ISS-224]
commits: [54ba48d4]
labels: []
created: 2026-12-25
updated: 2026-12-29
---

# ISS-226: Editor MVP: L2 editing buffer and opts-gui view with the eight features of strategy section 3

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | partly done 2026-12-27: L2 editing buffer in `opts-script-lang` (`54ba48d4`, on `master`); the `opts-gui` view and features 1, 3 to 8 are open. ISS-224 (T5, Run/Stop) is open. Hand-back: [iss226-editor-mvp-handback.md](../../../dev/research/iss226-editor-mvp-handback.md). |
| **Area** | scripting language, runtime, editor |
| **Strategy item** | T7 in [219-strategy.md](../../../dev/research/opts-scripting/219-strategy.md), section 5 |

## Summary

Editor MVP: L2 editing buffer and opts-gui view with the eight features of strategy section 3. Decisions D1 to D8 of the strategy are accepted (2026-12-25).

## Depends on

- ISS-220, ISS-224, ISS-225

## Acceptance criteria

- Acceptance A8 passes; the problems list shows T2 diagnostics.
- Follows `CLAUDE.md`: agent worktree, every cargo call under `flock /home/user/opts-build.lock`, no attribution in commits.

## Clean-room note

The language is OPTS's own. No OMSI script syntax or text is used (ADR-0002).

## Feature state (strategy section 3)

| # | Feature | State |
| :--- | :--- | :--- |
| 1 | Open and save one `.script` file from a fixed folder | open: buffer has `load` and `is_dirty`/`mark_saved`; file I/O and the folder are in the view |
| 2 | Insert, delete, select, cut, copy, paste, undo, redo | partly done in L2 (`54ba48d4`); keyboard layout mapping open in the view |
| 3 | Line numbers, caret line and column, scrolling | partly done: `line_col`, `line_count` in L2; rendering and scrolling open |
| 4 | Highlighting from the language lexer, design tokens | open |
| 5 | Problems list with marker from checker diagnostics | open (checker on master as `11d04e13`) |
| 6 | Run and Stop with output panel | open: waits for ISS-224 (T5) |
| 7 | Every command has an action id reachable through `ui.action` | open |
| 8 | Localisation keys and tooltips | open |

Acceptance A8 is open. The problems-list check is open.

## Open items

- `opts-gui` view on `bevy_text::EditableText` (Option A, ISS-225 verdict): features 1, 3 to 8, and the undo caveat from ISS-225 (undo is not built into the widget; the L2 buffer now provides it).
- Run and Stop (feature 6): after ISS-224.
- Keyboard layout mapping and pointer selection: view work.
- Acceptance A8 and the problems-list check: after the view and actions exist.
