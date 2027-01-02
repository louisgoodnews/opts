---
id: OPTS-357
type: epic
title: "Epic: split opts-world-load into smaller crates"
status: backlog
resolution: null
priority: medium
severity: null
milestone: null
blocked_by: []
relates_to: [OPTS-067]
commits: []
labels: []
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-357: Epic: split opts-world-load into smaller crates

## Summary

`opts-world-load` holds the former `omsi_world` code of `opts-game`, about 20,700 code lines in `src/`
(structure audit, 2027-01-02). It needs its own split
([decision 0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md), OPTS-067 Q2).
`WorldLoadJob` is there now, not in `opts-game`, so the OPTS-067 Q1 answer has to be read again before the split.

## Issues

- None yet. Start with one per sub-area (`traffic`, `vehicle`, `tile`, `pedestrians`, `rail`).

## Acceptance criteria

- [ ] The sub-areas and a size target are recorded here
- [ ] Each split-out crate has a crate-graph row and no consumer path changed
