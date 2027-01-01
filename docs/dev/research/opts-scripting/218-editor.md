# OPTS-218: Built-in IDE-like editor for the OPTS scripting language

| Metadata | Value |
| :--- | :--- |
| **Story** | [OPTS-218](../../../planning/issues/tasks/OPTS-218-research-built-in-ide-like-editor-for-the-scripting-language.md) |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | Research report, proposal for owner decision |
| **Date** | 2026-12-25 (sources read this day) |
| **Method** | Project docs and `crates/opts-gui` code read in the worktree; web sources for crate licences and versions. No build, no game run. |

## Summary

1. Build the editor as native widgets in `opts-gui` (Option A), reusing the existing `TextArea`, `TextField` and virtual list work, so the editor shares the focus, accessibility tree and control protocol of the rest of the UI.
2. Keep the editor on a language-service boundary: parser, checker and completion live in an engine-agnostic L2 crate that returns LSP-shaped data, so the view can change without touching the language.
3. Time-box a spike first on multi-line editing in Bevy 0.20 (`EditableText`); if it fails, fall back to an embedded web view (Option C).
4. The first release is a single-file editor with undo, highlighting from the language's own lexer, compiler diagnostics, and a Run button that feeds the game's output panel and a recorded run log.
5. Completion, go-to-definition, multiple cursors, debugger and formatter are deferred; no GUI-stack change beyond `opts-gui` is proposed.

## Options

| # | Approach | How it is built in | Cost (estimate, not measured) | Risk | Licence of the building blocks |
| :-- | :--- | :--- | :--- | :--- | :--- |
| A | Native `opts-gui` widgets | Multi-line text buffer on Bevy's text stack (`bevy_text::EditableText` is a parley plain editor, per [ui-spikes](../../../src/architecture/ui-spikes.md)); highlighting and gutter drawn by our code; diagnostics as list and inline markers; the `ui.*` control protocol drives it | Medium-high: about 6-10 engineer-weeks for a usable single-file editor (undo, selection, scrolling, gutter, IME checks). Reuses focus, theme, a11y and tests from `opts-gui`. | Bevy 0.20 multi-line `EditableText` not yet proven in this project (`TextArea` still types on its own). IME, caret rendering and screen readers are unverified on a desktop. We own every editing edge case. | Bevy MIT OR Apache-2.0; ropey MIT (for the buffer, if used) |
| B | Third-party immediate-mode editor (egui) inside Bevy | `bevy_egui` plus `egui_code_editor` (keyword highlighting, numbered lines) | Low for the editor surface (about 2-4 weeks), but a second UI stack beside `opts-gui` (theme, focus, a11y and the control protocol would not cover it) | High: no `bevy_egui` release found for Bevy 0.20; the latest found (0.42.0) targets Bevy 0.19. Two UI systems contradict the design system. `egui_code_editor` highlighting is keyword-based, not a parser. | `bevy_egui` MIT per README badge (not confirmed in Cargo.toml); `egui_code_editor` MIT per crate metadata for 0.1.x and 0.2.x (0.3.x licence not confirmed); egui MIT OR Apache-2.0 |
| C | Embedded web view | `wry` child webview over the game window; an editor page (Monaco or CodeMirror 6) inside; IPC through a small bridge; language features via an LSP client in the page | Medium setup (about 3-5 weeks to first run), then low per feature. Adds a bundled web asset and a WebView runtime per OS (WebView2 on Windows, WKWebView on macOS, WebKitGTK on Linux). | Medium-high: no evidence found that `wry` works with Bevy's winit window in this project; WebKitGTK is a Linux runtime dependency; a JS bridge is a second protocol; the page's state is outside `opts-gui` tests and the control protocol unless we add a bridge. Security: the page must not reach the filesystem except through the bridge. | `wry` Apache-2.0 OR MIT; Monaco MIT; CodeMirror MIT |
| D | Standalone or external editor with an LSP server | A language server (`tower-lsp-server`, or our own server on `lsp-types`) for an external editor such as VS Code or Helix | Low for the editor (none to build), medium for the server | Does not meet the owner's requirement of a built-in editor. Useful later as a bonus, not as the editor. | `tower-lsp` MIT OR Apache-2.0 (checked); `lsp-types` MIT (search only, not confirmed in Cargo.toml); `ls-types` MIT OR Apache-2.0 |
| E | Embed an existing Rust editor | Helix (editor core) or Lapce (desktop editor) as a library | High: neither is a library designed for embedding in another engine's window; Helix is a terminal application | High: integration and maintenance cost; licence mix (Helix MPL-2.0, Lapce Apache-2.0; one informal note says Lapce reused Helix snippets, unverified) | Helix MPL-2.0; Lapce Apache-2.0 |

