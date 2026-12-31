---
id: ISS-249
type: bug
title: "ISS-221 ticket still says not merged"
status: backlog
resolution: null
priority: low
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [ISS-221]
commits: []
labels: []
created: 2026-12-27
updated: 2026-12-27
---

# ISS-249: ISS-221 ticket still says not merged

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | none |
| **Status** | open: research note docs/dev/research/open-points-2026-12-27.md, owner decision open. |
| **Area** | process and tooling |
| **Source** | agent hand-back of ISS-221 |

## Summary

The ISS-221 ticket and its hand-back say the branch is not merged, but commit `11d04e13` is on master through the merge of 2026-12-27. The status row must match the git history.

## Acceptance criteria

- The status row and hand-back name the merge commit on master.
- The board line matches the ticket.
