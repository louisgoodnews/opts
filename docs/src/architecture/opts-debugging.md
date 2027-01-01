# opts-debugging

| Metadata | Value |
| :--- | :--- |
| **Layer** | L0 (std-only, zero internal OPTS dependencies, like `opts-logging`) |
| **Kind** | lib, `publish = false` |
| **Status** | Story D, slices 1 and 2: invariant macros and crash reports (OPTS-152, M-0182) |
| **Source** | [`crates/opts-debugging`](../../../crates/opts-debugging/) |

## Purpose

The runtime side of debugging. `opts-debugger` stays the tool that reads frame, timing and trace files
(OPTS-152 decision D3). This crate holds the checks that run inside the simulator and tests.

## Invariant macros

| Macro | Checks | Panic message names |
| :--- | :--- | :--- |
| `invariant!(cond, "msg {args}")` | `cond` is `true` | the condition text, `file:line`, the message |
| `invariant_eq!(a, b, "msg")` | `a == b` | both expressions, both values, `file:line`, the message |
| `invariant_ne!(a, b, "msg")` | `a != b` | both expressions, the shared value, `file:line`, the message |

The message is a `format_args!` string and takes inline captures.

## When a check runs

- Built with `debug_assertions` (the `dev` and `test` profiles): on.
- Built with the `invariants` feature (off by default): on in every build.
- Otherwise: the macro expands to an `if` that is never taken, so the condition and operands are not evaluated.

## Feature flags

| Feature | Default | Effect |
| :--- | :---: | :--- |
| `invariants` | off | Keeps the invariant checks in release builds. |

Turn it on with `--features opts-debugging/invariants`. Do not enable it in a shipped build unless the
cost of the checks is acceptable.

## Crash reports

`opts_debugging::crash::install_panic_hook(dir, context)` sets a panic hook once, early in `main`.
On a panic the hook:

1. writes one plain-text file into `dir`, named `opts-crash-<unix seconds>-<pid>.txt` (a counter is
   added when the name is taken);
2. calls the hook that was installed before, so the usual panic output still appears.

The report holds one `name: value` line per field, in this order: `format` (1), `time (unix seconds)`,
`process id`, `version` (from `CrashContext`, not from this crate), `message`, `location`
(`file:line:column`), `command line` (redacted, see below), then the sections `backtrace:` (from
`Backtrace::force_capture`) and `recent log lines (oldest first):` (from a shared `RecentLines`
buffer that keeps the last 200 lines). Continuation lines are indented by four spaces.

Redaction of the command line: the program is shown by its file name only. A long flag whose name
contains `token`, `key`, `secret`, `password`, `passwd`, `auth`, `credential`, `cookie` or `session`
has its value replaced by `[redacted]` (`--flag=value` and `--flag value` forms).

Writing never panics. If the directory or file cannot be written, one line goes to stderr.

The crash report is not a memory dump and does not write the configuration.

## Not in this slice

Redacted configuration in the report, timing spans, introspection snapshots and health checks (rest of OPTS-152 story D).
