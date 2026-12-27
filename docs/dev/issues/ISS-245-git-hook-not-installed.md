# ISS-245: The git pre-commit hook is not installed in this clone

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | none |
| **Status** | open: decided 2026-12-27 by the agent: **not installed**. Reason and next step below. |
| **Area** | process and tooling |
| **Source** | gate runs on 2026-12-27 (ISS-229/230 hand-back) |

## Summary

`core.hooksPath` is unset and `.git/hooks` holds only samples, so no commit in this clone runs the hook. Clippy and rustdoc were therefore not checked at commit time. The fix changes shared git configuration, so it needs an owner decision: install the hook (`scripts/install-hooks.sh`) or drop the hook from the rules.

## Acceptance criteria

- Owner decision recorded (install or remove the hook from CLAUDE.md section 4).
- If installed: a test commit runs the hook; the hook result is in the commit log.
- If removed: CLAUDE.md, CONTRIBUTING.md and the hook README agree.

## Decision (2026-12-27, by the agent): not installed

Reason:
- `scripts/install-hooks.sh` sets `core.hooksPath` in the repository config, which is shared by every worktree. It is reversible (`git config --unset core.hooksPath`), and the script is nine lines.
- `scripts/pre-commit` runs `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -D warnings` and rustdoc on every commit. That is a full build on each commit, so it must run through the build lock on a machine that can carry it. The decision agent was told not to run cargo, and could not test the hook here.
- A hook installed without a test commit is not evidence that it works (the owner's own rule, CLAUDE.md section 5).

Next step (for a session that can run the build lock): run `bash scripts/install-hooks.sh` in the worktree, make one test commit on a branch, paste the hook output into the commit body, then set this ticket to done. If the hook is judged too heavy, the owner decides whether CLAUDE.md section 4 changes (owner's rule).

CLAUDE.md section 4 is not changed by this decision except for a note that the hook is not installed in this clone.
