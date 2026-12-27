# ISS-236: owner decision: should Chrono-overlay tiles use the prefetched base parse?

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none |
| **Status** | open: owner decision |
| **Area** | governance, streaming and tile reads |

## Question

For a Chrono-overlay tile the base parse is discarded and read again: `crates/opts-world-load` job lookup, `job/lookup/tiles.rs:74-84`, with the doc comment on `take_prefetched_tile`. The desk note `docs/dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md` (section 8, owner decisions) lists this as an owner question. It bears on the read cost measured for [ISS-163](ISS-163-perf-zero-copy-omsi-read.md) and on the tile parse in [ISS-169](ISS-169-perf-n5-index-sidecar.md).

Also open: how common Chrono overlays are in the owner's installation. The agent cannot count them.

## Decision needed

- Should overlay tiles reuse the prefetched base parse (no second read), or keep the re-read? A reuse changes the lifetime of the base tile in memory.
- The owner runs the existing catalogue scan to count tiles with active overlays on the installation, and reports the count.

## Clean-room note

No OMSI file is read by the agent for this question (ADR-0002).
