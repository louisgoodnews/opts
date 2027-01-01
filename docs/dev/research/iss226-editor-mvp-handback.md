# OPTS-226 hand-back: editor MVP, first slice (L2 editing buffer)

| Field | Value |
| :--- | :--- |
| **Ticket** | [OPTS-226](../../planning/issues/tasks/OPTS-226-editor-mvp-l2-editing-buffer-and-opts-gui-view-with-the-eight-features.md) |
| **Branch** | `agent/iss226-editor-mvp` (merged to `master`, decision 0074) |
| **Commits** | `54ba48d4` buffer slice in `opts-script-lang`; the ticket, board and this hand-back are in the commits that follow it |
| **Status** | partly done: the L2 buffer is done; the `opts-gui` view and most of the eight features are open |

## What was built

`crates/opts-script-lang/src/buffer.rs` with `buffer/chars.rs`, `buffer/history.rs` and `buffer/motion.rs`, exported as `Buffer` and `Motion`. Test file: `crates/opts-script-lang/tests/buffer_edit.rs` (11 tests).

- Text with caret and selection; `\r\n` becomes `\n` on load and paste.
- Insert, backspace, delete, cut, copy, paste; insert replaces the selection.
- Undo and redo by whole-state snapshots, at most 500 changes; a new change clears redo; empty changes are not recorded.
- Caret motion: left, right, up, down (column kept in characters), line start and end, document start and end; shift-extend; plain left and right collapse a selection.
- Line and column (1-based, characters) for the status line; line count.
- Dirty flag: `load`, `mark_saved`, `is_dirty`.

Limits: no keyboard layout, no pointer handling, no scroll, no rendering. Undo stores full copies, which is fine at script size.

## The eight features (strategy section 3)

| # | Feature | State |
| :--- | :--- | :--- |
| 1 | Open and save `.script` from a fixed folder | open (buffer side done: `load`, dirty flag) |
| 2 | Insert, delete, select, cut, copy, paste, undo, redo | partly done (L2); keyboard layout open |
| 3 | Line numbers, caret line and column, scrolling | partly done (L2 line/column); rendering and scrolling open |
| 4 | Highlighting from the lexer, design tokens | open |
| 5 | Problems list from checker diagnostics | open |
| 6 | Run and Stop, output panel | open: depends on OPTS-224 (T5), which is open |
| 7 | Action ids through `ui.action` | open |
| 8 | Localisation keys and tooltips | open |

Acceptance A8 is open. The problems-list check is open.

## Checks run

- `python -I locked_cargo.py test -p opts-script-lang --no-fail-fast`: all suites pass (buffer 11, check 5, good 5, bad 2, doctest 1, unit 6).
- `python -I locked_cargo.py clippy -p opts-script-lang --all-targets -- -D warnings`: exit 0.
- `python scripts/structure_audit.py check`: 0 files over 150 LOC, 0 functions over 80 LOC, 0 regressions.
- `python scripts/test_local_ci.py`: 18 tests OK.
- `python scripts/local_ci.py --only 10-hygiene,20-docs,25-structure,30-script-tests`: exit 0, "Local CI PASSED", 0 failed.

## Modules not run

- `opts-gui` and every other crate: not touched, not built, not tested.
- The full gate and the workspace-wide `cargo test`: not run (owner instruction).
- `--os all` cross-platform check: not run; the change has no `cfg` and no dependency change.
- Rustdoc with `-D warnings` for `opts-script-lang`: not run by hand.

## Skipped inside the run

The summary reads "0 skipped", but two modules skip tests inside themselves:
- `test_blender_detect.py`: 6 tests skipped (`OK (skipped=6)`).
- `test_linux_only.py`: 2 tests skipped (`OK (skipped=2)`).
Log: `C:/Users/LouisGoodnews/AppData/Local/Temp/claude/s/668761074208/scratchpad/iss226-localci.log`.

## Open owner decisions and dependencies

- Checker decisions (int to float widening, host surface) are unchanged. The buffer does not depend on them.
- The view depends on the OPTS-225 verdict (keep Option A). OPTS-225 found that undo is not built into `EditableText`, so the L2 undo is the one to use.
- Run and Stop depends on OPTS-224 (open) and OPTS-223 (open).
- The ticket's dependency on OPTS-224 is not met, so the ticket cannot close yet.
