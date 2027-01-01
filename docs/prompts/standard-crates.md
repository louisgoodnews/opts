# Standard crates

Every project built with these rules starts with three standard crates. Paste the prompt below to
have them created. The binding rule is in [rust.md](../rules/rust.md#dependencies) (standard crates). OPTS has
them already as `opts-cli`, `opts-logging` and `opts-debugging` ([OPTS-152](../planning/issues/epics/OPTS-152-epic-align-opts-to-template-project.md)),
so this prompt is a reference for a new project or a new standard crate.

## Prompt

```text
Every project you develop must contain three standard crates, created under crates/:

  crates/opts-cli/
  crates/opts-debugging/
  crates/opts-logging/

Create them before any feature work, and wire them into the root Cargo.toml as workspace members.
Each one is its own package, named opts-cli, opts-debugging and opts-logging. Each
follows docs/rules/principles.md and docs/rules/rust.md, and each item in it has the inline and
docs/src/ documentation the rules require. Tests sit next to the code: integration tests of a crate
go in crates/<crate>/tests/*.rs.

Each crate is tracked as planning items first (an epic per crate, with stories in docs/planning/issues/),
so the work is tracked like everything else.

Choosing a logging or debugging dependency is a decision. Deploy a research agent to compare the
options, then record the decision in docs/decisions/ as the rules require.

1. cli

The cli crate is a command protocol that operates the whole application from the command line,
for debugging and development. Anything the application can do, a command can do.

- Commands are data: one enum per command group. Dispatch from the enum to plain functions.
- Command groups at least: `app` (run and operate the application), `debug` (drive the debugging
  crate), `log` (show and change log levels, tail log files), `config` (show and validate
  configuration), `version`.
- Every command works without a prompt. Inputs come from flags, arguments or stdin.
- Commands with side effects accept `--dry-run`.
- Output is human-readable by default, and `--format json` gives machine-readable output on every command.
- Exit codes are fixed and documented in one place: 0 success, 1 failure, 2 usage error, and any
  further codes the docs list.
- Shell completions are generated from the command definitions, not written by hand.
- Each command has an integration test in the crate's tests/ directory.
- The application's binary is a thin wrapper that hands its arguments to the cli crate.

2. logging

The logging crate is state-of-the-art structured logging, to the console and to files, configurable
per source file, module, crate and application.

- Levels: trace, debug, info, warn, error. A disabled level costs no formatting or allocation.
- Structured events: a message plus typed key-value fields. Output in a human format and in
  JSON lines, selected by configuration.
- Sinks: the console (stderr by default, colour only on a terminal) and files. Files roll by size
  or by time, and keep a configurable number of old files.
- Scopes: the minimum level and the sinks can be set for the whole application, for a crate, for a
  module, or for one source file. The most specific scope that matches wins. Scopes match on
  module_path!() and file!().
- Context: spans carry context such as a command ID or a request ID into every event inside them.
- Writes never block the caller. Events go through a bounded queue to a background writer. The
  documented drop policy says what happens when the queue is full.
- Sensitive fields are redacted before they reach any sink.
- Configuration is plain data. It loads from a file, from environment variables, and from the
  cli crate's flags, in that order of precedence.
- Panics and errors from the debugging crate are logged through this crate.

3. debugging

The debugging crate is a professional debugging toolkit. It is for finding and understanding
faults, and it must not change the program's behaviour while it is off.

- Crash reports: a panic hook records the message, the location, a backtrace, the version, the
  command line, the redacted configuration and the last log lines. It writes a crash report file
  and logs the same content.
- Invariants: macros that check conditions in debug builds, name the failed invariant, and compile
  to nothing in release builds unless a feature enables them.
- Timing: spans that record how long a named operation took, and emit that as a log event.
- Introspection: components register named, data-only snapshot providers. `cli debug dump` prints
  every snapshot as JSON.
- Health checks: named checks that return pass or fail with a reason. `cli debug check` runs them all.
- Debug-only helpers never reach a release build unless a feature flag turns them on, and the
  feature is documented.

Acceptance for the three crates:

- The crate's tests pass, and `python3 scripts/local_ci.py --changed --strict` passes for the changed crates.
- Every .rs file is at most 150 lines, and every item has a `///` comment and a page under docs/src/.
- Each crate has a README that says what it does, how to use it, and what it does not do.
- The cli crate's command list is documented in docs/src/ and in the README, and both match the code.
```
