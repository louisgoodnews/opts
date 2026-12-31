---
id: ISS-241
type: task
title: "allocation count and timing of the OMSI tile scanner"
status: backlog
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: [ISS-240]
relates_to: [ISS-169]
commits: []
labels: []
created: 2026-12-27
updated: 2026-12-27
---

# ISS-241: allocation count and timing of the OMSI tile scanner

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none (measurement for [ISS-169](ISS-169-perf-n5-index-sidecar.md), research spike 2026-12-27) |
| **Status** | open: blocked by [ISS-240](ISS-240-owner-decision-unsafe-counting-allocator.md) (the allocator choice). Needs one loaded tile and an idle machine |
| **Area** | performance, OMSI map tile parsing |

## Summary

The ISS-169 research spike answered that an offset sidecar cannot skip records: records are not seekable, and a loaded tile spawns every object. So the sidecar is a no-go as specified. The open question is whether the per-line allocations in the tile scanner dominate the parse. The desk note `docs/dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md` (section 8, ISS-169 row) gives the procedure. Scanner: `crates/opts-omsi-map/src/formats/map/tile/scan.rs:70` (`scan_tile_blocks`).

## Acceptance criteria

- Count allocations of `scan_tile_blocks` on one loaded tile, with the allocator chosen in ISS-240.
- Time the scanner with and without borrowing `&str` in the branch that allocates (the C4 item of the desk note).
- Record both numbers in the ISS-169 note. A sidecar is worth building only if the parse of a loaded tile is dominated by work on records the build discards. Desk note section 7 says that does not happen for loaded tiles, so the expected result is no-go.

## Clean-room note

Only a tile of the owner's installation is parsed, in a bench or test, and its values are not copied into the repository (ADR-0002, CLAUDE.md section 8).
