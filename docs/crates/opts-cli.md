# `opts-cli`

| Metadata | Value |
| :--- | :--- |
| **Layer** | L3 · Applications (the protocol module is shared downward) |
| **Role** | Game arguments, control-protocol types, remote-control client |
| **Kind** | Library (`opts_cli`) + binary (`opts-cli`, feature `client`) |
| **Status** | 🟢 Implemented (protocol 1.0) |
| **Last Updated** | 2026-10-10 |

## 🎯 Purpose

`opts-cli` is the command-line surface of OPTS:

1. [`args`](#game-arguments) — `CliArgs`, the argument schema of the game binary (used by `opts-game`).
2. [`protocol`](#protocol-types) — JSON-RPC 2.0 request/response/error types and the error codes of the
   [control protocol](../src/architecture/control-protocol.md). The server in `opts-bevy::control` uses the
   same types, so client and server cannot drift.
3. The **client** (feature `client`, on by default): [`transport`], [`client`], [`commands`], [`output`],
   [`repl`], [`run`] and the binary `opts-cli`.

Game crates depend on `opts-cli` with `default-features = false`, so they do not build the client's
line-editor dependency.

## 🧩 Modules

| Module | Responsibility |
| :--- | :--- |
| `args` | `CliArgs` (clap): map/vehicle/screenshot/log/window flags plus the control and hot-reload flags |
| `protocol` | `Request`, `Response`, `RpcError`, `code::*`, `parse_line`, `PROTOCOL_VERSION`, limits |
| `transport` | blocking TCP, one JSON message per line, 1 MiB line cap |
| `client` | `Client::call`, `Client::batch`; request ids, `auth`, one reconnect after a broken connection |
| `commands` | the table of all 185 methods (`COMMANDS`, each with a `read_only` flag) and `build_params` (command-line words → JSON) |
| `output` | human and JSON rendering of results and errors |
| `repl` | interactive mode (`rustyline`): completion, history, multi-line JSON |
| `run` | argument handling and exit codes of the binary; `run::dry_run` builds the `--dry-run` report |

## Game arguments

`CliArgs` flags relevant to remote control and reload:

| Flag | Default | Meaning |
| :--- | :--- | :--- |
| `--cli-port <PORT>` | off | start the control server (`0` = any free port) |
| `--cli-bind <ADDR>` | `127.0.0.1` | bind address; the token is required on every bind |
| `--cli-token-file <PATH>` | none | file whose first line is the token (or set `OPTS_CLI_TOKEN`); `--cli-token` on argv is refused |
| `--cli-allow-dir <DIR>` | none | extra directory for reads/writes (repeatable) |
| `--no-hot-reload` | off | disable the file watcher |
| `--hot-reload-root <DIR>` | none | extra recursive watch root (repeatable) |
| `--hot-reload-debounce-ms <MS>` | 250 | quiet period before a changed file is reloaded |

The other flags (`--map-path`, `--omsi-path`, `--vehicle-path`, `--autostart`, `--camera`, `--screenshot`,
`--screenshot-delay`, `--recent-map`, `--log-level`, `--log-file`, `--fullscreen`, `--windowed`,
`--window-size`, `--headless`) are unchanged; see `opts-game --help`.

## Protocol types

```rust
use opts_cli::protocol::{parse_line, Incoming, Request, code};
let line = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
assert!(matches!(parse_line(line), Ok(Incoming::Single(_))));
assert_eq!(code::UNAUTHORIZED, 1003);
```

## The `opts-cli` binary

```text
opts-cli [--host H] [--port P] [--token-file F] [--format human|json] [--json] [--quiet] [--dry-run] [--timeout-ms N] <command> [arguments…]
```

* **Commands** are protocol methods (`opts-cli list` prints them with descriptions); `repl`, `batch` and
  `list` are handled locally.
* **`version`** (command group `version`, `src/group.rs` and `src/version.rs`) prints the `opts-cli` crate version,
  the control protocol version and the workspace `rust-version` (MSRV). It reads only its own compile-time
  constants: no connection, no file, exit `0`, also with no server running. Output: `key: value` lines, or
  `{"result": {"opts_cli", "protocol_version", "rust_version"}}` with `--format json`. Because it is answered
  locally, `version` typed as a command never reaches the server; the server's own `version` method (the app
  version of the running game) is still sent by `batch`, e.g. `[{"method": "version"}]` on stdin. A method this build does not know is still sent, with `--name value` /
  `name=value` pairs as parameters (JSON when it parses), so the client works against newer servers.
* **Arguments**: positional values, `--flag value`, `--flag=value`, `name=value`, or `--json '{…}'` for a
  whole parameter object. Booleans accept `true/false/on/off/1/0`; a bare `--flag` means `true`.
* **Output**: `--format human` (default; `key: value` lines, one log line per row) or `--format json`
  (`{"result": …}` or `{"error": {…}}`); `--json` is an alias. `--quiet` prints nothing on success.
  See [exit codes and output formats](opts-cli-exit-codes-and-output.md).
* **Exit codes**: `0` success · `1` failure (server error object) · `2` usage error (bad arguments or input) ·
  `3` connection error · `4` protocol error (reply that is not valid JSON-RPC, id mismatch). Table and
  history: [exit codes and output formats](opts-cli-exit-codes-and-output.md).
* **`--dry-run`** (a global flag, put before the command like `--format`): prints the request the command would
  send and exits `0`, without connecting. Human output is one line, `dry run, not sent: <method> <params>
  (side effects: yes|no)`; `--format json` prints `{"dry_run": {"method", "params", "side_effects", "sent": false}}`.
  `batch` prints one such entry per command of its stdin array (`{"dry_run": [ … ]}`). `repl` cannot be a dry run
  (exit `2`). `--quiet` prints nothing. The token of `auth` is printed as `"<redacted>"` when a batch entry carries
  one. `version` is a local group and answers as it always does (it sends nothing).
  * **Every** command gets this treatment, read-only ones too: the request is printed and nothing is sent. This is
    the simplest rule that cannot change state; `side_effects` tells a reader which commands would change the app.
  * **Classification.** `CommandSpec::read_only` in `src/commands/table/` is one field per entry, set with the
    builder `.read_only()`; an entry without it counts as having side effects, and so does a method the table
    does not know. The rule: a method is read-only when it changes nothing (no setting, mode, spawned or loaded
    thing, saved file, captured frame, sent input or deleted item); queries, listings, waits and the meta calls
    are read-only. A method whose optional parameter changes state is not: `repair`, `reset`, `redetect`, `refuel`,
    `way`, `dry_run`-less file exports, `reset` of render statistics. Count: **63 read-only, 122 with side effects**
    (of 185 table entries, `version` included among the read-only).
    * Read-only (63): `asset.get asset.list audio.state bus.get_route bus.routes bus.timetables camera.get
      camera.viewpoint.get capabilities capture.record.status commands config.list debug.stats drive.controls
      drive.state entity.get entity.list formation.list formation.validate help hud.state l10n.languages l10n.report
      log.filter log.tail menu.state ping profiles.advice profiles.list profiles.status rail.trains resource.get
      resource.list scene scene.tiles session.saves session.vehicles settings.diff settings.export settings.get
      settings.list sim.get state terrain.height trace.find trace.pick trace.region trace.tile traffic.dump
      traffic.scheduled ui.screen ui.scrollables ui.state ui.tree ui.wait_for vehicle.dynamics vehicle.get
      vehicle.hotspots vehicle.keys vehicle.script_vars version watch.list zones.query`.
    * Doubtful, classed with side effects on purpose: `auth` (sets the connection's authentication), `snapshot` and
      `vehicle.script_textures` and `screenshot` and `report` (write image files), `capture.prune` (deletes; its own
      `dry_run` defaults to true), `hardware.profile` (`redetect`), `render.stats` (`reset`), `vehicle.breakdown`
      (`repair`), `vehicle.fuel` and `vehicle.surface` (set with arguments), `camera.door`, `vehicle.passengers`,
      `rail.switch`, `hud.minimap`, `hud.fullmap`, `render.look`, `trace.set`, `trace.export` (writes a file),
      `camera.viewpoint.export` (writes a file), `vehicle.setvars`, `vehicle.teleport`, `batch`, `shutdown`.
      Moving one to read-only is a one-line change in the table.
  * **Relation to the protocol's `dry_run` parameters.** `capture.prune` (`dry_run`, default `true`) and
    `session.change_map` (`dry_run`, default `false`) answer on the server and still send a request: the server
    decides what a dry run means for them. The CLI flag never sends anything and does not add or change those
    parameters. Use the protocol parameter to ask the server what it would delete; use `--dry-run` to see what
    the CLI would send.
* **Timeouts**: `--timeout-ms` (10 s) applies to connect and read; `sim.step`, `scene.load_map`,
  `scene.unload` and `vehicle.set` automatically allow 120 s.
* **REPL** (`opts-cli repl`): Tab completes method names, `? [command]` shows help, `exit`/Ctrl-D leave,
  unbalanced `{`/`[`/quotes continue on the next line. History: `~/.local/share/opts/cli_history`.

## Library use

```rust,no_run
use opts_cli::client::{Client, ClientConfig};
use serde_json::{json, Value};

let mut c = Client::new(ClientConfig::default());
c.call("scene.load_map", json!({"path": "/path/to/map"}))?;
let state = c.call("state", Value::Null)?;
println!("{}", state["camera_mode"]);
# Ok::<(), opts_cli::client::ClientError>(())
```

## ✅ Testing

* `tests/protocol_test.rs` runs the client against an in-process mock server: calls, error data, refused
  connections, garbage replies, batches, reconnection after a restart, tokens, exit codes.
* `tests/dry_run_test.rs` runs the binary with `--dry-run` for every table entry (`json` and `human`), against a
  listener that never accepts: each exits `0`, prints its method, parses as JSON, and nothing connected. It also
  covers a dry run where nothing listens, the `auth` redaction and `batch` on stdin.
* Unit tests cover protocol parsing, parameter building, output formatting, the dry-run report and REPL helpers.
* The server side is tested in `opts-bevy` (`tests/control.rs`, `tests/hot_reload.rs`) against the real socket.

## 📦 Dependencies

`clap`, `serde`, `serde_json`; with `client`: `rustyline`, `directories`. No async runtime.

## 🔗 Related

[Control Protocol](../src/architecture/control-protocol.md) · [Hot Reload](../src/architecture/hot-reload.md) ·
[ADR-0006](../src/adr/0006-control-protocol.md) · [ADR-0007](../src/adr/0007-hot-reload.md)
