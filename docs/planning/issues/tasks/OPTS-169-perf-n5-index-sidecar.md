---
id: OPTS-169
type: task
title: "N5: index sidecar gives zero-parse record views for OMSI text files"
status: blocked
resolution: null
priority: high
severity: null
milestone: M-0188
epic: null
blocked_by: [OPTS-240]
relates_to: [OPTS-241]
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# OPTS-169: N5: index sidecar gives zero-parse record views for OMSI text files

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0188](../../../src/roadmap/phase-20/M-0188.md) (phase 20) |
| **Status** | blocked: spike answered on desk 2026-12-27: no-go for the offset sidecar as specified; scanner allocation count in [OPTS-241](OPTS-241-perf-tile-scan-allocation-count.md) (blocked by [OPTS-240](OPTS-240-owner-decision-unsafe-counting-allocator.md)). See "Spike answer, 2026-12-27" in the desk note |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N5; §6 C2 |

## Summary

First load writes byte offsets of records keyed by file content hash; later loads map or read the file and build typed views without parsing unused records. Estimate 2× to 5× on text-heavy tiles (not measured).


## Owner decision (2026-12-11)

N5 decided 2026-12-11: research spike first (measure the gain before any sidecar is built).
## Falsification

- Falsified if not at least 2× faster for used records, or if building the index costs more than it saves in the first run.
- Safe variant (reused buffer) first; mmap needs Q3.

## Research (2026-12-23)

Full note: [iss163-175 file read and derived store](../../../dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md).

- Answered: OMSI tile records cannot be skipped by offset. Record length depends on count fields and on `[version]`, and some records bind to earlier ones (note §7, from `docs/src/formats/map/tiles.md` and the parser).
- A loaded tile spawns every object (`tile_build/steps/objects.rs:15-40`), so there are no unused records to skip at tile level.
- Proposed: no-go for the offset sidecar as specified. Measure the allocation cost of the tile scanner first (note §8).
- Still open for the owner: the allocation count and the scanner timing on one tile, using the procedure in note §8.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. Nothing is decided.

**Premise check.** The sidecar idea needs records that can be skipped by offset. The research note says they cannot: record length depends on count fields and on the version, and some records bind to earlier ones (`docs/dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md` §7; second-hand). A loaded tile also spawns every object (`tile_build/steps/objects.rs:15-40`, cited by the note, not re-read by me), so there are no unused records to skip at tile level.

### Question 1. Build the offset sidecar, or measure first?

- **(A) No-go for the offset sidecar as specified** (the note's proposal). Benefit: no format to maintain. Cost: the 2× to 5× estimate is not reached by this route. Risk: none for the current product.
- **(B) Measure the tile scanner's allocation count and timing first** (OPTS-241, which is what the note proposes). Benefit: a number before any format. Cost: one loaded tile on an idle owner machine, plus the counting allocator. Risk: none.
- **(C) Build a sidecar anyway.** Not recommended: the note says no unused records exist to skip.

**Recommendation: (A) and (B).** **If the owner defers:** the ticket stays in backlog; the 2× falsifier is unmet by default.

**Owner provides:** one loaded tile for OPTS-241 and an idle machine window.

### Question 2. Unblock the measurement?

The frontmatter says `blocked_by: [OPTS-240]`. OPTS-240 was decided by the agent on 2026-12-27 (option (a), `stats_alloc`, record 0075), and its supply-chain check is recorded (2026-12-31). `stats_alloc` is already a dev-dependency of `opts-bevy-instancing` (`crates/opts-bevy-instancing/Cargo.toml`, verified), so no choice is outstanding in code; the frontmatter still lists the block. **Recommendation: the owner confirms OPTS-240 so that OPTS-241 can start.** **If the owner defers:** OPTS-241 cannot run.

**Owner provides:** confirmation of OPTS-240.

**Evidence gaps.** The tile-build claims are from the note; I did not re-read `objects.rs`.
