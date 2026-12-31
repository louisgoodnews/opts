---
id: ISS-163
type: task
title: "OMSI tiles and meshes are read whole and bone payloads are copied"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0192
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-31
---

# ISS-163: OMSI tiles and meshes are read whole and bone payloads are copied

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0192](../../../src/roadmap/phase-20/M-0192.md) (phase 20) |
| **Status** | open: approved 2026-12-11; the owner chose margin B on 2026-12-25 (see Margin below); the measurement needs the three installed maps and has not been run; no implementation commit |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 9; §4 items 7, 8 |

## Summary

Whole-file reads with `std::fs::read` (`crates/opts-omsi-reader/src/read.rs:32`, `crates/opts-bevy/src/map_stream/parse.rs:28`); bone payload copy at `crates/opts-omsi-binary/src/formats/o3d/chunks.rs:132`. The parse runs off the frame thread, so the gain is likely small (audit estimate, not measured).

## Owner decision (2026-12-11)

R9 approved for measurement only: measure the parser and cold-load gain first. No build of the zero-copy path (C2) until the measurements justify it.

## Margin (owner decision, 2026-12-25)

Margin B of the [margin proposal](../../../dev/research/iss163-margin-proposal-2026-12-25.md):

- Cold load at least 10 % lower on 2 of 3 maps and worse on none, **and** the tile bytes bench at least 30 % faster.
- Before anything is built: the read and parse spans must be at least 20 % of the load on 2 maps, otherwise no-go.

## Acceptance

- Parser benches and cold load of three maps before and after.
- Proceed only if the margin set by the owner is met.
- Safe reader first; `unsafe` only after Q3 and ADR 0071.

## Research (2026-12-23)

Full note: [iss163-175 file read and derived store](../../../dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md).

- Premise: `opts-omsi-reader/src/read.rs:32` is not on the map path (no production caller). The map tile read is `map_stream/parse.rs:28` on the pool. O3D, texture, terrain and the tile fallback reads run on the frame thread and were not in this issue (note §2.1).
- Safe copy removals identified, none needing `unsafe` (note §2.2, C2 to C11). Their cost is not measured.
- mmap: memmap2 says modification of the file is undefined behaviour and truncation gives SIGBUS (note §6). Proposed: no-go for mmap.
- Proposed: measure first (read plus copy share of cold load, threshold 10 % proposed for the owner; note §8).
- ADR 0071 is the replay format, not the unsafe exception (ISS-182 is wrong on this).
