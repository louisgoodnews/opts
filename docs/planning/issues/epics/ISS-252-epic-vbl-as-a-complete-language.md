---
id: ISS-252
type: epic
title: "Epic: VBL as a complete language"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0208
blocked_by: []
relates_to: [ISS-215]
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-252: Epic: VBL as a complete language

## Description

The project lead asked on 2026-12-31 for VBL to be designed as a complete new language: behaviours separate from
objects, instances that may differ in behaviour, a standard library, OPTS functions and a legacy layer that
translates `.osc` into `.vbl`. The design is [ADR-0061](../../../src/adr/0061-vbl-as-a-language.md), status proposed.

No code is written before the ADR is accepted.

## Done when

- [ ] The acceptance criteria of [M-0208](../../../src/roadmap/phase-23/M-0208.md) are met.
- [ ] The stories below exist as issues: language specification; proof with car 1520 (A1 to A7).

## Notes

- Found while writing: `opts-vbl` ignores unknown parameters without a message (`crates/opts-vbl/src/lower.rs`).
  The proof must report them.
