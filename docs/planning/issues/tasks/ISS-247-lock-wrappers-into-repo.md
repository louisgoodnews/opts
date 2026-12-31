---
id: ISS-247
type: task
title: "Build-lock wrappers live in the scratch folder"
status: backlog
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-27
updated: 2026-12-27
---

# ISS-247: Build-lock wrappers live in the scratch folder

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none |
| **Status** | open: research note docs/dev/research/open-points-2026-12-27.md, owner decision open. |
| **Area** | process and tooling |
| **Source** | session of 2026-12-27 |

## Summary

The wrappers `locked_cargo.py` and `locked_gate.py` sit outside the repository and used to hard-code a worktree path. They were fixed by hand in the scratch folder. Every agent depends on them, so they belong in `scripts/prflow/` with the lock code they call.

## Acceptance criteria

- The wrappers live in `scripts/prflow/` and run from the caller's worktree (cwd, not a fixed path).
- A test shows two worktrees do not build at once.
- CLAUDE.md section 4 names the repo path, not the scratch path.
