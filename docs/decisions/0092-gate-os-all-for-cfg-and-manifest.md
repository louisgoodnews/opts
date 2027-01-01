# 0092: A cfg line that names an operating system, or a manifest change, runs `--os all` in the merge check

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the decision agent of `agent/gate-open-items`, under the owner's blanket acceptance of 2026-12-27
- **Scope:** `CLAUDE.md` section 4 (merge check); `scripts/ci/selection.py` (`CFG_OS`); `scripts/ci/README.md`;
  `scripts/test_local_ci.py`; OPTS-232

## Context
CLAUDE.md section 4 says a change to `cfg(windows)`, `cfg(target_os = ...)` or `cfg(unix)` code, or to a manifest or
lockfile, runs the other systems. The question was whether that cost is acceptable in the merge check.

## Decision
- Keep it: a change to a `cfg` line that names an operating system, or a manifest or lockfile change, adds
  `--os all`. The only check that compiles a `cfg(windows)` branch for another system is `65-other-os` (clippy for each
  other target). A host clippy run on Linux never compiles that branch, and a manifest change can add a target-only
  dependency.
- The `cfg` trigger was too narrow: `CFG_OS` matched only `cfg(windows`, `cfg(unix` and `cfg(target_os`. A
  compound predicate such as `cfg(any(unix, test))` or `cfg(all(target_os = "macos", x))` was missed. The regex now
  matches an operating-system name anywhere in a `cfg`, `cfg_attr` or `cfg!` predicate, including `target_family`.
  A test pins the matches and the non-matches (`cfg(test)`, `feature = "audio"`, `windows_count`). A feature such as
  `feature = "windows-audio"` also matches (a hyphen is a word boundary): that false positive is accepted.
- The cost is bounded by the selection: `65-other-os` runs clippy with the same `-p` scope as the changed packages,
  not the whole workspace, unless the change already widens (decision 0090).

## Consequences
- Cost: not measured. This record was written without a cargo run (owner instruction for this task). The targets
  (`x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`, `x86_64-apple-darwin` and `aarch64-*`) are installed on this
  machine (`rustup target list --installed`), so the module runs rather than skips.
- On a machine without a target, `65-other-os` skips, and `--strict` fails the merge. The check then names the
  missing target; install it with `rustup target add`.
- A file that names an operating system only in a comment also triggers it. That is accepted: the false positive
  costs one cross clippy run.

## Alternatives considered
- Only `cfg` in the file of the changed crate's `lib.rs`: rejected, a `cfg` branch can sit in any module.
- No `--os all` in the merge check (run it only with `--all`): rejected, a platform-only compile error would then reach
  `master` unseen, and the owner's rule in CLAUDE.md section 4 asks for it.
