# OPTS-219: OPTS scripting strategy

| Field | Value |
| :--- | :--- |
| **Story** | [OPTS-219](../../../planning/issues/tasks/OPTS-219-strategy-scripting-design-first-slice-and-owner-decisions.md) |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | Strategy proposal for owner decision. Nothing here is accepted syntax or accepted design. |
| **Inputs** | [216](216-language-design.md), [217](217-runtime-and-engine.md), [218](218-editor.md), [README](README.md) |
| **Date** | 2026-12-25 |

Tags used below: **[Brief]** the owner's brief (decided); **[R216]**, **[R217]**, **[R218]** a recommendation of that report (pending owner decision, section 4); **[S]** proposed by this strategy.

## 1. Summary

- Build OPTS's own statically typed block language with event handlers [R216], run by an OPTS bytecode VM derived from the `opts-sim` script VM [R217]. Rhai is only a throwaway prototype option.
- Scripts read a snapshot and write only declared outputs through a command buffer. The buffer is applied after the script set, in `FixedUpdate`, sorted by (script, entity, index) [R217].
- Editor: native `opts-gui` widgets on Bevy `EditableText`, gated by a 2 to 3 day multi-line spike; embedded web view as fallback [R218].
- First step for game and editor alike: a language-service crate (lex, parse, check) [R218].
- First slice: one object script on one static scenery object, one run path (Run, check, start at next tick), eight editor features [S].
- The main risk is cost: no estimate was measured (216: 3 to 6 milestones; 218: 6 to 10 engineer-weeks).

## 2. Architecture

### 2.1 Language

- [Brief] A custom language of OPTS's own, easy to learn, that scripts vehicles, people and objects and can extend core functionality. It comes with a built-in IDE-like editor.
- [R216] Family D: a small, statically typed, block-structured language. Braces, plain English keywords, no sigils. Handlers `on tick`, `on event`, `on spawn` (from family C).
- [R216] Typed handles from queries replace string names. Missing objects are `Option`, not nil. Unit types (for example `kmh`, `m`, `s`) catch unit mix-ups.
- [R216] No recursion. `while` is allowed only under an instruction budget. `for` iterates finite collections.
- [R216] A script declares its kind (`vehicle`, `person`, `object`, `extension`). The compiler rejects host calls the kind does not own.
- [S] Slice subset: `script object`, `let`, `on spawn`, `on tick`, `if`, assignment, int, float, bool and one unit type, `while` (for the budget test), `print`. Excluded: `match`, `emit`, events, extension commands.

### 2.2 Runtime

- [R217] An OPTS bytecode VM in pure Rust, derived from `opts-sim`'s script VM (Bevy-free, interned names, seeded randomness, macro depth 64).
- [R217] A count-based instruction budget per script per step. Exceeding it stops that script for the step; its uncommitted commands are dropped.
- [R216] A runtime fault aborts that handler call, writes a diagnostic (script, line, entity) and keeps the last good state. Three faults in a row disable the handler.
- [R217] Single-threaded. Rayon inside `FixedUpdate` is not allowed by the determinism rules.
- [R217] Rhai: prototype only, and only after its determinism is shown by our own test. Luau via `mlua` is the named fallback if the language is Lua-like (C++ build). Wasmtime is rejected: authors would need a compile step.
- [S] The `opts-sim` VM is an untyped stack machine (216 F1: float and string stacks). The type checker is new work. No report says whether the VM can carry types; not verified.

### 2.3 Editor

- [R218] Option A: native widgets in `opts-gui` on `bevy_text::EditableText`, reusing `TextField` and `TextArea`. The editing core (text, caret, selection, undo) is an engine-agnostic L2 buffer, testable without a window.
- [R218] Spike first (2 to 3 days). If it fails, Option C: a `wry` web view with Monaco or CodeMirror 6, with WebView2, WKWebView or WebKitGTK at runtime.
- [R218] Rejected: `bevy_egui` (no Bevy 0.20 release found; 0.42.0 targets Bevy 0.19) and external editors (not built-in). LSP is a later bonus on the same checker.
- [R218] Language service: lex with spans, parse, check, diagnostics with file, line, column, severity and code. The crate name is not set in any report; this strategy proposes `opts-script-lang`.

### 2.4 Engine boundary

