# opts-cli: exit codes and output formats

This page is the one reference for the exit codes and the output format of the `opts-cli` binary. The
codes are defined in `crates/opts-cli/src/exit.rs`; change that file and this page together. They follow
the standard-crates rule of the project template (`0` success, `1` failure, `2` usage error, and further
codes listed here).

## Exit codes

| Code | Constant | Meaning | Typical cause |
| :---: | :--- | :--- | :--- |
| `0` | `SUCCESS` | The command succeeded. | A result was printed (or nothing, with `--quiet`). |
| `1` | `FAILURE` | The command ran and failed. | The server answered with an error object; `watch` (not in protocol 1.0); a batch with a failed entry; the line editor could not start. |
| `2` | `USAGE` | The command line or its input is wrong. | No command given; a missing or unknown argument; an auth argument (`--token`) used; batch input that is not a JSON array of `{"method": …}` objects or that is not JSON; any argument error reported by `clap` (unknown flag, bad `--format` value). |
| `3` | `CONNECTION` | No connection to the control server could be made or kept. | Nothing listens on `--host`/`--port`; the connection dropped; the read timed out. |
| `4` | `PROTOCOL` | The server's reply was not valid protocol. | Not JSON-RPC, or a response id that does not match the request. |

Exit codes are the same for every command, in human and JSON output. Scripts may rely on them.

The local command `version` (see [the client page](opts-cli.md)) never connects: it exits `0` with or without a
server running.

Changed in OPTS-152 (2026-12): connection errors were `2` and protocol errors `3`; usage errors were `1`.
Scripts that tested `== 2` for "cannot connect" must test `== 3`, and `== 3` for protocol errors `== 4`.

## Output format

Choose the output with `--format`:

| Flag | Output |
| :--- | :--- |
| `--format human` (default) | Readable text: `key: value` lines, one log line per row. |
| `--format json` | One JSON document per result: `{"result": …}` on success, `{"error": {…}}` on failure, on stderr for failures. |
| `--quiet` / `-q` | Nothing on success; errors still go to stderr. Combines with `--format human`. |

`--json` is an alias for `--format json` and is kept for existing scripts and examples. `--format` and
`--json` cannot be given together, even when they agree; pick one.

Global flags go before the command:

```text
opts-cli --format json state
opts-cli --json state                 # the same
opts-cli --format human --quiet sim.pause
```

A `--json` that follows the command is not the output flag: it is the object form of the arguments
(`entity.spawn --json '{"asset": "a.sco"}'`), and it is read as a command argument.

## Changes and aliases

| Before OPTS-152 | Now | Note |
| :--- | :--- | :--- |
| `--json` | `--json` (alias of `--format json`) | Kept. |
| (none) | `--format human` / `--format json` | New. |
| exit `1` for usage errors | exit `2` | Changed. |
| exit `2` connection | exit `3` | Changed. |
| exit `3` protocol | exit `4` | Changed. |

## See also

- [opts-cli](opts-cli.md): the commands, arguments and the REPL.
- `crates/opts-cli/README.md`: the short form for the command line.
