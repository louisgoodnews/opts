---
id: ISS-169
type: task
title: "N5: index sidecar gives zero-parse record views for OMSI text files"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0188
epic: null
blocked_by: [ISS-240]
relates_to: [ISS-241]
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# ISS-169: N5: index sidecar gives zero-parse record views for OMSI text files

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0188](../../../src/roadmap/phase-20/M-0188.md) (phase 20) |
| **Status** | open: spike answered on desk 2026-12-27: no-go for the offset sidecar as specified; scanner allocation count in [ISS-241](ISS-241-perf-tile-scan-allocation-count.md) (blocked by [ISS-240](ISS-240-owner-decision-unsafe-counting-allocator.md)). See "Spike answer, 2026-12-27" in the desk note |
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
