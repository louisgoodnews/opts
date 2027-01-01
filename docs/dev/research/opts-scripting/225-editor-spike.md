# OPTS-225: Editor spike on Bevy 0.20 `EditableText`

| Metadata | Value |
| :--- | :--- |
| **Story** | [OPTS-225](../../../planning/issues/tasks/OPTS-225-editor-spike-500-line-multi-line-buffer-on-bevy-editabletext-written-v.md) |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Inputs** | [218](218-editor.md) (Option A), [219](219-strategy.md) (D5) |
| **Date** | 2026-12-25 |

## Verdict

**Keep Option A** (native `opts-gui` widgets on `EditableText`). Do not switch to Option C.

Of the five capabilities asked for, four pass headless (caret movement, selection, paste,
scrolling) and one fails (undo: the widget has none). The failure does not call for a web view:
a history beside the widget restores text and caret. The verdict is conditional on the desktop
checklist below; nothing here was seen on a screen.

## How it was tested

`crates/opts-gui/tests/editor_spike/` (test target `editor_spike`): a 500-line buffer in a
600 x 400 node, real Bevy UI layout without a renderer, Bevy's `TextInputPlugin`, and real
`KeyboardInput` messages (not queued `TextEdit`s). Mouse selection is driven by triggered picking
events at chosen positions. On 2026-12-25 the target ran 15 tests: 15 passed, 0 failed (a passing
test can record a missing feature, as the undo and wheel tests do).

```sh
cargo test -p opts-gui --features test-support --test editor_spike -- --nocapture
```

## Results

| Capability | Result | Evidence |
| :--- | :--- | :--- |
| Caret movement (arrows, Home, End, Ctrl+arrows, Ctrl+Home/End) | **pass** | `caret::arrows_home_end_and_document_ends_move_the_caret` |
| Selection by keyboard (Shift+arrows across lines, Ctrl+A) | **pass** | `caret::shift_extends_the_selection_across_lines` |
| Selection by mouse (click, double and triple click, drag) | **pass** (widget logic; hit testing not covered) | `pointer::click_places_the_caret_and_more_clicks_select`, `pointer::drag_selects_across_lines` |
| Undo and redo | **fail** (built in) | `editing::widget_has_no_undo_of_its_own`: Ctrl+Z changes nothing; the `bevy_text` module docs list undo as not implemented. Workaround passes: `editing::snapshot_history_adds_undo_and_redo_with_the_caret` |
| Copy, cut, paste of several lines | **pass**, inside the app only | `editing::copy_cut_and_paste_keep_multiple_lines`; see gap 1 |
| Scrolling (follows the caret, Ctrl+Up/Down, long lines) | **pass** | `scrolling::caret_movement_keeps_the_caret_in_view`, `ctrl_arrows_scroll_without_moving_the_caret`, `long_lines_scroll_horizontally` |

Other measurements:

- Typing, Enter and Backspace: pass (`editing::typing_enter_and_backspace_edit_the_buffer`).
- Cost of one keystroke in 500 lines: 12 to 22 ms (two runs) for two headless frames (dev profile,
  dependencies at `opt-level = 3`, no rendering), measured by
  `editing::one_keystroke_in_500_lines_stays_interactive` (limit 100 ms). The layout holds the
  glyphs of the whole buffer, not only the visible lines, so longer files and the render cost
  need a desktop measurement.

## Gaps the editor has to close (found in the spike)

1. **System clipboard.** The workspace does not enable `bevy/system_clipboard`, so
   `EditableText` copies to an in-app buffer. Enable the feature and check it on each OS.
2. **Undo.** Build it in the L2 buffer (218, recommendation 1). The spike's whole-text snapshots
   prove the hook only; key bindings and grouping of typed characters are not built.
3. **Mouse wheel.** `TextInputPlugin` handles none. A short observer queueing
   `TextEdit::ScrollByLines` works (`scrolling::wheel_needs_our_observer`). There is no
   scrollbar, and no PageUp/PageDown in the key mapping (read from the source, not tested).
4. **Syntax highlighting.** The widget has one style for the whole field and `bevy_text` calls
   rich editing out of scope. A read-only `Text` with coloured spans lays out its glyphs within
   1 px of the editor's (`highlight::coloured_text_overlay_matches_the_editor_glyph_positions`),
   so an overlay over transparent editor text is a workable route. Following the scroll offset,
   clipping, caret drawing above the overlay and relayout cost per keystroke are **not** verified.
   This is the largest remaining risk of Option A.
5. **Tab** moves focus rather than indenting (source reading of the key mapping).
6. **Screen readers.** The widget sets only the AccessKit role; `bevy_text` lists AccessKit
   integration as not implemented.

## Not verifiable here (desktop checklist)

Run `cargo run -p opts-gui --example editor_spike --features bevy/system_clipboard`.
The example was compiled by Clippy without that feature and was never started.

- [ ] Text, caret and selection are drawn, clipped to the box, and the caret blinks.
- [ ] With a real mouse (hit testing): click places the caret; drag, double and triple click select.
- [ ] Dragging past the top or bottom edge autoscrolls.
- [ ] Wheel and touchpad scroll (the example treats pixel deltas as lines: expect too fast on a touchpad).
- [ ] Copy and paste to and from another program, on Linux (X11 and Wayland), Windows and macOS.
- [ ] IME: compose Japanese or Chinese text; the candidate window sits at the caret.
- [ ] Dead keys and AltGr characters (`{`, `}`, `[`, `]`) on a German keyboard.
- [ ] Holding a key repeats without lag in the 500-line buffer; note the frame time.
- [ ] HiDPI scale and a font change keep the caret on the glyphs.
- [ ] A screen reader announces the field (expected to read little).

## When to reopen Option C

If the highlight overlay cannot stay aligned on a desktop, or typing in a 500-line file is
visibly slow with rendering.
