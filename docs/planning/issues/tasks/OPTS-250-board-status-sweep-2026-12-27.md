---
id: OPTS-250
type: task
title: "Board and issue statuses drift again after the 2026-12-27 merges"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0182
epic: null
blocked_by: []
relates_to: []
commits: [ac41a3a2]
labels: []
created: 2026-12-27
updated: 2026-12-31
---

# OPTS-250: Board and issue statuses drift again after the 2026-12-27 merges

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | M-0182 |
| **Status** | done (2026-12-31, `ac41a3a2`): the sweep is a script, `scripts/planning/board_status.py`, and its `check` runs in the local CI. Not covered: 122 issues without a card of their own (OPTS-251). |
| **Area** | process and tooling |
| **Source** | status sweep of 2026-12-27 |

## Summary

The comparison of issue files against the board shows 30 mismatches again, after the merges of 2026-12-27. Most are milestone rows that mention a ticket, not the ticket's own line, but some are real (OPTS-014, OPTS-018, OPTS-183, OPTS-188, OPTS-124, OPTS-151 are waiting for owner checks).

## Acceptance criteria

- Each ticket's own board line matches its status row.
- Milestone rows that name the owner check stay in progress until the check is recorded.
- The sweep is repeatable as a script (see scratch `iss_board_diff.py`), committed under `scripts/`.
