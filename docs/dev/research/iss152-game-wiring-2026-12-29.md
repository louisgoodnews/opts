# OPTS-152: Game-Side Wiring Plan (`opts-game` & `opts-bevy`)

| Metadata | Value |
| :--- | :--- |
| Issue | [OPTS-152](../../planning/issues/epics/OPTS-152-epic-align-opts-to-template-project.md), [OPTS-192](../../planning/issues/stories/OPTS-192-opts-cli-command-groups.md) |
| Date | 2026-12-29 |
| Base | `1d5821c5b` + Story C/D/L working-tree changes |
| Scope | Research & recommended design for `opts-game` panic-hook wiring and `opts-bevy` `debug.dump` / `debug.check` control handlers (no Bevy build run) |
| Status | Implemented and verified in working tree 2026-12-29 (pending commit; `cargo check -p opts-game --bins` and `control::handlers::debug::tests` pass) |

Tags: `[K]` verified in repository code, `[D]` documented rule/decision.

---

## 1. Current State (`[K]` Code Facts)

1. **Dependencies:**
   - Root `Cargo.toml` lists `"crates/opts-debugging"` in `[workspace].members` (line 61), but does **not** yet declare `opts-debugging = { path = "crates/opts-debugging" }` in `[workspace.dependencies]` `[K]`.
   - Neither `crates/opts-game/Cargo.toml` nor `crates/opts-bevy/Cargo.toml` depends on `opts-debugging` yet; both already depend on `opts-logging = { workspace = true }` `[K]`.
2. **Panic hook & startup (`opts-game`):**
   - `crates/opts-game/src/entry.rs:31` calls `opts_logging::init(config)`, which internally calls `opts_logging::panic::install_panic_hook(dir)` (`crates/opts-logging/src/panic.rs:19`) to append to `<log_dir>/panics.log` `[K]`.
   - `opts_logging::panic::install_panic_hook` guards re-entry with `PANIC_HOOK_INSTALLED` and delegates to `prev_hook(panic_info)` `[K]`.
   - `opts_game::entry::run()` exits via `libc::_exit(0)` after `drop(_guard)` (`entry.rs:36-57`) `[K]`.
   - `opts_logging::recent_logs(...)` is already used by `opts-game/src/control_drive/state/snapshot.rs:53` and `opts-game/src/pause/stats.rs:64` `[K]`.
3. **Control handlers (`opts-bevy` & `opts-cli`):**
   - `crates/opts-bevy/src/control/handlers/mod.rs` calls `register_all(registry)` for 10 modules (`meta`, `query`, `input`, `sim`, `scene`, `output`, `reload`, `batch`, `zones`, `capture`) `[K]`.
   - There is **no** `debug.rs` handler module in `crates/opts-bevy/src/control/handlers/` yet (`debug.wireframe`, `debug.normals`, and `debug.stats` exist in `crates/opts-cli/src/commands/table/reload_and_debug.rs:58-69`, not in `opts-bevy/src/control/handlers/`) `[K]`.

---

## 2. Recommended Design

### Part A — Add `opts-debugging` to `[workspace.dependencies]`
Add `opts-debugging = { path = "crates/opts-debugging" }` in root `Cargo.toml`, then reference `opts-debugging = { workspace = true }` in `crates/opts-bevy/Cargo.toml` and `crates/opts-game/Cargo.toml`.

- Keeps `opts-debugging` **std-only** (Decision `0058` / D4) and **L0** (`CLAUDE.md` §9).
- Zero new external crates are pulled into the workspace.
- *Cost note:* touching root `Cargo.toml` triggers a workspace-wide gate run under `scripts/local_ci.py --changed --strict` (`CLAUDE.md` §4), so batch Part A with Part B or Part C in one focused commit.

### Part B — Panic Hook Wiring in `crates/opts-game/src/entry.rs`
Call `opts_debugging::crash::install_panic_hook(&crash_dir, ctx)` **right after** `let _guard = opts_logging::init(config).ok();`:

1. **Hook chaining order:** Because `opts_logging::init` runs first, `opts_debugging`'s hook becomes the outer hook and calls `prev_hook` (which is `opts-logging`'s `panics.log` writer → standard stderr hook). Both `opts-crash-<ts>-<pid>.txt` **and** `panics.log` are written on every panic.
2. **Crash directory:** Use `config.files.directory.join("../crashes")` or the platform `ProjectDirs::data_local_dir().join("crashes")` — **align this with `opts_cli::app::app_paths()`** so `opts-cli app paths` and `opts-cli debug crashes <dir>` agree out of the box.
3. **Context contents:**
   - `version`: `env!("CARGO_PKG_VERSION")`.
   - `with_config(&entries)`: key-value pairs from the resolved logging/CLI config (`log_level`, `log_dir`, `trace_scene`, `cli_port`, etc.). `CrashContext::with_config` automatically runs `redact_config` on sensitive keys.
   - `with_recent_lines(lines)`: populate a shared `Arc<Mutex<RecentLines>>` on panic via a small helper (or snapshot from `opts_logging::recent_logs(64, &LogQuery::default())` at panic time only — zero runtime overhead!).
