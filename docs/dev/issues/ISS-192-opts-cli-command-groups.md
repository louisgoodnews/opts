# ISS-192: opts-cli command groups, `--dry-run` and shell completions are missing

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0182](../../src/roadmap/phase-19/M-0182.md) (phase 19, Template Alignment) |
| **Status** | in progress 2026-12-14 on `agent/iss152` (items 2 and 3: `--dry-run` and shell completions). Opened 2026-12-13. Found by the roadmap audit of unchecked lines (ROADMAP.md, opts-cli command groups). Shell completions are in progress on `agent/iss152-story-c` (not merged). |
| **Parent** | [ISS-152](ISS-152-epic-align-opts-to-template-project.md), Story C |

## Summary

Story C of ISS-152 asks for the `opts-cli` command groups `app`, `debug`, `log`, `config` and `version`, a `--dry-run` flag on every command with side effects, and generated shell completions. On master only `version` exists as a local group. The rest is missing, and the milestone's roadmap line is therefore open.

## What master has (checked 2026-12-13)

- Group `version`: present (`crates/opts-cli/src/group.rs`, `version.rs`).
- `--format human|json`, with `--json` as an alias: present (`crates/opts-cli/src/run/tests.rs:44-62` covers it).
- Exit codes: present (`crates/opts-cli/src/exit.rs`).
- REPL Tab completion of method names: present (`crates/opts-cli/src/repl.rs:37`). This is not a generated shell completion.

## What is missing

1. Command groups `app`, `debug`, `log` and `config` as local groups. `group.rs` says only `version` exists so far. `debug` appears only as a protocol method group, not a CLI group.
2. `--dry-run` as a CLI flag. The name exists only as a protocol parameter (`crates/opts-cli/src/commands/table/output_and_capture.rs:46`, `vehicle_and_spawn.rs:50`).
3. Generated shell completions from the command definitions. Work on this is on `agent/iss152-story-c` (`clap_complete` added there, not merged).
4. An integration test per command in `crates/opts-cli/tests/`.

## Dependencies

- `debug` drives `opts-debugging` (ISS-152 Story D). Story D is partly done on `agent/iss152-debugging`, merged.
- `log` needs the owner decision on the redaction rule (ISS-152 decision A) and on merging `agent/iss152-logging-redaction` (decision B).
- The `app` group maps the existing control-protocol commands. Decision D1 in ISS-152 decides whether it is `app` or `control`.

## Acceptance

- Each of `app`, `debug`, `log`, `config` exists as a local group, with the command list in `docs/crates/opts-cli.md` matched.
- `--dry-run` works on every command with side effects and does not change state. There is a test for each.
- Shell completions are generated for bash and zsh, with a test.
- Each command has an integration test in `crates/opts-cli/tests/`.
- No file over 150 code lines and no function over 80 (`scripts/structure_audit.py check`).

## Owner decisions

None yet. The `log` group waits for ISS-152 decisions A and B. The `app` versus `control` naming waits for D1.
