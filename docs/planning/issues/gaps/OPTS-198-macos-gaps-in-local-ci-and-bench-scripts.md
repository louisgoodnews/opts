---
id: OPTS-198
type: gap
title: "macOS gaps in the local CI and the benchmark scripts"
status: done
resolution: completed
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [0d849987, 4863f23c]
labels: []
created: 2026-12-23
updated: 2026-12-25
---

# OPTS-198: macOS gaps in the local CI and the benchmark scripts

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none; follow-up of the modular local CI (pull request 32, `66aa8b91`) |
| **Status** | done: 2026-12-23, `0d849987`, merged as `4863f23c` (pull request 33). |
| **Area** | `scripts/ci/` (other-os check), scripts that start the game with `XDG_*` variables |

## Summary

A read-only review on 2026-12-23 looked for places where the scripts fail or mislead on macOS. The local CI itself has no known macOS failure. Two gaps in it and one risk in the older scripts remain. The review read code only; nothing below was seen on a Mac.

1. **`--os` can pass without a check.** `scripts/ci/checks/65-other-os.py` calls `ci.need("rustup", …)`, which skips the module when `rustup` is missing. A Mac with Rust from Homebrew has no `rustup`, so `scripts/local-ci.sh --os windows` reports PASSED and checked nothing for Windows. A system named with `--os` must be checked or the run must fail, as it already does for a target that is not installed.
2. **`--os macos` means Apple Silicon only.** `OS_TARGETS` in `scripts/ci/crosstools.py` holds `aarch64-apple-darwin`. Code for Intel Macs is checked with `--os x86_64-apple-darwin`, but `scripts/ci/README.md` does not say so.
3. **Scripts that use the user's real settings on macOS.** Several scripts start the game with `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `XDG_CACHE_HOME` set to throw-away folders. The game finds its folders with the `directories` crate, which reads these variables on Linux only. On macOS and Windows the game would read and write the user's own settings and caches. Some of the scripts also read `/proc`, which only Linux has.

## Decision

The scripts of item 3 are the owner's Linux tools and are not ported. They stop before they start the game, with a message that names the reason and exit code 2.

## Acceptance

- [x] `65-other-os.py` fails when `--os` names a system and `cargo` or `rustup` is missing; without `--os` (`--all`, `--only other-os`) it still skips. A test in `scripts/test_local_ci.py` covers both and fails on the parent commit.
- [x] `scripts/ci/README.md` says which target `--os macos` checks and how to check Intel Macs.
- [x] Every script that starts the game with `XDG_*` variables stops on a system other than Linux before it creates a folder or starts a program. A test runs each of them with a faked system name, and fails on the parent commit.
- [x] The script headers and `docs/src/architecture/visual-ab.md` say that the scripts need Linux.
- [x] `scripts/local-ci.sh` passes on the final commit: `0d849987`, 13 modules passed, none skipped.

---

*Source: macOS review of the scripts, 2026-12-23.*