| | Rule | Source |
| :--- | :--- | :--- |
| Read | Fixed step index and step length. Declared component values from the object's manifest, copied in fixed id order. Own state and seeded generator. Event payload. | [R217], [R216] |
| Read, not allowed | Wall clock, the real-time `Res<Time>`, files, network, threads. Time comes from `ctx.dt` and `ctx.step`. | [R216], [R217] |
| Write | Only manifest-declared outputs, by appending commands to a buffer. No direct ECS writes. Spawn or despawn only declared kinds. | [R217] |
| Caps | Per-step caps on spawns, emitted events and host calls. Numbers not measured. | [R217] |
| When: run | Scripts run in `FixedUpdate`, in one set after physics, never in `Update` or rendering. | [R217] |
| When: commit | The buffer is applied after all scripts in the set, sorted by (script id, entity id, command index). | [R217] |
| When: start and stop | A run starts and stops at a tick boundary, never mid-frame. | [R218] |
| When: hot reload | A valid program swaps at a step boundary. Invalid code keeps the old program and reports the file and line. State is kept only if the declared state fields match; otherwise it resets to `{init}` and the user is told. | [R217] |
| Gap | The 216 example has extension commands and `app.open_panel`. No report defines the extension boundary: it is outside the `FixedUpdate` model. Not in the slice. | [S] |

## 3. First vertical slice

**Script kind:** `object` only, on one static scenery object placed in one test scene. The object's dimensions come from the scenery page, not read in this strategy.

**Behaviour (proposal):** on spawn, `print` one line. On each tick, count and toggle one declared output, for example a `lit` flag, every N ticks. This needs `let`, `if`, assignment, `print` and a declared output, and nothing else.

**One run path:** editor Run, then check (on errors, the problems list opens and nothing starts), then compile to bytecode, then attach to the named object, then start at the next tick, then run in `FixedUpdate` under the budget, then commit the buffer. Output panel shows `print` lines and runtime faults with file and line. Stop ends the run at the next tick. Run records are not in the slice (section 4, D6).

**Minimum editor feature set (all eight are needed to write, check and run a script):**

1. Open and save one `.script` file from a fixed scripts folder.
2. Insert, delete, select, cut, copy, paste, undo and redo, on the platform keyboard layout.
3. Line numbers, caret line and column in the status line, keyboard and pointer scrolling.
4. Highlighting from the language's own lexer, colours from design tokens.
5. Problems list with file, line and column, and a marker on the line. The same errors the game reports on load.
6. Run and Stop. Output panel with `print` lines and runtime errors.
7. Every command has an action id reachable through `ui.action` and `ui.click`.
8. User-visible strings through localisation keys. Every control has a tooltip or a reason when disabled.

Deferred: completion, go-to-definition, hover, multiple cursors, debugger, formatter, run records, LSP ([R218] gives the reasons).

**Acceptance tests (slice):**

- **A1 Check:** a valid object script checks and its declared handlers are listed. A host call that the object kind does not own gives a diagnostic with file, line, column and code.
- **A2 Faults:** a division by zero in `on tick` aborts that call, writes one diagnostic with the entity id and keeps the last committed output. Three faults in a row disable the handler.
- **A3 Budget:** a `while` loop with no exit stops after exactly the configured instruction count. Its uncommitted commands are dropped. The count is identical on repeat runs.
- **A4 Determinism:** same script, same seed and inputs give the same state hash on repeated runs. The test sits beside `crates/opts-traffic/tests/determinism_baseline.rs` (217, section 2).
- **A5 Command order:** two writes to one output in one step, from two scripts, resolve by (script id, entity id, command index), whatever the schedule order.
- **A6 Run path (headless):** Run with a checker error does not start and opens the problems list. A clean run starts at the next tick; Stop ends it at the next tick.
- **A7 Hot reload:** a valid edit swaps at a step boundary. An invalid edit keeps the old program and reports the file and line.
- **A8 Action coverage:** every editor command has an action id, and a test drives it through `ui.action`.

**Checks for `scripts/local_ci.py`:** the script does not hold a module list. It runs the modules in `scripts/ci/checks/` (headers `# desc`, `# group`, `# mirrors`; see `scripts/ci/README.md`). So the checks are added as modules there, plus `scripts/test_local_ci.py` if a new workflow step needs one. Proposed:

