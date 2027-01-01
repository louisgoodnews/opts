---
id: OPTS-245
type: task
title: "The git pre-commit hook is not installed in this clone"
status: done
resolution: completed
priority: high
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-229]
commits: [6085ec78]
labels: []
created: 2026-12-27
updated: 2026-12-31
---

# OPTS-245: The git pre-commit hook is not installed in this clone

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | none |
| **Status** | decided 2026-12-27 by the owner (relayed by the coordinator): the hook is not installed and its rule is removed from CLAUDE.md section 4 and CONTRIBUTING.md. Record [0077](../../../decisions/0077-pre-commit-hook-not-installed.md). Reason: the hook is not active in this clone and the local gate is the merge check. |
| **Area** | process and tooling |
| **Source** | gate runs on 2026-12-27 (OPTS-229/230 hand-back) |

## Summary

`core.hooksPath` is unset and `.git/hooks` holds only samples, so no commit in this clone runs the hook. Clippy and rustdoc were therefore not checked at commit time. The fix changes shared git configuration, so it needs an owner decision: install the hook (`scripts/install-hooks.sh`) or drop the hook from the rules.

## Acceptance criteria

- Owner decision recorded (install or remove the hook from CLAUDE.md section 4).
- If installed: a test commit runs the hook; the hook result is in the commit log.
- If removed: CLAUDE.md, CONTRIBUTING.md and the hook README agree.

## Decision (2026-12-27): not installed, rule removed

- Owner decision, relayed by the coordinator on 2026-12-27: do not install the hook; remove the hook rule from CLAUDE.md section 4 and from CONTRIBUTING.md; record it.
- Reason: the hook is not active in this clone (`core.hooksPath` is unset), and the local gate (`scripts/local_ci.py`) is the merge check under decision 0074.
- Done in the same change: the rule bullet "Never bypass the pre-commit hook" and the hook mention in the test-gate bullet are removed from CLAUDE.md section 4; the opt-in hook passage is removed from CONTRIBUTING.md.
- Not changed: `scripts/install-hooks.sh`, `scripts/pre-commit` and `scripts/check_hook_evidence.py` stay in the repository as files. CLAUDE.md section 2 still says "Merges that fast-forward skip the commit hook" (owner: other rules are not touched in this change).
- Acceptance: the "hook README" named above does not exist in the repository; CLAUDE.md and CONTRIBUTING.md agree after this change.
