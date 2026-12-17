# opts-debugging

| Metadata | Value |
| :--- | :--- |
| **Layer** | L0 (std-only, zero internal OPTS dependencies, like `opts-logging`) |
| **Kind** | lib, `publish = false` |
| **Status** | Story D, first slice: invariant macros (ISS-152, M-0182) |
| **Source** | [`crates/opts-debugging`](../../crates/opts-debugging/) |

## Purpose

The runtime side of debugging. `opts-debugger` stays the tool that reads frame, timing and trace files
(ISS-152 decision D3). This crate holds the checks that run inside the simulator and tests.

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

## Not in this slice

Crash reports, timing spans, introspection snapshots and health checks (rest of ISS-152 story D).