- `36-script-fixtures.py` (group `fast`): every fixture in the script-fixtures folder is listed with an expected result, and the list matches the files on disk. Compiles nothing.
- `38-script-editor-actions.py` (group `fast`): every editor action id has a binding and a localisation key.
- `39-script-tests.py` (group `build`): runs the language, VM and determinism tests (A1 to A5). Calls cargo, so it is outside `--fast`.

## 4. Owner decisions

**Accepted.** D1 to D8 stand as recommended below: accepted by the owner on 2026-12-25 (recorded in OPTS-224
and OPTS-227) and restated in [decision 0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md)
(OPTS-215, 2027-01-02).

Merged from 216 O1 to O5, 217 items 1 to 5, and 218 items 1 to 6 (each is listed once).

**D1. Own language and own VM, or an embedded language?** (216 O1, 217-1)
Options: (a) own language and VM; (b) Rhai for a prototype, then own; (c) Luau or Lua-like via `mlua` (C++ or C build). Recommendation: (a), with Rhai as a throwaway prototype only. Reason: only (a) meets the brief without another language's semantics; the existing `opts-sim` VM avoids a third-party determinism question. Cost is the price (216 estimate, not measured). Fallback: (c), if T3 sizing shows the VM cost is too high.

**D2. Surface: braces and static types with inference?** (216 O2, O3)
Options: indentation or braces; required types or optional. Recommendation: braces, and required static types with inference. Reason: the editor and error recovery are simpler with braces; beginners write no annotations.

**D3. Instruction budget for loops?** (216 O4, 217-2)
Options: a fixed number now; a budget set from measurement. Recommendation: a count-based budget per script kind, shown in the editor, with the value set from the slice's measurements. Reason: a count is reproducible; no measured number exists yet (the 80 µs figure in `script-vm.md` is not re-checked here).

**D4. Script surface by kind: handler set and writable state?** (216 O5, 217-3)
Options: open or fixed handler set; any component writable or only manifest-declared outputs. Recommendation: fixed handler set per kind; writes only to declared outputs. Extension scripts stay out until their boundary is researched (section 2.4). Reason: determinism and one owner per file.

**D5. Editor route: spike then native, or web view now?** (218 owner decisions 1, 2)
Options: (a) Option A with the spike, web view as fallback; (b) Option C now. Recommendation: (a). Reason: focus, theme, accessibility and the control protocol stay in one UI. Option C needs WebKitGTK on Linux and WebView2 on Windows at runtime; accept that only if (a) fails.

**D6. Run target and run records?** (218 owner decisions 3, 4)
Options: target is the player vehicle and global scope (218 default), or a named object; records kept for the session's life or not kept. Recommendation: the slice runs on a named object; the vehicle and global targets follow. Run records as JSON lines in the session folder, deleted with the session. Reason: the object case is the slice; records support bug reports and replays, and their retention can be decided later.

**D7. Runtime lifecycle: state on hot reload, parallel scripts?** (217-4, 217-5)
Options: keep state when declared fields match (217 default) or always reset; parallel scripts now or later. Recommendation: reset to `{init}` on a changed declaration and tell the user; no parallel scripts in the slice, and revisit only after the bit-equality test with 1, 2, 4 and 8 workers. Reason: simpler and deterministic.

**D8. Accept the cost range, and plan LSP?** (218 owner decisions 5, 6)
Options: accept 6 to 10 engineer-weeks for the editor now, or wait for the spike; LSP planned or not. Recommendation: accept the range as a planning figure only, replaced by T6 and T3 results; plan LSP later on the same checker, not now. Reason: the built-in editor is the requirement; LSP would add a second surface.

## 5. Implementation issues (first slice)

Dependencies: T1 then T2 then T3 then T4 then T5; T6 runs in parallel with T1 to T4; T7 needs T1, T5, T6; T8 needs T4 and T7.

