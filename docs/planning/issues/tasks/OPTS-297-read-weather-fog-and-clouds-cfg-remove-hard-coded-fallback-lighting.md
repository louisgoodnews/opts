---
id: OPTS-297
type: task
title: "Read Weather fog and clouds.cfg; remove hard-coded fallback lighting"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0025
epic: null
blocked_by: []
relates_to: []
commits: [db6ca23b]
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-297: Read Weather fog and clouds.cfg; remove hard-coded fallback lighting
## Description

Audit finding F-008. Reading of the `Weather/*.owt` fog and `clouds.cfg` was done on 2026-10-17. The hard-coded fallback lighting stays.

## Done when

- [x] The files win: the lighting follows the weather and cloud files, and the hard-coded fallback applies only when the sky files are missing (reworded by decision 0099, Q1). Already so on master: `in_game/loading_pipeline/terrain.rs` takes the fallback only when `spawn_sky` fails.
- [x] A test shows that the lighting follows those files (`db6ca23b`, `in_game::sky::tests`).

## Decision brief (2026-12-31)

**Question 1. Remove the hard-coded fallback lighting, or keep it?**

The ticket's own record says the decision is already taken: "The hard-coded fallback lighting stays" (`docs/planning/issues/tasks/OPTS-297-*.md:22`, and `docs/planning/BOARD.md:353`). The done-when still asks for its removal. The two statements conflict.

**Options**
1. *Keep the fallback only for maps whose `Weather/*.owt` or `clouds.cfg` are missing; read the files when present; test that the files win.* Benefit: matches the recorded decision; the files drive the look when they exist. Cost: a small reader and a test. Risk: maps with partial files need a defined order.
2. *Remove the fallback entirely.* Benefit: no hard-coded values. Cost: maps without the files would have no lighting. Risk: high.
3. *Keep everything as is.* Benefit: no work. Cost: the audit finding F-008 stays. Risk: low, but the item stays open.

**Evidence:** `docs/src/architecture/weather.md:8,15` describes the OMSI preset files and a builtin preset used "when there is no install or for old ids", which is the same idea as option 1. The exact location of the hard-coded values in the code was **not found** in this pass (unverified).

**Recommendation: option 1.** Reword the done-when to "the files win; the fallback applies only when they are missing", so the ticket and the board agree.

**If the owner defers:** the fallback stays in all cases; the fog and cloud files are read but may not fully drive the lighting.

**What the owner provides:** confirmation of option 1 and the reworded done-when.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The fallback stays only for maps without the files; the files win. Reword the Done-when; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Closed (2027-01-02)

2027-01-02 swarm b11: done. No production code changed; the two tests pin the decided behaviour.
