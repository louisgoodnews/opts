---
id: OPTS-000                # next free number over all types
type: task
title: "<Task title>"
status: backlog            # backlog | ready | in-progress | blocked | done | dropped
resolution: null           # completed | duplicate | obsolete | wont-do; required when done or dropped
priority: medium           # critical | high | medium | low
severity: null             # critical | major | minor | trivial, or null
milestone: null            # or M-NNNN, a file in docs/src/roadmap/
epic: null                 # or the OPTS number of an epic
blocked_by: []             # IDs that must be closed first
relates_to: []             # related IDs
commits: []                # commit hashes that delivered this issue
labels: []
created: YYYY-MM-DD
updated: YYYY-MM-DD
---

# OPTS-000: <Task title>

## Description

What is to be built, changed, researched or decided, and where (crate, module, file).

## Done when

- [ ] Testable criterion; the Definition of Done in `docs/planning/BOARD.md` also applies

## Resolution

When closed: what was delivered, with the commit and the checks that ran. When dropped: why.
