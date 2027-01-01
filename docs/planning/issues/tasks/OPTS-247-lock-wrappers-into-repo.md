---
id: OPTS-247
type: task
title: "Build-lock wrappers live in the scratch folder"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0052
epic: null
blocked_by: []
relates_to: []
commits: [97a01bd5]
labels: []
created: 2026-12-27
updated: 2026-12-31
---

# OPTS-247: Build-lock wrappers live in the scratch folder

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0052](../../../src/roadmap/phase-5/M-0052.md) |
| **Status** | done (2026-12-31): `scripts/locked.py` runs any command under the shared lock (`97a01bd5`); without the lock, two of its tests fail (overlap and waiting). CLAUDE.md section 4 names it since 2026-12-31 (owner approval the same day); the hook, `premerge_gate.sh`, BUILDS.md and the fuzz page use it. The wrapper is in `scripts/`, not `scripts/prflow/`, next to the other commands people call; dated records keep the old names. |
| **Area** | process and tooling |
| **Source** | session of 2026-12-27 |

## Summary

The wrappers `locked_cargo.py` and `locked_gate.py` sit outside the repository and used to hard-code a worktree path. They were fixed by hand in the scratch folder. Every agent depends on them, so they belong in `scripts/prflow/` with the lock code they call.

## Acceptance criteria

- The wrappers live in `scripts/prflow/` and run from the caller's worktree (cwd, not a fixed path).
- A test shows two worktrees do not build at once.
- CLAUDE.md section 4 names the repo path, not the scratch path.
