---
id: OPTS-070
type: task
title: "Tile streaming has no async chunk jobs and no opts-bevy module"
status: blocked
resolution: null
priority: low
severity: minor
milestone: M-0024
epic: null
blocked_by: []
relates_to: []
commits: [6594cbb7]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-070: Tile streaming has no async chunk jobs and no opts-bevy module

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-070 (Phase 4 status audit, 2026-11-26) |
| **Severity** | minor (frame cost is already measured and fixed by M-0089) |
| **Milestone** | [M-0024](../../../src/roadmap/phase-4/M-0024.md) OMSI Map Tile Grid and Chunk Streaming |
| **Status** | blocked: the Done-when measurement needs game runs (Spandau and a second map, traffic on, prefetch on and off). |

## Problem

M-0024 asks for a tile grid coordinator and async chunk streaming in `opts-game` and `opts-bevy`.
Paging, eviction with hysteresis and the time-budgeted resumable build run, but in the frame, on the
game side. Background parse jobs (`AsyncComputeTaskPool`) and the `TileChunk` entity grouping are not
built, and no `opts-bevy` tile module exists. M-0024's card also names an integration test,
`crates/opts-bevy/tests/map_stream_sync.rs`, which does not exist; the game-side
`crates/opts-game/tests/tile_loading_tests.rs` covers radius and load-all residency instead.

## Evidence

- `crates/opts-world-load/src/tile/streaming.rs`: the only `Task`/`spawn` words are in doc comments
  (line 87-88); no `AsyncComputeTaskPool` in the tile path.
- `ls crates/opts-bevy/tests/map_stream_sync.rs`: no such file.
- `docs/planning/BOARD.md` (M-0024 block): "the `opts-bevy` module does not" exist; the async item is open.
- `docs/src/roadmap/phase-4/M-0024.md:7`: "async jobs, `opts-bevy` module and extraction open".

## Next

1. Decide whether async decoding is still needed after M-0089 (worst frame 36.9 ms). Measure first.
2. If yes, move the parse jobs of one tile to the async pool and keep the time budget.
3. Add the streaming test that M-0024 names, or change the card to name the test that exists.

## Done when

- The tile build for a new tile runs off the frame thread, or the card records the measurement that
  makes it unnecessary.
- The integration test named in M-0024 exists and passes, or the card names its replacement.

## Research (2026-12-23)

Desk research note: [OPTS-070 and OPTS-071: height service, normals, water, tile streaming threads (2026-12-23)](../../../dev/research/iss070-071-terrain-streaming-2026-12-23.md).

- Answered: the only work of a tile load on a pool is the read and parse of the base `.map` file for the first two queued tiles (§6.1, [`tile/streaming.rs:19-34`](../../../../crates/opts-world-load/src/tile/streaming.rs)). The rest runs on the frame, in budgeted steps (§6.2). The "no `AsyncComputeTaskPool`" evidence of this issue is stale.
- Answered: the measurements in `streaming-performance.md` §9 (Spandau, one flight, worst frame 36.9 ms) do not support more threading for driving; the loading-screen cost is cold model loading, which the parse job does not touch (§6.3).
- Open for the owner: whether one Spandau run is enough for the "Done when" measurement clause. Needs traffic on, a second map, and the prefetch measured on and off (§6.5). Owner decides.
- Answered: `crates/opts-bevy/tests/map_stream_sync.rs` exists; it tests the coordinator only, not tile streaming. Not run here (§6.5).
- Stale claims for other files are listed in §8 of the note (M-0024, streaming-performance.md §4 and §5).

## Decision brief (2026-12-31)

### Q1. Is async tile decoding still needed after M-0089?

The ticket's evidence (line 39-40: "no `AsyncComputeTaskPool` in the tile path") is stale. The code already runs the base `.map` parse on a pool for the first queued tiles: `crates/opts-world-load/src/tile/streaming.rs:19-34` (`prefetch_tiles` calls `job.parsed.request`, verified). The rest builds on the frame in budgeted steps (research §6.2). The measured worst frame is 36.9 ms (ticket line 47; `streaming-performance.md` §9, not opened here).

Options:
- (a) Close the async item as not needed. Benefit: no work; the card records the measurement. Cost: the "Done when" measurement must be accepted. Risk: a second map could show a different worst frame.
- (b) Keep the partial async parse and record it as done for the parse step. Benefit: matches the code. Cost: the card must be reworded. Risk: low.
- (c) Build full async tile build. Benefit: smaller frame spikes. Cost: a large change; the research says the loading-screen cost is cold model loading, which this would not touch (research §6.3). Risk: high.

Recommendation: (b) now, then (a) once the second-map measurement (Q2) is in. Not (c).

Owner provides: the choice.

### Q2. Is one Spandau run enough for the "Done when" measurement?

Open for the owner (research §6.5). The research asks for traffic on, a second map, and prefetch measured on and off. Owner provides: one game run per setting, under the game lock, and the worst-frame numbers. Until then the measurement clause stays open.

### Q3. Which test does the card name?

The card names `crates/opts-bevy/tests/map_stream_sync.rs`, which exists but tests the coordinator only, not tile streaming (research; ticket line 64 in the research section). Options: (a) change the card to name the existing coordinator test, and add a new streaming test as a separate item; (b) add a streaming test under the same name. Recommendation: (a), because it keeps the names true.

Owner provides: a yes to (a).

If the owner defers: the card keeps a test name that does not test streaming, and the "Done when" stays open.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The async parse counts as done for the parse step; async decoding waits for the second-map measurement; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: One Spandau run is not enough: also a second map, traffic on, and prefetch on and off; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: The card names the existing coordinator test; a streaming test is a separate item; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
  Follow-up: a new ticket is needed.

## Close-out (2027-01-02)

2027-01-02 swarm b02: blocked, game runs needed (decision 0099, Q1 and Q2). The M-0024 card now names the existing coordinator test `crates/opts-bevy/tests/map_stream_sync.rs` (Q3); the tile streaming test is [OPTS-358](../tasks/OPTS-358-tile-streaming-integration-test.md).
