---
id: OPTS-355
type: task
title: "Which listed map tiles OMSI requires to exist"
status: backlog
resolution: null
priority: low
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-105]
commits: []
labels: [docs, research]
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-355: Which listed map tiles OMSI requires to exist

## Description

Decision [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md) (OPTS-105 Q1) closes Q-G04 of `global-cfg.md` with the presence figure only and moves the requirement here. 2,064 of 16,523 listed tiles are missing from their map folders (2026-11-29). No timetable, list, situation or Chrono text file of a map names a missing tile, so the files cannot answer whether a route needs one. It needs a game run on a map with missing tiles.

## Done when

- [ ] A game run with a recorded map shows whether a listed tile that is missing changes what OMSI loads or does.
- [ ] `global-cfg.md` and `tiles.md` (Q-M09) state the result with a tag.

## Resolution

Open.
