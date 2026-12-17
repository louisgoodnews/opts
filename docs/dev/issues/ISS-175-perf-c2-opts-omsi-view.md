# ISS-175: C2: new crate `opts-omsi-view` (L1) for zero-copy views and the N5 sidecar

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0197](../../src/roadmap/phase-20/M-0197.md) (phase 20) |
| **Status** | approved: measure first, no crate yet (owner, 2026-12-11) |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §6 C2 |

## Summary

Replaces `std::fs::read` (`opts-omsi-reader/src/read.rs:32`), the copy at `chunks.rs:132`, and the whole-file parse at `opts-bevy/src/map_stream/parse.rs:28`. mmap needs `unsafe`, which the workspace lint denies.


## Owner decision (2026-12-11)

C2 decided 2026-12-11: measure first (zero-copy measurements, R9). No crate before those measurements justify it.
## Decision needed

- ADR 0066 (not yet written; proposed number).
- Recommendation in the audit: safe reader with reused buffer first.
