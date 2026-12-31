---
id: ISS-250
type: task
title: "Board and issue statuses drift again after the 2026-12-27 merges"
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

# ISS-250: Board and issue statuses drift again after the 2026-12-27 merges

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none |
| **Status** | open: research note docs/dev/research/open-points-2026-12-27.md, owner decision open. |
| **Area** | process and tooling |
| **Source** | status sweep of 2026-12-27 |

## Summary

The comparison of issue files against the board shows 30 mismatches again, after the merges of 2026-12-27. Most are milestone rows that mention a ticket, not the ticket's own line, but some are real (ISS-014, ISS-018, ISS-183, ISS-188, ISS-124, ISS-151 are waiting for owner checks).

## Acceptance criteria

- Each ticket's own board line matches its status row.
- Milestone rows that name the owner check stay in progress until the check is recorded.
- The sweep is repeatable as a script (see scratch `iss_board_diff.py`), committed under `scripts/`.
