---
id: OPTS-192
type: story
title: "opts-cli command groups, `--dry-run` and shell completions"
status: done
resolution: completed
priority: high
severity: null
milestone: M-0182
epic: OPTS-152
blocked_by: []
relates_to: []
commits: [a63a5730c]
labels: []
created: 2026-12-13
updated: 2026-12-30
---

# OPTS-192: opts-cli command groups, `--dry-run` and shell completions

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0182](../../../src/roadmap/phase-19/M-0182.md) (phase 19, Template Alignment) |
| **Status** | done (`a63a5730c`, on `master`): `app` (`paths`, `status`), `version`, `completions`, `config`, `log`, `debug` (`crashes`, `dump`, `check`), `--dry-run`, `--format`, exit codes, game-side `debug.dump`/`debug.check` + `with_report_sink` wiring, and integration tests pass. |
| **Parent** | [OPTS-152](../epics/OPTS-152-epic-align-opts-to-template-project.md), Story C |

## Summary

Story C of [OPTS-152](../epics/OPTS-152-epic-align-opts-to-template-project.md) asks for the `opts-cli` command
groups `app`, `debug`, `log`, `config` and `version`, a `--dry-run` flag on every command with side
effects, generated shell completions, and integration tests.

## What is on `master`

- **`app`**: local group with `app paths` and `app status` (`crates/opts-cli/src/app.rs`,
  `tests/app_test.rs`).
- **`version`**: local group (`crates/opts-cli/src/version.rs`, `tests/version_test.rs`).
- **`completions`**: local group generating `bash` and `zsh` scripts from `run::Cli` and `COMMANDS`
  via `clap_complete` (`crates/opts-cli/src/completions.rs`, `tests/completions_test.rs`).
- **`config`**: local group with `config show` (`crates/opts-cli/src/config.rs`,
  `tests/config_test.rs`). Token value is never printed.
- **`log`**: local group with `log tail <file> [lines]` (`crates/opts-cli/src/logs.rs`,
  `tests/log_test.rs`). Live level changes stay on the server method `log.filter`.
- **`debug`**: local group with `debug crashes <dir>`, `debug dump`, and `debug check`
  (`crates/opts-cli/src/debug.rs`, `crates/opts-cli/src/debug/`, `tests/debug_crashes_test.rs`,
  `tests/debug_diagnostics_test.rs`), using `opts-debugging` registries (`introspect`, `health`).
- **`--dry-run`**: global flag (`crates/opts-cli/src/run/dry_run.rs`, `tests/dry_run_test.rs`).
- **`--format human|json` / `--json` alias (D6)** and **exit codes `0..4` (D5)** (`crates/opts-cli/src/exit.rs`).

## Remaining

None. Game-side `opts-debugging` wiring (`debug.dump` / `debug.check` handlers in `crates/opts-bevy/src/control/handlers/debug.rs` and `.with_report_sink(...)` in `crates/opts-game/src/entry.rs:79`) shipped on `master` in `a63a5730c`.

## Acceptance

- [x] `app`, `config`, `log`, `debug`, `version`, and `completions` exist as local groups matching `docs/crates/opts-cli.md`.
- [x] `--dry-run` works on every command without changing state (`tests/dry_run_test.rs`).
- [x] Shell completions are generated for `bash` and `zsh` (`tests/completions_test.rs`).
- [x] Integration tests exist in `crates/opts-cli/tests/` for `app`, `version`, `completions`, `config`, `log`, `debug`, `--dry-run`, and protocol commands.
- [x] No file over 150 code lines and no function over 80 (`scripts/structure_audit.py check`).

## Owner decisions

- D1–D6 are recorded in [OPTS-152](../epics/OPTS-152-epic-align-opts-to-template-project.md).
- `app` (`paths`, `status`) and `opts-debugging` sink injection accepted per [iss152-owner-decisions-2026-12-29.md](../../../dev/research/iss152-owner-decisions-2026-12-29.md).
