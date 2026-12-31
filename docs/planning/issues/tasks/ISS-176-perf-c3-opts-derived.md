---
id: ISS-176
type: task
title: "C3: new crate `opts-derived` (L1) for the content-addressed store"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0198
epic: null
blocked_by: []
relates_to: []
commits: []
labels: [deferred]
created: 2026-12-11
updated: 2026-12-25
---

# ISS-176: C3: new crate `opts-derived` (L1) for the content-addressed store

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0198](../../../src/roadmap/phase-20/M-0198.md) (phase 20) |
| **Status** | deferred: until the N4 design is signed off (owner, 2026-12-11, `docs/src/roadmap/phase-20/M-0193.md`) |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §6 C3 |

## Summary

Generalises `chain_cache`; replaces ad hoc `ContentCache` maps without eviction (`opts-bevy/src/model/cache.rs:30-45`) and per-process caches in `opts-world-load`.


## Owner decision (2026-12-11)

C3 decided 2026-12-11: follows once the N4 design (ISS-168) is signed off, then decide.
## Decision needed

- ADR 0067 (not yet written; proposed number).
- Cache size and clean-room rule written into the crate docs.

## Research (2026-12-24)

[Desk research note](../../../dev/research/iss176-2026-12-24.md): the model caches are unbounded maps with no eviction beyond hot reload. An L1 crate would need `sha2` and `directories` unless the file store stays in `opts-bevy`, and the N4 design is not yet signed off.
