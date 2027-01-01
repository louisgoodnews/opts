---
id: OPTS-243
type: task
title: "owner decision: should Chrono-overlay tiles use the prefetched base parse?"
status: done
resolution: completed
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [a63a5730]
labels: []
created: 2026-12-27
updated: 2026-12-31
---

# OPTS-243: owner decision: should Chrono-overlay tiles use the prefetched base parse?

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none |
| **Status** | done (2026-12-29, `a63a5730`): option (b) via opaque `opts_importer::map_tile_overlay::PrefetchedMapTile` (keeps `opts-bevy` decoupled from `opts-omsi`); `take_prefetched_tile` applies Chrono overlays in memory without re-reading the base file. `PREFETCH_WINDOW` stayed 2 here; since 2026-12-31 the window follows the core count, 2 to 8 (`6efed867`, [OPTS-160](OPTS-160-perf-tile-coordinator-quadratic.md)), so up to eight parsed tiles are held. |
| **Area** | governance, streaming and tile reads |

## Question

For a Chrono-overlay tile the base parse is discarded and read again: `crates/opts-world-load` job lookup, `job/lookup/tiles.rs:74-84`, with the doc comment on `take_prefetched_tile`. The desk note `docs/dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md` (section 8, owner decisions) lists this as an owner question. It bears on the read cost measured for [OPTS-163](OPTS-163-perf-zero-copy-omsi-read.md) and on the tile parse in [OPTS-169](OPTS-169-perf-n5-index-sidecar.md).

Also open: how common Chrono overlays are in the owner's installation. The agent cannot count them.

## Decision needed

- Should overlay tiles reuse the prefetched base parse (no second read), or keep the re-read? A reuse changes the lifetime of the base tile in memory.
- The owner runs the existing catalogue scan to count tiles with active overlays on the installation, and reports the count.

## Clean-room note

No OMSI file is read by the agent for this question (ADR-0002).

## Decision (2026-12-27, by the agent)

Option (b): reuse the base parse for overlay tiles, keep `PREFETCH_WINDOW = 2`. Reason: the memory cost is bounded by the window (two extra `MapTile` values), and option (c) would move the only parse of an overlay tile onto the frame thread. Count unknown: the agent cannot read the installation, and the research note gives no count. If the owner's catalogue scan later shows a large count, the window is the value to revisit, and option (a) is the fallback.

Consequences: the change in `job/lookup/tiles.rs` and `tile/streaming.rs`, and the overlay application in `opts-importer` (it works on `MapTile`, which the base parse already gives), is open work. The OPTS-163 and OPTS-169 read-cost numbers must note that overlay tiles no longer read twice once this lands.
