---
id: OPTS-241
type: task
title: "allocation count and timing of the OMSI tile scanner"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: [OPTS-240]
relates_to: [OPTS-169]
commits: []
labels: []
created: 2026-12-27
updated: 2026-12-27
---

# OPTS-241: allocation count and timing of the OMSI tile scanner

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none (measurement for [OPTS-169](OPTS-169-perf-n5-index-sidecar.md), research spike 2026-12-27) |
| **Status** | blocked: blocked by [OPTS-240](OPTS-240-owner-decision-unsafe-counting-allocator.md) (the allocator choice). Needs one loaded tile and an idle machine |
| **Area** | performance, OMSI map tile parsing |

## Summary

The OPTS-169 research spike answered that an offset sidecar cannot skip records: records are not seekable, and a loaded tile spawns every object. So the sidecar is a no-go as specified. The open question is whether the per-line allocations in the tile scanner dominate the parse. The desk note `docs/dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md` (section 8, OPTS-169 row) gives the procedure. Scanner: `crates/opts-omsi-map/src/formats/map/tile/scan.rs:70` (`scan_tile_blocks`).

## Acceptance criteria

- Count allocations of `scan_tile_blocks` on one loaded tile, with the allocator chosen in OPTS-240.
- Time the scanner with and without borrowing `&str` in the branch that allocates (the C4 item of the desk note).
- Record both numbers in the OPTS-169 note. A sidecar is worth building only if the parse of a loaded tile is dominated by work on records the build discards. Desk note section 7 says that does not happen for loaded tiles, so the expected result is no-go.

## Clean-room note

Only a tile of the owner's installation is parsed, in a bench or test, and its values are not copied into the repository (ADR-0002, CLAUDE.md section 8).

## Decision brief (2026-12-31)

Two open questions.

### Q1. Should the scanner allocation measurement run at all?
The sidecar it would justify is already a no-go as specified (ticket line 30; `docs/dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md:30`). The expected result of the measurement is also a no-go (ticket line 36).
- **a. Run it on one tile of the owner's installation.** Benefit: closes the question with data. Cost: owner machine, a loaded tile, an idle machine. Risk: values must not be copied into the repository (`CLAUDE.md` section 8).
- **b. Close it as not needed, since no sidecar is planned (recommended).** Benefit: no work. Cost: the scanner's allocation count stays unknown. Risk: a later sidecar idea starts without data.
- **c. Run it on a synthetic tile.** Benefit: the agent can run it. Cost: it does not answer the question about real tiles.
- **Evidence:** `crates/opts-omsi-map/src/formats/map/tile/scan.rs:70` (`scan_tile_blocks`, verified).
- **Recommendation:** b. Take a only if someone proposes a sidecar that needs the number.
- **Defer:** nothing changes; the note stays.
- **Owner needs:** choose a, b or c.

### Q2. Does the owner confirm that a local bench may parse one tile of their installation (ADR-0002)?
- Needed only if Q1 = a. The ticket says this is allowed if values are not copied (line 40). Owner needs: a yes, and the choice of tile.
- **Note:** the blocker OPTS-240 is effectively resolved by decision 0075 (see the OPTS-240 brief).
