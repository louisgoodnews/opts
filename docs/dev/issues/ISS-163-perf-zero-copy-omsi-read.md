# ISS-163: OMSI tiles and meshes are read whole and bone payloads are copied

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0192](../../src/roadmap/phase-20/M-0192.md) (phase 20) |
| **Status** | approved 2026-12-11 by the owner (not started) |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §1.1 item 9; §4 items 7, 8 |

## Summary

Whole-file reads with `std::fs::read` (`crates/opts-omsi-reader/src/read.rs:32`, `crates/opts-bevy/src/map_stream/parse.rs:28`); bone payload copy at `crates/opts-omsi-binary/src/formats/o3d/chunks.rs:132`. The parse runs off the frame thread, so the gain is likely small (audit estimate, not measured).

## Owner decision (2026-12-11)

R9 approved for measurement only: measure the parser and cold-load gain first. No build of the zero-copy path (C2) until the measurements justify it.

## Acceptance

- Parser benches and cold load of three maps before and after.
- Proceed only if the margin set by the owner is met.
- Safe reader first; `unsafe` only after Q3 and ADR 0071.
