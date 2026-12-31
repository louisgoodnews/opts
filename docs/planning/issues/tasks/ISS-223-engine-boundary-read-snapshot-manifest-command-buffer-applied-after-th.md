---
id: ISS-223
type: task
title: "Engine boundary: read snapshot, manifest, command buffer applied after the set, sorted"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0202
epic: null
blocked_by: [ISS-222]
relates_to: []
commits: []
labels: []
created: 2026-12-25
updated: 2026-12-27
---

# ISS-223: Engine boundary: read snapshot, manifest, command buffer applied after the set, sorted

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | open: no branch or commit yet; owner accepted the strategy 2026-12-25; depends on ISS-222. |
| **Area** | scripting language, runtime, editor |
| **Strategy item** | T4 in [219-strategy.md](../../../dev/research/opts-scripting/219-strategy.md), section 5 |

## Summary

Engine boundary: read snapshot, manifest, command buffer applied after the set, sorted. Decisions D1 to D8 of the strategy are accepted (2026-12-25).

## Depends on

- ISS-222

## Acceptance criteria

- Acceptance A5 passes.
- Follows `CLAUDE.md`: agent worktree, every cargo call under `flock /home/user/opts-build.lock`, no attribution in commits.

## Clean-room note

The language is OPTS's own. No OMSI script syntax or text is used (ADR-0002).

## Host surface note (decided 2026-12-27, by the agent)

Recorded in [ISS-221](ISS-221-checker-static-types-with-inference-object-kind-ownership-declared-out.md), section "Decisions", item 2. For this ticket:
- The manifest is the single source. `crates/opts-script-lang/src/check/catalogue.rs` is generated from it.
- Must supply: `throttle` unit and range; the type of `position` and of `walk_toward`'s first parameter; the return type of `nearest`; the meaning of a typed handle (216 #2) once it is chosen.
- Writes: only manifest outputs (D4). `throttle` is listed as one.
- Until this ticket: the placeholders in `catalogue.rs` stay as they are.
