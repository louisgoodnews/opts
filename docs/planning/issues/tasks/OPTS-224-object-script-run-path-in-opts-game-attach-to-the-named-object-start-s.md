---
id: OPTS-224
type: task
title: "Object-script run path in `opts-game`: attach to the named object, start/stop at the next tick, hot reload at a step boundary"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0202
epic: null
blocked_by: [OPTS-223]
relates_to: []
commits: []
labels: []
created: 2026-12-25
updated: 2026-12-25
---

# OPTS-224: Object-script run path in `opts-game`: attach to the named object, start/stop at the next tick, hot reload at a step boundary

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | blocked: no branch or commit yet; owner accepted the strategy 2026-12-25; depends on OPTS-223. |
| **Area** | scripting language, runtime, editor |
| **Strategy item** | T5 in [219-strategy.md](../../../dev/research/opts-scripting/219-strategy.md), section 5 |

## Summary

Object-script run path in `opts-game`: attach to the named object, start/stop at the next tick, hot reload at a step boundary. Decisions D1 to D8 of the strategy are accepted (2026-12-25).

## Depends on

- OPTS-223

## Acceptance criteria

- Acceptance A6 and A7 pass.
- Follows `CLAUDE.md`: agent worktree, every cargo call under `flock /home/user/opts-build.lock`, no attribution in commits.

## Clean-room note

The language is OPTS's own. No OMSI script syntax or text is used (ADR-0002).

## Decision brief (2026-12-31)

No open question found.

The ticket states that the owner accepted decisions D1 to D8 on 2026-12-25 (line 31). The strategy file lists D1 to D8 as questions and shows no recorded answers (`docs/dev/research/opts-scripting/219-strategy.md:101-126`). Ask the owner to confirm that the answers are recorded somewhere, or to add them to the strategy file.

Dependency only: blocked by OPTS-223 (not in group 06, status not read). Nothing is needed from the owner for this ticket itself.