4. **Sink callback & re-entrancy safety:**
   - Pass `.with_report_sink(Arc::new(|summary| tracing::error!(target: "opts_debugging::crash", "{summary}")))`.
   - **Pitfall:** Do not write to `panics.log` again inside the sink, and keep the sink non-blocking/single-line. If the panicking thread happens to hold a `tracing` layer lock, `tracing_subscriber` is normally re-entrant-safe only for non-panicking writers, so avoid complex formatting or locking extra mutexes inside the sink.

### Part C — Remote `debug.dump` and `debug.check` Handlers in `opts-bevy`
1. **Shared Bevy `Resource`:** Add a lightweight `DebugDiagnostics` resource in `crates/opts-bevy/src/control/` (or `crates/opts-bevy/src/debug_diagnostics.rs`) wrapping:
   - `pub snapshots: opts_debugging::introspect::SnapshotRegistry`
   - `pub checks: opts_debugging::health::HealthCheckRegistry`
2. **New handler module `crates/opts-bevy/src/control/handlers/debug.rs`:**
   - `debug.dump` (read-only): reads `DebugDiagnostics::snapshots.collect()` and returns `{ "snapshots": { <name>: { <key>: <value> } } }` (matching the shape `opts-cli debug dump` already outputs).
   - `debug.check` (read-only): runs `DebugDiagnostics::checks.run_all()` and returns `{ "ok": bool, "checks": [{ "name", "status", "reason"? }] }` (matching `opts-cli debug check`).
   - Register in `crates/opts-bevy/src/control/handlers/mod.rs` (`debug::register(registry)`).
3. **Default providers/checks registered by `opts-bevy` / `opts-game`:**
   - Snapshot providers: `build` (version, protocol version, `INVARIANTS_FEATURE`), `window` (resolution, mode, if present), `control` (bind/port, connected state).
   - Health checks: `control_registry_populated`, `log_dir_writable` (or `scene_loaded` reporting pass/warn).
4. **CLI & protocol table sync:**
   - Add `debug.dump` and `debug.check` (both `.read_only().since("1.41")`) to `crates/opts-cli/src/commands/table/reload_and_debug.rs`.
   - Bump `PROTOCOL_VERSION` in `crates/opts-cli/src/protocol.rs` (currently `"1.40.0"` `[K]`).
   - Keep `opts-cli debug dump` and `opts-cli debug check` local by default (no server required), and document using `opts-cli debug.dump` / `opts-cli debug.check` (or an optional `--remote` flag) to query the running game.

---

## 3. Suggested Commit Sequence (2 Small PR-Sized Commits)

1. **`feat(game): install opts-debugging panic hook with sink forwarding (OPTS-152)`**
   - Add `opts-debugging` to root `Cargo.toml` `[workspace.dependencies]` and `crates/opts-game/Cargo.toml`.
   - Wire `install_panic_hook` + `CrashContext` (`with_config`, `with_report_sink`) in `crates/opts-game/src/entry.rs`.
   - Test with a unit test covering the shared `CrashContext` builder (never install a global hook in unit tests).
2. **`feat(bevy,cli): add remote debug.dump and debug.check control handlers (OPTS-152)`**
   - Add `opts-debugging` to `crates/opts-bevy/Cargo.toml`.
   - Add `DebugDiagnostics` resource + `crates/opts-bevy/src/control/handlers/debug.rs`, register in `handlers/mod.rs`.
   - Add `debug.dump` and `debug.check` to `crates/opts-cli/src/commands/table/reload_and_debug.rs` and bump protocol to `1.41.0`.
   - Test via `crates/opts-bevy/tests/control.rs` against the real TCP socket.

---

## 4. Open Pitfalls & Verification Checklist

- **Directory alignment:** Ensure the crash directory written by `opts-game` matches `opts_cli::app::app_paths()["crash_dir"]` (`<data_local_dir>/opts/crashes`).
- **Structure limit (`CLAUDE.md` §9):** Keep `debug.rs` and any `entry.rs` additions ≤ 150 code lines (`scripts/structure_audit.py check`).
- **Build lock (`CLAUDE.md` §4):** Run `opts-bevy` / `opts-game` builds sequentially under `cargo-seq.sh` outside the sandbox, and avoid touching `Cargo.toml` twice so the workspace gate only runs once.
