---
id: ISS-164
type: task
title: "Derived products are cached ad hoc; extend the DXT chain cache to all derived products"
status: in-progress
resolution: null
priority: high
severity: null
milestone: M-0193
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-31
---

# ISS-164: Derived products are cached ad hoc; extend the DXT chain cache to all derived products

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0193](../../../src/roadmap/phase-20/M-0193.md) (phase 20) |
| **Status** | in progress: design and measurement plan written 2026-12-31 (branch `agent/iss164`); no store code yet; owner decisions open, see the design report |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 10; §5 N4 |

## Summary

The DXT chain cache is SHA-256 keyed with atomic writes and a 4 GiB LRU (`crates/opts-bevy/src/texture/chain_cache.rs:1-20`, `docs/planning/BOARD.md:135`). Warm Köln load 0.2 s versus about 4 s cold (`BOARD.md:320`).

## Owner decision (2026-12-11)

R10 approved: go ahead with the content-addressed derived-data store, starting with the instancing meshes (M-0189).

## Acceptance

- Warm versus cold on three maps, store on and off; warm at least 2× faster on two of three maps (N4 falsifier).
- Generator version in every key.
- Clean-room: nothing OMSI-derived in the repository.

## Research (2026-12-23)

Full note: [iss163-175 file read and derived store](../../../dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md).

- Current chain cache: 128-bit truncated SHA-256 key, versioned file name and header, FNV checksum, temp file and rename, mtime LRU prune once per process at 4 GiB (note §3). The key does not cover the decoder or `texpresso` version, which is the main gap.
- Candidate products checked (note §4.1): the audit's CPU ground composition is not used by the game (benchmark only); merged meshes are not shareable across maps because placement is in the key.
- Proposed key and invalidation rules (note §4.2 to §4.3). Owner sign-off needed.
- Proposed: measure first, on one product with a measured cold cost. The `BOARD.md` 4 GiB line is `BOARD.md:136`, not `:135`.

## Design (2026-12-31)

Report: [iss164-derived-store-design-2026-12-31](../../../dev/research/iss164-derived-store-design-2026-12-31.md).

- Decisions proposed: key composition and generator fingerprint, SHA-256 kept, one store module beside the chain cache, 4 GiB cap with periodic pruning, `OPTS_DERIVED_STORE=off` for measurement.
- Change of first product proposed: the merged instancing mesh is not shareable across maps (placement is baked in); the local part mesh is. Owner must confirm.
- Measurement not run: needs the owner's machine, installed maps and the build and game locks.
