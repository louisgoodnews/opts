# 0057: M-0032 scope narrowed to the material swap and the discovery boundary

- **Status:** accepted
- **Date:** 2026-12-05
- **Decided by:** the coordinator (COORD), on the READY report of AGT-005
- **Research:** none; the deviation was found while implementing (repaint discovery already lived in `opts-repaints`)
- **Supersedes:** none
- **ADR:** none (no structural change beyond the milestone's own scope)

## Context

M-0032 asked to move repaint discovery into `opts-bevy`. The discovery already lives in the
`opts-repaints` crate, and `opts-repaints` depends on `opts-bevy`, so the move cannot happen as written.
World-loading files still import menu livery, configs, planner and setvars modules; those belong to M-0046.

## Decision

M-0032 is delivered as: (a) the repaint discovery boundary (opts-game uses `opts_repaints` directly, with
a source test that fails if the old re-export returns), (b) a material swap in `opts-bevy` that retextures
loaded materials in place, with unit tests. The wiring of the swap into the Alt vehicle menu, and the
move of the world-loading imports, are out of M-0032 and move to M-0046.

## Consequences

- M-0032's milestone file records the narrowed scope in its status and Notes.
- M-0046 gains the remaining imports as its scope.
