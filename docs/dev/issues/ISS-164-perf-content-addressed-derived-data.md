# ISS-164: Derived products are cached ad hoc; extend the DXT chain cache to all derived products

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0193](../../src/roadmap/phase-20/M-0193.md) (phase 20) |
| **Status** | approved 2026-12-11 by the owner (not started) |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §1.1 item 10; §5 N4 |

## Summary

The DXT chain cache is SHA-256 keyed with atomic writes and a 4 GiB LRU (`crates/opts-bevy/src/texture/chain_cache.rs:1-20`, `docs/dev/BOARD.md:135`). Warm Köln load 0.2 s versus about 4 s cold (`BOARD.md:320`).

## Owner decision (2026-12-11)

R10 approved: go ahead with the content-addressed derived-data store, starting with the instancing meshes (M-0189).

## Acceptance

- Warm versus cold on three maps, store on and off; warm at least 2× faster on two of three maps (N4 falsifier).
- Generator version in every key.
- Clean-room: nothing OMSI-derived in the repository.
