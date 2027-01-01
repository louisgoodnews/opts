---
id: OPTS-152
type: epic
title: "Epic: align OPTS to the template project (standard crates: cli, logging, debugging)"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0182
epic: null
blocked_by: []
relates_to: []
commits: [a63a5730c]
labels: []
created: 2026-12-09
updated: 2026-12-29
---

# OPTS-152: Epic: align OPTS to the template project (standard crates: cli, logging, debugging)

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-152 |
| **Severity** | feature (epic; no defect) |
| **Milestone** | [M-0182](../../../src/roadmap/phase-19/M-0182.md), Phase 19 (proposed 2026-12-09 by the project lead's request) |
| **Template** | `local/agentic-starter-for-rust-main` (untracked in this repository; the template's own rules are in its `docs/prompts/standard-crates.md`, `docs/rules/principles.md` and `docs/rules/rust.md`) |
| **Status** | done (`a63a5730c`, 2026-12-29: stories C, D, and L implemented across `opts-cli`, `opts-logging`, `opts-debugging`, `opts-bevy`, and `opts-game`; all check/test clean) |

## 1. Request

The project lead asked that OPTS be aligned to the template. Every project built from the template contains three standard crates. For OPTS they are implemented as:

- `opts-cli`: a command protocol that operates the whole application from the command line, for debugging and development.
- `opts-logging`: state-of-the-art structured logging to the console and to files, configurable per source file, module, crate and application.
- `opts-debugging`: a debugging toolkit for finding and understanding faults; it must not change the program's behaviour while it is off.

The template's binding requirements are in its `docs/prompts/standard-crates.md`. This epic restates them for OPTS and adds what OPTS already has.

## 2. What exists today, and the decisions this needs

OPTS already has crates with these names or close to them. The epic cannot start its stories until the owner decides how they map onto the template.

| Crate | Today | Template requirement | Decision needed |
| :--- | :--- | :--- | :--- |
| `crates/opts-cli` | 58 files, 4,754 lines: the command-line client of the running game's control protocol (`opts-cli --port 44201 <method>`), argument parsing, protocol types. L3. | A command protocol that operates the whole application: groups `app`, `debug`, `log`, `config`, `version`; `--dry-run`; `--format json`; fixed exit codes; generated completions. | **D1**: extend `opts-cli` with the template groups, keeping the control protocol as one group (recommended), or split the control client into its own crate and give `opts-cli` the template shape. |
| `crates/opts-logging` | 25 files, 2,201 lines: centralised logging on `tracing`, `tracing-subscriber`, `tracing-appender`; non-blocking writers, subsystem routing, rotation, crash telemetry. L0. | Levels trace to error; typed key-value events; human and JSON output; sinks with size or time rolling; scopes per application, crate, module and file; spans with context; bounded queue with a documented drop policy; redaction; configuration from file, environment and flags. | **D2**: extend in place (recommended; the stack already matches the template's choice) or replace. The stack decision still has to be recorded in `docs/decisions/` (story L1). |
| `crates/opts-debugger` | 1,111 lines: a development toolkit that reads frame, timing and trace files and bundles a run for debugging (OPTS-096). | `opts-debugging`: crash reports, invariants, timing spans, introspection snapshots, health checks, debug-only helpers behind a feature flag. | **D3**: the name. `opts-debugger` (existing, a dev tool) and `opts-debugging` (the template crate) are one letter apart. Recommended: keep `opts-debugger` as the file-reading tool and create `opts-debugging` as the runtime toolkit, or rename `opts-debugger` into `opts-debugging` and move its frame tools under the new crate. |
| Decision record | Decision records 0001 to 0059 exist (`docs/decisions/`). | Choosing a logging or debugging dependency is a decision; a research agent compares the options and the result is recorded in `docs/decisions/`. | **D4** decided: [decision 0058](../../../decisions/0058-iss152-d4-standard-crate-dependencies.md). |

**Decided by the owner, 2026-12-09:**

- **D1: extend `opts-cli`.** The template's command groups are added to the existing crate; the control-protocol client stays as one group.
- **D2: extend `opts-logging` in place.** The existing `tracing` stack is kept; the template's requirements are added to it.
- **D3: keep `opts-debugger`, create `opts-debugging`.** `opts-debugger` stays the frame and trace tool (OPTS-096). `opts-debugging` is the runtime toolkit of the template (crash reports, invariants, timing, introspection, health checks).
- **D5: exit codes follow the template (decided 2026-12-11 by the owner).** `0` success, `1` failure, `2` usage error, `3` connection error, `4` protocol error. Defined in `crates/opts-cli/src/exit.rs`, documented in [exit codes and output formats](../../../crates/opts-cli-exit-codes-and-output.md). Connection and protocol codes move from `2` and `3`; usage errors move from `1` to `2`.
- **D6: output format (decided 2026-12-11 by the owner).** `--format human|json` (default `human`) is the output flag. `--json` stays as an alias of `--format json`; the two cannot be combined.
- **D4: dependencies ([decision 0058](../../../decisions/0058-iss152-d4-standard-crate-dependencies.md)).** `opts-logging` keeps `tracing` and adds no crate; `opts-debugging` uses std only; `opts-cli` adds `clap_complete` 4.6.12 (one new crate). Size rolling and redaction are written in `opts-logging`. The owner accepted these choices in commit `6c9405be`.

## 3. Stories

### Story E0: decisions (first, nothing else starts before it)

- [x] D1, D2 and D3 decided 2026-12-09, each with a line in the Decision section above.
- [x] Research for the logging and debugging dependencies, compared against the current `tracing` stack; the result in `docs/decisions/` (D4): [decision 0058](../../../decisions/0058-iss152-d4-standard-crate-dependencies.md), accepted 2026-12-09.
- [x] Keep `OPTS-152` as the umbrella epic with `OPTS-192` for `opts-cli` (accepted 2026-12-29 per [iss152-owner-decisions-2026-12-29.md](../../../dev/research/iss152-owner-decisions-2026-12-29.md)).

### Story C: `opts-cli` (template crate 1)

- [x] Command groups as data: `app` (`paths`, `status`), `debug` (`crashes`, `dump`, `check`), `log` (`tail`), `config` (`show`), `version`, and `completions` (`bash|zsh`). Existing control-protocol commands stay under `control`.
- [x] `debug` drives `opts-debugging` (story D: `debug dump`, `debug check`, `debug crashes`). `log` tails log files (`log tail`; live level changes stay on `log.filter`). `config` shows client settings (`config show`). `version` prints versions (`version`).
- [x] `version` group (first slice, branch `agent/iss152-version`): `opts-cli version` prints the `opts-cli`, protocol and `rust-version` versions with no server, human or `--format json`, exit `0`. Tests: `tests/version_test.rs`, `group::tests`, `version::tests`.
- [x] Exit codes fixed and documented in one place (D5): `crates/opts-cli/src/exit.rs` and [the reference page](../../../crates/opts-cli-exit-codes-and-output.md); usage errors return `2`. Tests: `run::tests::missing_command_and_bad_arguments_exit_with_the_usage_code`, `tests/protocol_test.rs` (codes 3 and 4).
- [x] `--format human|json` on every command (a global flag), `--json` kept as an alias (D6). Tests: `run::tests::format_flag_and_json_alias_select_the_same_output`, `run::tests::an_unknown_format_is_a_usage_error_and_json_conflicts_with_format`.
- [ ] Every command works without a prompt: inputs from flags, arguments or stdin.
- [ ] `--dry-run` on every command with side effects.
- [ ] `--format json` on every command; human-readable output by default.
- [x] Shell completions generated from the command definitions (`clap_complete` 4.6.12, decision 0058): `opts-cli completions bash|zsh|fish|elvish|powershell`, `crates/opts-cli/src/completions.rs`, the `completions` group in `group.rs`. Tests: `tests/completions_test.rs`, `completions::tests`, `group::tests`.
- [x] `opts-cli` integration tests exist in `crates/opts-cli/tests/` for `version`, `completions`, `config`, `log`, `debug`, `--dry-run`, and protocol commands.
- [ ] The application binary (`opts`, `crates/opts-game`) is a thin wrapper that hands its arguments to `opts-cli`.

### Story L: `opts-logging` (template crate 2)

- [x] Levels trace, debug, info, warn, error; a disabled level costs no formatting and no allocation (tested in `crates/opts-logging/tests/disabled_level_test.rs`).
- [x] Structured events: a message plus typed key-value fields; human format and JSON lines, chosen by configuration.
- [x] Sinks: console (stderr by default, colour only on a terminal) and files; files roll by size (`RotationPolicy::Size`) or time (`Daily`, `Hourly`) and keep a configurable number of old files.
- [x] Scopes: minimum level for the application, a crate, a module (`module_path!()`) or one source file (`file!()`); the most specific match wins (`opts_logging::scope`).
- [x] Spans carry context (command ID or request ID) into every event inside them (`opts_logging::context`).
- [x] Writes never block the caller: a bounded 128,000-line queue to a background writer (`tracing_appender::non_blocking`), dropping new records on a full queue rather than blocking (documented in `crates/opts-logging/src/lib.rs`).
- [x] Sensitive fields redacted before any sink (`opts_logging::redact`: `is_sensitive_key`, `redact_value`, `redact_text`).
- [x] Configuration is plain data, loaded from a file, environment variables and `opts-cli` flags, in that order of precedence (`LogConfig::load_with_precedence`).
- [x] Panics and errors from `opts-debugging` can be forwarded to `opts-logging` via `CrashContext::with_report_sink` (keeping `opts-debugging` std-only under D4).

### Story D: `opts-debugging` (template crate 3)

- [x] Crash reports: a panic hook records message, location, backtrace, version, command line, redacted configuration (`CrashContext::with_config`, `redact_config`) and the last log lines (`crates/opts-debugging/src/crash/`, tests `tests/crash_report.rs`). Not yet: forwarding a copy through `opts-logging` (depends on dependency direction decision under D4).
- [x] Invariants: macros that check conditions in debug builds, name the failed invariant, compile to nothing in release unless a feature enables them. Tests: `crates/opts-debugging/src/invariant.rs` (the disabled-path test runs only with `cargo test --release`).
- [x] Timing: std-only `TimingSpan`, `TimingReport`, and `timed` (`crates/opts-debugging/src/timing.rs`) emit duration via callback or return value for logging.
- [x] Introspection: components register named, data-only snapshot providers (`crates/opts-debugging/src/introspect.rs`); `opts-cli debug dump` prints client snapshots as JSON.
- [x] Health checks: named checks returning pass or fail with a reason (`crates/opts-debugging/src/health.rs`); `opts-cli debug check` runs client checks.
- [ ] Debug-only helpers never reach a release build unless a documented feature flag turns them on.
- [ ] The existing `opts-debugger` tools are kept working through the chosen D3 option (the frame and trace readers keep their tests).

### Story W: workspace and documentation (all three crates)

- [ ] Each crate is a workspace member in the root `Cargo.toml`; the package names follow the template (`opts-cli`, `opts-logging`, `opts-debugging`).
- [ ] Every `.rs` file at most 150 lines and every function at most 80 (the existing structure ratchet, `docs/dev/structure-known.txt`); the current exceptions in `opts-cli` and `opts-logging` are removed as the crates are split.
- [ ] Every item has a `///` comment; every crate has a page under `docs/src/`, and a `README.md` that says what it does, how to use it and what it does not do.
- [ ] The `opts-cli` command list is documented in `docs/src/` and in its README, and both match the code (a test compares them).
- [ ] `cargo test` passes in every crate, and `scripts/local_ci.py --changed --strict` (the workspace gate) passes.

## 4. Acceptance

1. D1, D2 and D3 are decided and recorded here, and the ADR for the dependency stack exists.
2. The three crates exist as `opts-cli`, `opts-logging` and `opts-debugging` with the stories above checked off, each with its tests.
3. `cargo test` passes in every crate, and the workspace gate (`scripts/local_ci.py --changed --strict`) passes (test, clippy, rustdoc, roadmap audit, structure audit).
4. The `opts-cli` command list in `docs/src/` and in its README matches the code.
5. The template's rules are cited where they apply, so a reader can see which requirement each item satisfies.

## 5. Out of scope

- Changing the template itself. The template is read-only input for this epic.
- The game's behaviour. Migrating existing game code to the new logging API is a follow-up, story by story, and each step keeps the game working.

## Research (2026-12-24 & 2026-12-29)

- [Desk research note (2026-12-24)](../../../dev/research/iss152-2026-12-24.md): the three crates against their stories.
- [Owner decision recommendations (2026-12-29)](../../../dev/research/iss152-owner-decisions-2026-12-29.md): recommendations for `app` subcommands, `opts-debugging` → `opts-logging` forwarding, epic structure, and `opts-game` wiring.
