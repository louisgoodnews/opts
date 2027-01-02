---
id: OPTS-175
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
updated: 2027-01-02
---

# OPTS-175: C2: new crate `opts-omsi-view` (L1) for zero-copy views and the N5 sidecar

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

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. Nothing is decided. The owner already said "measure first, no crate yet" (2026-12-11).

**Premise check.** The copy removals named in the ticket fit the existing reader and parser crates; no new crate is needed for them (2026-12-23 note §2.2, second-hand). The reader at `crates/opts-omsi-reader/src/read.rs:32` is verified, but its production call path is not confirmed (see OPTS-163).

### Question 1. Create `opts-omsi-view`, or improve the existing crates?

- **(A) No new crate; safe copy removals in the existing reader and parser** (recommended). Benefit: no new boundary, no ADR 0066 yet. Cost: the changes land in crates that are not named for it. Risk: low, if measured first.
- **(B) Create `opts-omsi-view` (L1) with memory mapping.** Benefit: zero-copy reads. Cost: `unsafe`, which OPTS-182 allows for this crate (M-0197). Risk: undefined behaviour if the file changes (memmap2 documentation, second-hand), and a SIGBUS on truncation.
- **(C) Create the crate with only the safe reader.** Benefit: a home for the views. Cost: a crate with no unsafe reason to exist. Risk: an empty boundary.

**Recommendation: (A), and do not use memory mapping.** **If the owner defers:** no change; the copies stay.

**Owner provides:** confirmation that memory mapping is out of scope, and the trace run in OPTS-163.

### Question 2. Which ADR applies?

ADR 0066 is named for the crate and is not written; it is needed only for (B) or (C). ADR 0071 is the replay format and is not the unsafe exception (OPTS-163). **Recommendation: no ADR until a measurement justifies the crate.** **Owner provides:** nothing now.

**Evidence gaps.** The memmap2 behaviour is second-hand; I did not read the crate documentation.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: No new crate and no memory mapping; safe copy removals in the existing crates, after the trace of OPTS-163; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: No ADR until a measurement justifies the crate; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
