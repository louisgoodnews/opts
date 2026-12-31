---
id: ISS-236
type: task
title: "AI traffic script path calls `writes()` per name per vehicle per frame"
status: backlog
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [ISS-167]
commits: []
labels: []
created: 2026-12-27
updated: 2026-12-27
---

# ISS-236: AI traffic script path calls `writes()` per name per vehicle per frame

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none (follow-up of [ISS-167](ISS-167-perf-n3-script-tape.md), research spike 2026-12-27) |
| **Status** | open: not Ready. Measure first: the call count and the time share are not known |
| **Area** | performance, script VM host side |

## Summary

`opts-world-load/src/traffic/ai_script/frame.rs:66-68` loops over `AiVariables` and calls `engine.writes(name)` before each `engine.set(name, value)`. `writes` (`crates/opts-sim/src/script/inspect.rs:23-32`) scans every op of every block for a `Store` to that id. The cost is O(program size) per name, per frame, per AI vehicle. The 2026-12-23 desk note (section 3.3) found this; the audit did not. Whether the frame system runs every frame, and how often it runs for traffic-heavy maps, was not checked.

## Acceptance criteria

- Count the `writes` calls per frame on a traffic-heavy scenario, and the time share of the AI frame system (profile layer).
- If the time share is measurable: precompute the set of written names per compiled program once, so `writes` is a set lookup. Outputs identical (`export_variables`, `inspect.rs:39`) over 1,000 frames.
- If not measurable: close with the numbers in the note.

## Clean-room note

Documentation and script-side only; no OMSI binary or asset is read (ADR-0002).
