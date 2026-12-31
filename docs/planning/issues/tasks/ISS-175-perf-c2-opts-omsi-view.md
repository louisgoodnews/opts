---
id: ISS-175
type: task
title: "C2: new crate `opts-omsi-view` (L1) for zero-copy views and the N5 sidecar"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0197
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# ISS-175: C2: new crate `opts-omsi-view` (L1) for zero-copy views and the N5 sidecar

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0197](../../../src/roadmap/phase-20/M-0197.md) (phase 20) |
| **Status** | open: owner 2026-12-11: measure first, no crate yet; no measurement yet; desk research 2026-12-23, see Research below |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §6 C2 |

## Summary

Replaces `std::fs::read` (`opts-omsi-reader/src/read.rs:32`), the copy at `chunks.rs:132`, and the whole-file parse at `opts-bevy/src/map_stream/parse.rs:28`. mmap needs `unsafe`, which the workspace lint denies.


## Owner decision (2026-12-11)

C2 decided 2026-12-11: measure first (zero-copy measurements, R9). No crate before those measurements justify it.
## Decision needed

- ADR 0066 (not yet written; proposed number).
- Recommendation in the audit: safe reader with reused buffer first.

## Research (2026-12-23)

Full note: [iss163-175 file read and derived store](../../../dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md).

- The safe copy removals need no new crate; they fit in the existing reader and parser crates (note §2.2).
- Proposed: no-go for a new crate now. ADR 0066 is not needed until a measurement justifies it (note §8).
- The audit's file list is partly wrong: `read.rs:32` is not on the map path, and `compose_tile_ground` has no game caller (note, Follow-ups).
- ADR 0071 is the replay format, not the unsafe exception.
