# opts-debugging

Runtime debugging toolkit for OPTS (OPTS-152 story D): invariant macros and crash reports. Std-only, no other OPTS crate, no Bevy.

## What it does

- **Invariant macros** (`opts_debugging::invariant`):
  - `invariant!(cond, "message {args}")` checks a condition.
  - `invariant_eq!(a, b, "message")` and `invariant_ne!(a, b, "message")` compare two values.
  - In a debug build a failed check panics with the failed condition text, the message and `file:line`.
    For the comparisons the panic also prints both values.
  - In a release build the checks compile to an `if` that is never taken: the condition and the
    operands are not evaluated.

- **Crash reports** (`opts_debugging::crash`):
  - `install_panic_hook(dir, CrashContext::new(version))` writes a report file on every panic, then
    calls the previous hook.
  - The file is `dir/opts-crash-<unix seconds>-<pid>.txt`. It holds the panic message, the
    `file:line:column` of the panic, a backtrace, the crate version, the command line, and the last
    lines of a `RecentLines` buffer that the caller fills (200 lines kept).
  - The report format is described in the crate page (`docs/src/architecture/opts-debugging.md`).

## How to use

```toml
[dependencies]
opts-debugging = { path = "../opts-debugging" }
```

```rust
use opts_debugging::{invariant, invariant_eq};

invariant!(lanes > 0, "a road has at least one lane, got {lanes}");
invariant_eq!(sum, expected, "the lane lengths add up");
```

### Crash reports

```rust
use std::sync::{Arc, Mutex};
use opts_debugging::crash::{install_panic_hook, CrashContext, RecentLines};

let lines = Arc::new(Mutex::new(RecentLines::new()));
install_panic_hook(
    std::path::Path::new("crash-reports"),
    CrashContext::new(env!("CARGO_PKG_VERSION")).with_recent_lines(lines.clone()),
);
lines.lock().unwrap().push("loaded map town");
```

Install the hook once, early in `main`. Each report file has one `name: value` line per field.
Fields are `format`, `time (unix seconds)`, `process id`, `version`, `message`, `location`,
`command line`, and the sections `backtrace:` and `recent log lines (oldest first):`. Lines
indented by four spaces continue the field above them.

**Where:** the directory passed to `install_panic_hook`. The caller chooses it; the crate never
writes into the home directory on its own. If the directory cannot be created or the file cannot be
written, the hook prints one line to stderr and does not panic.

**Redaction of the command line:** the program is shown by its file name only. For a long flag whose
name contains `token`, `key`, `secret`, `password`, `passwd`, `auth`, `credential`, `cookie` or
`session`, the value is replaced by `[redacted]`. This covers `--flag=value` and `--flag value`.
Other arguments are written as they were passed.

**What is not written:** no memory dump and no configuration file contents. Secrets are not
removed from the panic message, from the backtrace, or from the recent log lines; a caller that logs
secrets must not push them into `RecentLines`. Paths in the backtrace and in the `location` field are
the paths the compiler recorded.

### The `invariants` feature

The feature is off by default. Enable it to keep the checks in every build, release included:

```sh
cargo build --release --features opts-debugging/invariants
```

The feature is read from this crate's own build. The checks in a crate that uses the macros
are on when that crate is built with `debug_assertions`, or when `opts-debugging` is built with
the feature.

## What it does not do

- It does not catch a failed check in a release build unless the feature is on. A disabled check
  costs nothing, so it does not report anything either.
- It does not log the report through `opts-logging`, and it does not write the redacted configuration
  yet. It is not a logger or a timing tool; timing is planned for the rest of story D.
- It does not read frame, timing or trace files. Those are in `opts-debugger`.
- It does not add a `Debug` or `PartialEq` bound to your types; `invariant_eq!` and `invariant_ne!`
  require both on the operands.

## Tests

The invariant tests are in `src/invariant.rs`; the ring buffer test is in `src/crash/recent.rs`;
the crash report tests are in `tests/crash_report.rs` and install no global hook.

The active invariant tests run in debug builds and in builds with the
feature (`cargo test -p opts-debugging`). The disabled-path test runs only in a release build
without the feature: `cargo test --release -p opts-debugging`.

See [the crate page](../../docs/src/architecture/opts-debugging.md) for the layer and the rules.
