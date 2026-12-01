# 0001: Repair clippy, test targets and fmt on integration in one change

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator (standing instruction to commit each finished item) |
| **Scope** | pre-commit hook on integration; every later commit |

## Context
Every commit runs the pre-commit hook (fmt, clippy with `-D warnings` on all targets, structure ratchet). Integration already failed the hook: clippy `--all-targets` could not compile some opts-traffic test targets (module roots), three library lints fired, and about 95 files were unformatted. No branch could commit.

## Options
1. Separate formatting commit first. Rejected: the hook checks the whole workspace, so the first commit must pass clippy and the ratchet too.
2. Add exceptions to the ratchets or pass `--no-verify`. Rejected: hides real failures; `--no-verify` is forbidden by CLAUDE.md.
3. Repair the test targets, lints and formatting on a branch, merge it, then rebase the other work onto it. Chosen.

## Decision
Option 3. The repair was merged as 63cd5bcf, with test files moved to `<dir>/main.rs` module roots, not deleted.

## Consequences
The test gate result of earlier branches was not trustworthy until this repair; later gates report the two known pre-existing failures by name.
