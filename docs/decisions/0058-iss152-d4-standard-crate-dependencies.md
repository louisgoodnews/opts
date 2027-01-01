# 0058: OPTS-152 D4: dependencies for the standard crates

| Field | Value |
| :--- | :--- |
| **Status** | Accepted (2026-12-09, see the owner decisions below) |
| **Date** | 2026-12-09 |
| **Decided by** | Project owner, 2026-12-09, accepting the research agent's recommended options (commit `6c9405be`) |
| **Scope** | [OPTS-152](../planning/issues/epics/OPTS-152-epic-align-opts-to-template-project.md) story E0, D4; milestone [M-0182](../src/roadmap/phase-19/M-0182.md) |
| **Supersedes** | None |

Research: research agent report, 2026-12-09. The comparison table and sources are in a scratch file outside the repository; the facts used here are in the Context and Options sections.
No architecture ADR is needed: this record only chooses dependencies, and the code structure is unchanged.

## Context

OPTS-152 aligns OPTS to the template project (`local/agentic-starter-for-rust-main`). Three standard crates are
needed: `opts-cli`, `opts-logging` and `opts-debugging`. The owner decided D1 to D3 on 2026-12-09:
extend `opts-cli`, extend `opts-logging` in place on `tracing`, and create `opts-debugging` next to
`opts-debugger`. D4 asks which third-party dependencies each crate should use, and whether the template's
choice still fits OPTS. The template records the same choices in its DEC-002 (logging stack), DEC-003
(cli parser), DEC-004 (debugging approach) and DEC-007/DEC-008 (redaction and runtime levels).

Facts found in the repository (on master, 2026-12-09):

- `opts-logging` uses `tracing` 0.1.44, `tracing-subscriber` 0.3.23 and `tracing-appender` 0.2.5, the same versions as the template.
  It already has a std panic hook (`crates/opts-logging/src/panic.rs`), a runtime level reload (`init.rs`) and retention pruning (`rotation.rs`).
- `opts-cli` uses `clap` 4.6.7 (derive), `rustyline` 14.0.0 (REPL, optional feature) and `serde_json`. It has no completions generator.
- `opts-debugger` uses `clap` and `thiserror`. It stays as the frame and trace tool (D3).
- OPTS licence: MIT OR Apache-2.0. MSRV: 1.97.1. `deny.toml` allows MIT, Apache-2.0 and similar licences, but not Unlicense.
- `tracing-subscriber` 0.3.20 and later fix RUSTSEC-2025-0055 (ANSI escape injection in logged input). OPTS is on 0.3.23.

Requirements the choice must meet (OPTS-152 stories L and D): structured output (human and JSON), per-file,
module, crate and application levels, spans, rolling files with size or time, a bounded queue with a
drop policy, redaction, and a crash report from a panic hook. The template's rules add that a dependency
must be justified because the standard library cannot do the job reasonably.

## Options

### Logging (`opts-logging`)

1. **Keep `tracing`, `tracing-subscriber`, `tracing-appender`** (current OPTS stack; the template's DEC-002 stack).
   0 new crates. Spans and per-event filters. Time rolling and retention are available; size rolling is not (the template's GAP-001 has the same gap). Redaction and size rolling would be written in the crate.
2. **`flexi_logger` 0.32.0** as the front end. About 4 to 7 new crates (estimate from crates.io dependency lists; jiff and its helpers). Size and time rolling built in. No spans and no tracing ecosystem. This reverses D2.
3. **`log` with `env_logger` or `log4rs`.** No spans, no structured fields and no per-event filter hook. The template's DEC-002 rejected this.
4. **`slog`.** Rejected: less momentum than tracing (DEC-002).

### Debugging (`opts-debugging`)

1. **std only**: `std::panic::set_hook` and `std::backtrace::Backtrace`. 0 new crates. Already used by `opts-logging`'s panic hook. The template's DEC-004 chose this.
2. **`color-backtrace` 0.7.4** (MIT OR Apache-2.0, MSRV 1.81). Coloured traces. About 2 to 8 new crates, depending on features (not verified). Termcolor's licence needs a check against `deny.toml`.
3. **`color-eyre`.** Changes the error model. Not recommended.
4. **`human-panic` 2.0.8.** Builds an end-user dialog; the wrong kind of tool for a developer toolkit.

### CLI (`opts-cli`)

1. **`clap` 4 derive (already locked at 4.6.7) plus `clap_complete` 4.6.12.** 1 new crate (`clap_complete`; its only required dependency is `clap`). Generated completions and help from one definition. The template's DEC-003 chose this.
2. **`lexopt`, `pico-args` or `argh`.** Completions and help written by hand. Rejected by DEC-003.

`--format json` uses `serde_json`, already in the lock (0 new). Exit codes use `std::process::ExitCode`, already in use (0 new).

## Decision (accepted 2026-12-09)

- **`opts-logging`:** option 1. Keep the tracing stack. Add 0 crates. Implement size-based rotation and field-name redaction in the crate, following the template's DEC-007 and DEC-008 approach.
- **`opts-debugging`:** option 1. Use std only. Add 0 crates.
- **`opts-cli`:** option 1. Add `clap_complete` 4.6.12 (1 new crate). Keep `clap` at the locked version.
- Total new crates: 1. The `rustyline` upgrade (14.0.0 to 19.0.0) is a separate item, not part of D4.

## Consequences

- Recommended choices add 1 crate to `Cargo.lock`. Logging and debugging stay on their existing dependencies.
- `opts-logging` keeps its `tracing` version pin; tracing-subscriber must stay at 0.3.20 or later for RUSTSEC-2025-0055.
- Size rolling and redaction are code OPTS owns. Their tests carry the cost. The template has the same gap (GAP-001, GAP-007), so OPTS would be no worse than the template.
- Choosing flexi_logger would add about 4 to 7 crates, drop spans and reopen D2.
- Choosing color-backtrace would add 2 to 8 crates and needs a licence check for termcolor.
- The file limit is 150 code lines (`scripts/structure_audit.py`, standards 3.7), not raw lines. The largest `opts-logging` files (`stream_trace.rs` 130 code lines, `config.rs` 124, `layer/console.rs` 135) are under it, so this record requires no split. New code in these files (size rolling, redaction) may still force one; the structure audit will say so.
- OPTS-152 story E0 closes with this record. The board item (M-0182) and the milestone status are updated on the same branch (CLAUDE.md section 6).

## Owner decisions (2026-12-09)

1. Logging: option 1, keep tracing. Accepted.
2. Logging: size-based rolling and field-name redaction are written in-crate. Accepted.
3. Debugging: std only. `color-backtrace` not added. Accepted.
4. CLI: `clap_complete` 4.6.12 added. Accepted.
5. The `rustyline` upgrade to 19.0.0 stays a separate item, not part of D4.