**Shared building block (needed by A, B, C).** A language-service crate in L2: `opts-script-lang` (name to be set by OPTS-216) exposing lex (tokens with spans), parse, check (diagnostics with file, line, column, severity, code), and a completion and definition query later. Syntax highlighting can use the lexer directly for the first release. A tree-sitter grammar (`tree-sitter` MIT, grammar tooling MIT) is an option for incremental highlighting in a large file; it is not needed for scripts of a few hundred lines. The text buffer can be a rope (`ropey`, MIT) if the buffer needs O(log n) edits.

**Comparison verdict.** A is the only option that keeps focus, theme, accessibility tree, localisation and control protocol (`ui.*` commands) in one place, which the project's rules require (CLAUDE.md section 9, the GUI interaction layer). Its cost is the editing core. B adds a second UI stack and is blocked by the missing Bevy 0.20 release of `bevy_egui`. C is the fallback: it gives the best editing for free but moves the editor out of the test and protocol surface. D and E do not meet the built-in requirement.

## Minimum feature set for the first release

Each item is in the first release because a script cannot be written, checked and run without it.

1. Open, edit and save one `.script` file from a project scripts folder; a file list of that folder.
2. Text editing with undo and redo, cut, copy, paste, select, and the platform keyboard layout (through Bevy `EditableText`; see [ui-spikes](../../../src/architecture/ui-spikes.md) section 1).
3. Syntax highlighting produced by the language's own lexer, with a theme colour per token class from the design tokens (no hard-coded colours; the `hardcoded_colours` rule applies).
4. Diagnostics from the compiler: a problems list with file, line and column, and a marker on the line. The same errors the game reports on load.
5. Line numbers, a caret position in the status line, and scrolling by keyboard and pointer.
6. Run (see the next section), stop, and an output panel with the script's own `print` lines and runtime errors with file and line.
7. Keyboard-only use: every command has a key binding and an action id, so `ui.action` and `ui.click` can drive it for humans and AI agents.
8. User-visible strings only through the localisation keys (`l10n`), and every control has a tooltip or a reason when disabled (`disabled_without_reason` rule).

## Deferred features with reasons

| Feature | Why deferred |
| :--- | :--- |
| Completion | Needs a stable symbol table from the language design (OPTS-216) and a popup widget; the first release can use the snippet list from the language reference instead. |
| Go-to-definition and find references | Needs the symbol index of the checker; after the first release the checker exists. |
| Hover information | Depends on completion and symbol index. |
| Multiple cursors and column selection | High editing-core cost for little gain on short scripts. |
| Breakpoints and step debugger | Needs the script VM to pause at a line (OPTS-217 runtime); the first release shows errors and output only. |
| Live variable inspection while running | Needs a read-only snapshot API from the runtime; deferred until the run log format is settled. |
| Formatter | Language style is not yet decided (OPTS-216). |
| Multi-file project tree and search across files | The first release has one open file and a folder list. |
| Git integration, minimap, themes beyond the design tokens | Not needed for scripts; cost without benefit. |
| Vim or Emacs key bindings | Possible through the action layer later; not needed for the first users. |
| External editor support through LSP | Option D; the language server can be added later on the same checker. |
| Collaborative editing | Out of scope for a single-player simulator. |

## Running a script in the game from the editor

**What the user sees** (proposal):

1. Press Run (or the key binding). The editor first checks the file. If there are errors, the problems list opens and the run is refused; nothing is started.
2. A target picker names what the script attaches to: the player vehicle, a named vehicle or object in the scene, or the global scope. The first release offers the player vehicle and the global scope only.
3. The script starts at the next simulation tick, not in the middle of a frame, so runs are deterministic and replayable. The game shows a Running badge in the editor's status line.
4. The output panel fills with `print` lines and runtime errors. A runtime error stops the script, names file, line and column, and leaves the game running.
5. Stop ends the script at the next tick. Editing the file while it runs does not change the run; the editor shows "file changed since run" and offers a re-run.

**What is recorded** (proposal, written to the session folder so it is saved with the session save, see [session-save](../../../src/architecture/session-save.md)):

- a run record: run id, script path, a content hash of the source, game build version, the scene and session seed, the start and stop tick, the target, the exit status (finished, stopped, error);
- the output lines with their tick numbers;
- any diagnostics present at the start of the run (empty when the run started, since errors block it).

