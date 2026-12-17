# opts-cli

Command-line pieces of OPTS:

* the arguments of the game binary (`CliArgs`, shared with `opts-game`),
* the JSON-RPC types of the **control protocol**, and
* the **`opts-cli` client** that drives a running game from a terminal, a script or an AI agent.

## Start the game with the control server

The server is off unless you ask for it, and listens on loopback only:

```text
OPTS_CLI_TOKEN=<token of 32+ characters> cargo run --release -p opts-game -- --map-path "/path/to/OMSI 2/maps/BRT Berlin" --autostart --cli-port 44201
```

The token is required on every bind, loopback included. It comes from `OPTS_CLI_TOKEN` or from `--cli-token-file <PATH>`;
it is never a command-line argument (`--cli-token` and `opts-cli --token` are refused).
`--cli-port 0` picks a free port and logs it (`control server listening addr=…`). Other flags:
`--cli-bind <ADDR>` (non-loopback), `--cli-allow-dir <DIR>` (extra directory for
reads and writes), `--no-hot-reload`, `--hot-reload-root <DIR>`, `--hot-reload-debounce-ms <MS>`.

## A quick tour

```text
opts-cli ping
opts-cli state                         # app state, camera mode, fps, map, vehicle
opts-cli scene                         # tiles, entity and asset counts, loader statistics
opts-cli camera.set_mode free          # ego | cockpit | external | pax | free  (or 1-5)
opts-cli camera.teleport 3910 3580 5 --yaw 90 --pitch -10
opts-cli render.look                   # read the colour look (vivid | natural | bevy)
opts-cli render.look natural           # switch it live (also saved in the settings)
opts-cli input.key W --duration 2000   # press W for two seconds
opts-cli sim.pause && opts-cli sim.step 60
opts-cli screenshot                    # PNG + metadata sidecar in the captures directory
opts-cli screenshot --name run1/jam.png --format jpeg --quality 80
opts-cli capture burst 30 100          # 30 PNG frames, 100 ms apart, with manifest.json
opts-cli capture record start --duration-ms 10000   # AV1 .ivf, off unless started (CLI default 30 s)
opts-cli capture record status --id <recording-id>
opts-cli capture record stop --id <recording-id>
opts-cli report "the junction has no road surface"
opts-cli log.filter --level warn --n 10
opts-cli reload.asset "/path/to/object.sco"
opts-cli scene.load_map "/path/to/OMSI 2/maps/X10 Berlin"
echo '[{"method":"sim.pause"},{"method":"state"}]' | opts-cli batch
opts-cli repl                          # interactive, Tab completion, history
opts-cli list                          # every command with a one-line description
```

Commands with dots may be written with spaces (`opts-cli trace set full` is `trace.set`).

Global flags go before the command: `--host`, `--port` (default 44201), `--token`, `--format human|json`
(`--json` is an alias), `--quiet`, `--timeout-ms`. Exit codes: 0 success, 1 failure, 2 usage error,
3 no connection, 4 protocol error. Details: [exit codes and output formats](../../docs/crates/opts-cli-exit-codes-and-output.md).

## Examples (as code)

`crates/opts-cli/examples/` — `drive_and_screenshot`, `reload_iterate`, `scene_probe`. Run with
`cargo run -p opts-cli --example scene_probe` (set `OPTS_CLI_PORT` / `OPTS_CLI_TOKEN` if needed).

## More

* Protocol specification: [`docs/src/architecture/control-protocol.md`](../../docs/src/architecture/control-protocol.md)
* Hot reload: [`docs/src/architecture/hot-reload.md`](../../docs/src/architecture/hot-reload.md)
* Crate manual: [`docs/crates/opts-cli.md`](../../docs/crates/opts-cli.md)
