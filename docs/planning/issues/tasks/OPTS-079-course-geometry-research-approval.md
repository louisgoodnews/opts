---
id: OPTS-079
type: task
title: "Course geometry and path recognition: research waiting for approval"
status: done
resolution: completed
priority: low
severity: minor
milestone: M-0105
epic: null
blocked_by: []
relates_to: []
commits: [a46a5df3]
labels: []
created: 2026-11-26
updated: 2026-12-25
---

# OPTS-079: Course geometry and path recognition: research waiting for approval

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-079 (Phase 4 status audit, 2026-11-26) |
| **Severity** | minor (research; no player-visible change yet) |
| **Milestone** | [M-0105](../../../src/roadmap/phase-4/M-0105.md) Course Geometry and Path Recognition |
| **Status** | done: the owner approved M-0105 on 2026-11-26 (`a46a5df3`); research record `docs/src/architecture/minimap-path-recognition.md`. The remaining code is tracked on [M-0105](../../../src/roadmap/phase-4/M-0105.md). |

## Problem

M-0105 is a proposal from 2026-10-14, marked "research only, needs approval". It has never been
approved, so it has no owner. Part of its scope is already overtaken: `StnLinks.cfg` and `.ttr` are
parsed (M-0099), and the maps draw the followed route stop to stop (2026-10-23). The checklist still
lists it under the script chain as proposed.

## Evidence

- `docs/src/roadmap/phase-4/M-0105.md:7`: "Proposed (2026-10-14) - research only, needs approval";
  its status sync (2026-10-25) says it is partly overtaken.
- `docs/planning/BOARD.md`: "Course Geometry and Path Recognition (M-0105) ... Proposed".

## Next

1. The owner decides: approve the research, narrow it to what the route line does not cover, or
   close it.
2. If approved, write the research record and mark the milestone in progress.

## Done when

- The owner has recorded the decision in M-0105.
- If approved: a research record exists under `docs/src/architecture/` and the card lists its findings.