The record uses the same protocol-visible form as the other control commands, so an AI agent can read the last run with one call. The record is plain text (JSON lines), so it can be diffed and attached to a bug report. Whether the record is kept after the session ends is an owner decision (below).

## Recommendation

1. **Adopt Option A** as the editor: native widgets in `opts-gui`, built on the Bevy `EditableText` path already used by `TextField`, with the editing core written as a small, tested, engine-agnostic buffer in L2 (text, caret, selection, undo), so the logic is unit-testable without a window.
2. **Time-box a spike (2-3 days)** before the strategy is accepted: a multi-line editor of 500 lines on `EditableText`, checking caret, selection, undo, paste and scrolling with the headless harness, plus a list of what needs a desktop session. If the spike fails, switch to Option C and keep the same language-service boundary.
3. **Do not adopt** `bevy_egui` or an embedded third-party editor: no Bevy 0.20 release was found, and a second UI stack breaks the one-UI rule.
4. **Build the language service first** (diagnostics and highlighting), since both the editor and the game need it.

## Owner decisions

1. Accept Option A with the spike, or go straight to Option C (embedded web view, Linux runtime dependency)?
2. Is a web view acceptable as a runtime dependency on Linux (WebKitGTK) and on Windows (WebView2)?
3. Which target can a script be run on in the first release: the player vehicle and the global scope only?
4. Should run records be kept after the session ends, and for how long?
5. Should an LSP server be planned for external editors, or is the built-in editor the only editor?
6. Is the cost range above acceptable for a first release (about 6-10 engineer-weeks for Option A)?

## What I could not verify

- Multi-line editing, IME and caret rendering of `EditableText` in Bevy 0.20 on a desktop. The existing notes come from a source reading in ui-spikes; no run was done.
- That `wry` can attach a child webview to the Bevy 0.20 window in this project.
- Whether a Bevy 0.20 compatible `bevy_egui` exists. The search found only 0.42.0 for Bevy 0.19.
- The licence of `lsp-types` (search pages say MIT; no Cargo.toml read), the licence of `egui_code_editor` 0.3.x, and the licence text of `bevy_egui` (README badge only).
- Any Lapce and Helix code overlap; the note found is informal.
- All cost figures are estimates from the shape of each option, not measured spikes.
- Accessibility with a screen reader in each option.
- No build, no test and no game run were done in this story (the instruction was not to build).

## Sources

All read on 2026-12-25.

- Bevy 0.20 release notes and migration (read via search results): https://bevy.org/news/bevy-0-20/
- bevy_egui repository and support table: https://github.com/mvlabat/bevy_egui
- bevy_egui 0.42.0 docs (Bevy 0.19 example): https://docs.rs/crate/bevy_egui/0.42.0
- bevy_egui 0.40.1 docs: https://docs.rs/crate/bevy_egui/0.40.1
- egui_code_editor crate page: https://lib.rs/crates/egui_code_editor
- egui_code_editor 0.2.1 manifest: https://docs.rs/crate/egui_code_editor/0.2.1/source/Cargo.toml.orig
- egui_code_editor 0.3.3 source: https://docs.rs/crate/egui_code_editor/0.3.3/source/src/lib.rs
- tower-lsp 0.20.0 manifest: https://docs.rs/crate/tower-lsp/latest/source/Cargo.toml
- tower-lsp-server 0.23.0: https://docs.rs/crate/tower-lsp-server/latest
- lsp-types on licenses.dev: https://licenses.dev/cargo/lsp-types/0.94.1
- ls-types 0.0.6 README: https://docs.rs/crate/ls-types/0.0.6/source/README.md
- tree-sitter 0.26.9 manifest: https://docs.rs/crate/tree-sitter/0.26.9/source/Cargo.toml
- wry 0.57.0 docs: https://docs.rs/crate/wry/0.57.0
- wry repository: https://github.com/tauri-apps/wry
- ropey 1.6.1 README: https://docs.rs/crate/ropey/latest/source/README.md
- Helix repository: https://github.com/helix-editor
- Lapce licence listing: https://www.linuxlinks.com/lapce-fast-powerful-code-editor/
- Rhai README (licence, embedding): https://docs.rs/crate/rhai/1.25.0/source/README.md
- Project: [ui-spikes](../../../src/architecture/ui-spikes.md), [gui-interaction-layer](../../../src/architecture/gui-interaction-layer.md), [script-vm](../../../src/architecture/script-vm.md), [control-protocol](../../../src/architecture/control-protocol.md), [opts-debugging](../../../src/architecture/opts-debugging.md), [ADR-0002](../../../src/adr/0002-clean-room-policy.md)
