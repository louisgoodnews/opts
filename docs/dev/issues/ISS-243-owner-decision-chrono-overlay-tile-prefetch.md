# ISS-243: owner decision: should Chrono-overlay tiles use the prefetched base parse?

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none |
| **Status** | decided 2026-12-27 by the agent: option (b). An overlay tile keeps the prefetched base `MapTile` and the overlays are applied on the frame thread, so the base file is not read again. The prefetch window stays 2, so at most two extra tiles are held. Number of tiles with active overlays on the installation: unknown (not counted by the agent). Open: the change in `opts-world-load` and the importer. |
| **Area** | governance, streaming and tile reads |

## Question

For a Chrono-overlay tile the base parse is discarded and read again: `crates/opts-world-load` job lookup, `job/lookup/tiles.rs:74-84`, with the doc comment on `take_prefetched_tile`. The desk note `docs/dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md` (section 8, owner decisions) lists this as an owner question. It bears on the read cost measured for [ISS-163](ISS-163-perf-zero-copy-omsi-read.md) and on the tile parse in [ISS-169](ISS-169-perf-n5-index-sidecar.md).

Also open: how common Chrono overlays are in the owner's installation. The agent cannot count them.

## Decision needed

- Should overlay tiles reuse the prefetched base parse (no second read), or keep the re-read? A reuse changes the lifetime of the base tile in memory.
- The owner runs the existing catalogue scan to count tiles with active overlays on the installation, and reports the count.

## Clean-room note

No OMSI file is read by the agent for this question (ADR-0002).

## Decision (2026-12-27, by the agent)

Option (b): reuse the base parse for overlay tiles, keep `PREFETCH_WINDOW = 2`. Reason: the memory cost is bounded by the window (two extra `MapTile` values), and option (c) would move the only parse of an overlay tile onto the frame thread. Count unknown: the agent cannot read the installation, and the research note gives no count. If the owner's catalogue scan later shows a large count, the window is the value to revisit, and option (a) is the fallback.

Consequences: the change in `job/lookup/tiles.rs` and `tile/streaming.rs`, and the overlay application in `opts-importer` (it works on `MapTile`, which the base parse already gives), is open work. The ISS-163 and ISS-169 read-cost numbers must note that overlay tiles no longer read twice once this lands.
