# ISS-245: The git pre-commit hook is not installed in this clone

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | none |
| **Status** | open: research note docs/dev/research/open-points-2026-12-27.md, owner decision open. |
| **Area** | process and tooling |
| **Source** | gate runs on 2026-12-27 (ISS-229/230 hand-back) |

## Summary

`core.hooksPath` is unset and `.git/hooks` holds only samples, so no commit in this clone runs the hook. Clippy and rustdoc were therefore not checked at commit time. The fix changes shared git configuration, so it needs an owner decision: install the hook (`scripts/install-hooks.sh`) or drop the hook from the rules.

## Acceptance criteria

- Owner decision recorded (install or remove the hook from CLAUDE.md section 4).
- If installed: a test commit runs the hook; the hook result is in the commit log.
- If removed: CLAUDE.md, CONTRIBUTING.md and the hook README agree.
