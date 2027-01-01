---
id: OPTS-248
type: bug
title: "Main checkout falls behind after worktree pushes"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0052
epic: null
blocked_by: []
relates_to: []
commits: [f5ae7243]
labels: []
created: 2026-12-27
updated: 2026-12-31
---

# OPTS-248: Main checkout falls behind after worktree pushes

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | M-0052 |
| **Status** | done (2026-12-31): CLAUDE.md section 2 says that the owner fast-forwards the main checkout (owner approval 2026-12-31); `scripts/checkout_status.py --main` reports when it is behind (`f5ae7243`, `ce439da0`). |
| **Area** | process and tooling |
| **Source** | session of 2026-12-27 |

## Summary

Agents push to `origin/master` from their worktrees. The main checkout `C:/Users/LouisGoodnews/Documents/opts` then stays behind, and the agent sandbox refuses git commands aimed at it. The owner's checkout is therefore stale until someone fast-forwards it by hand.

## Acceptance criteria

- The merge step in CLAUDE.md section 2 names who fast-forwards the main checkout, and it works in the agent sandbox (or the sandbox rule is changed by the owner).
- A check reports when the main checkout is behind origin/master.