- **T1 Language-service crate** (`opts-script-lang`, L2): lexer with spans, parser for the slice subset, errors with file, line, column and code. Depends on: none. Acceptance: fixtures parse each slice construct and reject each malformed fixture at the right line and column.
- **T2 Checker**: static types with inference, object-kind ownership, declared outputs. Depends on: T1. Acceptance: A1.
- **T3 Bytecode compiler and VM** derived from `opts-sim`, with count-based budget and per-handler fault isolation. Depends on: T2. Acceptance: A2 and A3.
- **T4 Engine boundary**: read snapshot, manifest, command buffer applied after the set, sorted. Depends on: T3. Acceptance: A5.
- **T5 Object-script run path** in `opts-game`: attach to the named object in the test scene, start and stop at the next tick, output and faults to the output stream, hot reload at a step boundary. Depends on: T4. Acceptance: A6 and A7.
- **T6 Editor spike**: a 500-line multi-line buffer on `EditableText`: caret, selection, undo, paste, scrolling, headless, plus a desktop checklist for what headless cannot show. Written verdict: keep Option A or switch to C. Depends on: none. Acceptance: spike report with a pass or fail for each capability.
- **T7 Editor MVP**: L2 editing buffer and `opts-gui` view with the eight features of section 3. Depends on: T1, T5, T6. Acceptance: A8, and the problems list shows T2 diagnostics.
- **T8 Determinism test and local CI modules**: script bit-equality test beside `determinism_baseline.rs`; modules `36`, `38`, `39` from section 3. Depends on: T4, T7. Acceptance: A4 passes in the full gate; `--list` shows the new modules.

## 6. Risks and what the research could not verify

**From 216:**
- Lua 5.4 and Luau sandbox notes are from memory; `lua.org` and `rhai.rs` did not resolve.
- Crate names, licences and maintenance of Lua and Rhai bindings: not checked.
- Starlark spec read in part (first 100 000 of about 160 000 characters).
- The 3 to 6 milestone estimate for family D is unsized; OPTS-217 was to size it, and it did not.
- OMSI-side behaviour (216 F1 to F7) rests on OPTS documents; no game file was read.
- Learnability for non-programmers: no user test; a design judgement.

**From 217:**
- No build ran: no crate size, compile time or binary cost is measured.
- Rhai float determinism and array and map limits: not verified; the Rhai book did not resolve.
- Wasmtime determinism guidance: docs did not resolve; licence from the GitHub README only.
- piccolo licence and maturity; Rune's multithreaded execution (conflicts with the rules unless disabled).
- Luau interrupt API and memory limits in the `mlua` binding.
- Bevy 0.20 changes to `FixedUpdate` and `Time<Fixed>`: sources cover Bevy 0.13 to 0.18 only.
- Whether the `opts-sim` VM is bit-stable across platforms: the rules page does not claim it.

**From 218:**
- Multi-line `EditableText`, IME and caret rendering in Bevy 0.20 on a desktop: not verified.
- That `wry` can attach a child web view to the Bevy 0.20 window: not verified.
- A Bevy 0.20 build of `bevy_egui`: not found.
- Licences: `lsp-types` (no `Cargo.toml` read), `egui_code_editor` 0.3.x, `bevy_egui` (README badge only).
- Helix and Lapce code overlap: an informal note, unverified.
- All costs are estimates. Screen-reader accessibility: not verified in any option.

**Gaps this strategy found (not in the reports):**
- The extension-script boundary (section 2.4) has no research.
- No report says how a typed query resolves against ECS storage during a step.
- The object's tick rate for a static object is not stated.
- The 216 and 218 estimates overlap and are not additive; no combined figure exists.
- The language-service crate name is left to OPTS-216, which does not set one.

**Process note:** no build, test or game run was done for this report. The fast gate compiles nothing.

## 7. Sources

- Reports read in full: [216-language-design.md](216-language-design.md), [217-runtime-and-engine.md](217-runtime-and-engine.md), [218-editor.md](218-editor.md), [README.md](README.md).
- Story: [OPTS-219](../../../planning/issues/tasks/OPTS-219-strategy-scripting-design-first-slice-and-owner-decisions.md).
- Cited by the reports and not re-read here: `docs/src/architecture/osc-runtime.md`, `determinism-replays.md`, `script-vm.md`, `hot-reload.md`, `ui-spikes.md`, `gui-interaction-layer.md`, `docs/src/adr/0002-clean-room-policy.md`.
- Reports' external sources (full lists in 216 lines 162 to 173, 217 lines 106 to 121, 218 lines 108 to 130): `github.com/mlua-rs/mlua`, `github.com/rhaiscript/rhai`, `github.com/bytecodealliance/wasmtime`, `luau.org/sandbox`, `github.com/kyren/piccolo`, `github.com/rune-rs/rune`, `bevy.org/news/bevy-0-20/`, `github.com/mvlabat/bevy_egui`, `github.com/tauri-apps/wry`, `github.com/bazelbuild/starlark` (spec).
