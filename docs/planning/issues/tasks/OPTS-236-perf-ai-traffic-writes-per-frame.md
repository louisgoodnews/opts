---
id: OPTS-236
type: task
title: "AI traffic script path calls `writes()` per name per vehicle per frame"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0194
epic: null
blocked_by: []
relates_to: [OPTS-167]
commits: [0a1a492e]
labels: []
created: 2026-12-27
updated: 2026-12-31
---

# OPTS-236: AI traffic script path calls `writes()` per name per vehicle per frame

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0194](../../../src/roadmap/phase-20/M-0194.md) (follow-up of [OPTS-167](OPTS-167-perf-n3-script-tape.md), research spike 2026-12-27) |
| **Status** | done (2026-12-31, `0a1a492e`): measured on a synthetic program, then replaced by a lookup (see Measurement). The time share on a real map stays unmeasured; it needs the game installation |
| **Area** | performance, script VM host side |

## Summary

`opts-world-load/src/traffic/ai_script/frame.rs:66-68` loops over `AiVariables` and calls `engine.writes(name)` before each `engine.set(name, value)`. `writes` (`crates/opts-sim/src/script/inspect.rs:23-32`) scans every op of every block for a `Store` to that id. The cost is O(program size) per name, per frame, per AI vehicle. The 2026-12-23 desk note (section 3.3) found this; the audit did not. Whether the frame system runs every frame, and how often it runs for traffic-heavy maps, was not checked.

## Acceptance criteria

- Count the `writes` calls per frame on a traffic-heavy scenario, and the time share of the AI frame system (profile layer).
- If the time share is measurable: precompute the set of written names per compiled program once, so `writes` is a set lookup. Outputs identical (`export_variables`, `inspect.rs:39`) over 1,000 frames.
- If not measurable: close with the numbers in the note.

## Clean-room note

Documentation and script-side only; no OMSI binary or asset is read (ADR-0002).

## Measurement (2026-12-31)

Result: **measurable, fixed.** `writes` now reads a table built once in `ScriptEngine::new`
(`written` in `crates/opts-sim/src/script/mod.rs`, built in `setup.rs`). The program is not changed
after the engine is built, so the table cannot go stale. Each `Store` op is seen once at build
time; names interned later (`variable_id`, `set`) fall outside the table and read `false`, as the
scan did.

Numbers (release profile, 5 runs of 300 iterations each, median and min..max):

| Measure | Before (full scan) | After (table) |
| :--- | :--- | :--- |
| 40 `writes` calls, one frame's worth | 321.9 µs (318.9..326.0) | 1.69 µs (1.64..1.77) |
| one `run_frame` of the same program | 153.3 µs (150.6..153.7) | 154.8 µs (153.8..156.8) |
| share of one `run_frame` | 210 % (208..215) | 1.08 % (1.06..1.13) |

Program: 200 `{frame}` blocks, 25 statements each, 4 ops per statement: 20,000 ops per frame
(checked with `ops_executed`). Reads from 400 names, stores to 200 names. The 40 names are 20
written (`v0`..`v19`) and 20 read-only (`v300`..`v319`).

Machine: 4-core container, 15 GB RAM, Linux, `cargo run --release` (opts-sim example; not committed).

Limits of this measurement:
- A synthetic program, not a traffic scenario. No map was run, so the number of `writes` calls per
  frame and the AI frame system's share of the frame time are **not measured** on a real map.
- The `run_frame` timing ran the `{frame}` blocks (`ai == false`). AI vehicles run `{frame_ai}`
  with `ai == true`; the op mix of real vehicle scripts differs from the synthetic one.
- Unknown names return at once in both versions and were not part of the 40-call set.

Equivalence: `src/script/inspect/tests.rs` compares `writes` with the former full scan for every
float and string name of a sample program, for unknown and differently cased names, and again after
1,000 frames. Float and string ids are numbered separately, so a string store does not mark a float.
