# OPTS-163: proposal for the owner's margin

| Metadata | Value |
| :--- | :--- |
| **Issue** | [OPTS-163](../../planning/issues/tasks/OPTS-163-perf-zero-copy-omsi-read.md), [M-0192](../../src/roadmap/phase-20/M-0192.md) |
| **Date** | 2026-12-25 (desk research; no build, no `cargo`, no game run, no OMSI data) |
| **Base commit** | `cb9d6e43` |
| **Earlier note** | [iss163-175 file read and derived store](iss163-175-file-read-and-derived-store-2026-12-23.md) |
| **Status** | The owner chose margin **B** on 2026-12-25. Not measured yet: it needs the three installed maps. Brought to `master` on 2026-12-31; file and line references are those of the base commit. |

Every time and size below that is not a file and line fact is an **estimate**.

## 1. The three sites, per map load

### 1.1 `crates/opts-omsi-reader/src/read.rs:32` (`read_file`)

**Cost per map load: none.** `read_file` is reached only through `read_resolved` (`read.rs:43-50`), whose one
caller is `opts-omsi-scan/src/read.rs:17` (`read_text_resolved`), and that function has no production caller.
It is on no thread during a load. No margin can be met by changing it.

### 1.2 `crates/opts-bevy/src/map_stream/parse.rs:28` (tile file read)

One whole-file read per prefetched tile, then decode and parse (`parse.rs:30`).

* **Usually off the frame thread:** the job is spawned on `AsyncComputeTaskPool`
  (`crates/opts-bevy/src/map_stream/coordinator.rs:118-123`), for the first 2 queued tiles
  (`PREFETCH_WINDOW`, `crates/opts-world-load/src/tile/streaming.rs:13`, `:18-33`). The loading screen uses the
  same path (`crates/opts-game/src/in_game/loading_pipeline/terrain.rs:22`).
* **Not always:** if the parse is not finished, or the tile has Chrono overlays, the frame thread reads and
  parses the file itself (`crates/opts-world-load/src/tile_build/begin.rs:21-22`;
  `crates/opts-world-load/src/job/lookup/tiles.rs:77-101`, read at `:92`). Set-up and neighbour look-ups call
  the same `read_tile` (`job/setup.rs:93`, `:138`; `job/lookup/tiles.rs:113`). That path does not use
  `parse.rs:28`. How often the fallback runs is not known.
* **What a reused buffer removes:** one allocation per tile. The read into memory stays. The larger copies are
  after the read: decode, per-line `String`s and a clone on the frame thread
  (earlier note §2.2, C2 to C4, C6, C7).
* **Cost (estimate):** tens to hundreds of KB per tile; the read from a warm page cache is well under 1 ms. The
  whole tile parse may be a few ms on a dense tile. No recorded figure exists for either.

### 1.3 `crates/opts-omsi-binary/src/formats/o3d/chunks.rs:132` (bone payload copy)

One `to_vec` per mesh file that has a `0x54` chunk, once per process and parts key (parts cache,
`crates/opts-bevy/src/model/o3d_loading/load.rs:25-31`, `:71`).

* **On the frame thread:** the parser is called from the model build, which reads and parses synchronously
  (`load.rs:75-95`, read at `:81`) as part of the tile and vehicle builds
  (`crates/opts-world-load/src/tile/streaming.rs:61`, `advance_tile_loading`). No task is spawned.
* **Size:** `2 + Σ (1 + name length + 2 + 6 × entries)` bytes (`chunks.rs:114-129`). The temporary name and
  entry buffers (`:118`, `:127`) are allocated per bone and thrown away. The payload is decoded again later
  (earlier note §2.2, C11, C12).
* **Cost (estimate):** for 12,000 entries about 72 KB, a few to tens of µs. With a few hundred skinned meshes
  in a load this is single-digit ms at most, against a cold load of seconds. The number of skinned meshes per
  map is not known. **This site alone cannot meet any percentage margin on load time.**

### 1.4 Not named by the issue, but larger

The `.o3d` read itself (`load.rs:81`) and the texture read (`model/texture_load.rs:113`) are whole-file reads
on the frame thread. The margin should say whether they count. This proposal assumes the bundle of safe copy
removals of the earlier note (C2 to C9, C11, plus reused read buffers), with no `unsafe`.

For scale: the streaming study gives 4.5 s of `o3d.parts_miss` over about 1,100 loads on Aachen, about half of
it texture work ([streaming performance](../../src/architecture/streaming-performance.md) §3). So `.o3d` read,
parse and mesh build together are at most about half of that (estimate), and copies are a part of it.

## 2. Three candidate margins

All cold-load figures are the median of five runs on each of the three maps (section 3). "Worse" means outside
the base's lowest-to-highest spread (protocol §3). Bench figures are Criterion time per tile, from raw bytes to
`MapTileRecord`, on the 5,000-object synthetic tile; a difference counts only with non-overlapping 95 %
intervals (protocol §4).

| | Cold load (before to after) | Tile bytes bench | Entry ceiling (measure before building) |
| :--- | :--- | :--- | :--- |
| **A, lenient** | at least 5 % lower on 2 of 3 maps, none worse | at least 20 % faster | read and parse spans at least 10 % of load on 2 maps |
| **B, recommended** | at least 10 % lower on 2 of 3 maps, none worse | at least 30 % faster | at least 20 % on 2 maps |
| **C, strict** | at least 15 % lower on all 3 maps | at least 50 % faster | at least 30 % on 2 maps |

**Rule:** "proceed" (keep the change) needs both the cold-load and the bench column. The ceiling is a cheap
stop test on the unchanged build: copy removal is only a part of the read and parse spans, so if those spans are
below the ceiling, record "no-go" without building. Ceiling spans: `tile.read_parse`, `terrain.read`,
`o3d.read_parse`, `tex.read`. They are frame-thread wall time, except that `tile.read_parse` hides pool time,
which is correct for load time. The ceiling values are about twice the load margin (assumption: at most half of
a read-and-parse span can be removed; not measured).

Reasons:

* **A.** 5 % is the protocol's regression threshold, so it is the smallest gain the project treats as real. It
  needs a run-to-run spread below 5 %, which is not established for load time. It accepts a small gain for a
  change that adds code and touches parser lifetimes.
* **B.** 10 % is the threshold the 2026-12-23 note proposed (there as a share of load; here as the gain). It is
  about 0.4 s on a 4 s load (illustration only), which a user can notice, and it is well above the expected
  noise. 30 % on the bench shows that the change did something even where the load is dominated by other work.
* **C.** 50 % is the audit's C2 target for parse time on Köln, quoted as an estimate in M-0192. It fits the
  cost of a new crate or borrowed records. With safe copy removals only, expect C to fail.

**Recommendation: B.** Expected outcome (estimate): the ceiling or the load column fails, and OPTS-163 closes as
no-go with numbers, because texture and mip-chain work and mesh building dominate
([R-36 plan](../plans/r36-cold-load-plan-2026-12-22.md) §2, a hypothesis, also unmeasured).

M-0192 words the criterion as "parse time per tile falls by the margin the owner sets". If the owner wants to
keep that wording, the bench column alone is the gate. It then says nothing about load time, and nothing about
the bone copy.

## 3. Measurement plan

**Maps.** Köln, Berlin-Spandau and Bad Hügelsdorf. This is an inference: the issue and protocol §8 say "three
maps", the protocol names Spandau and Bad Hügelsdorf as routes, and the BOARD records Köln as the one measured
cold (also [OPTS-186 note](iss186-2026-12-24.md) §5 q.3). The owner should confirm.

**Repetitions.** Five cold runs per map per build, base and changed (30 runs). Five warm runs each are optional
and reported, not gated. Criterion: its default sample count, base and changed, on the same idle machine.

**Benches** (`crates/opts-benchmark`, compared with `scripts/bench_compare.py`):

* `--bench parsers`, group `tile` (`benches/parsers.rs:80`): times `MapTile::from_text` on a `&str`. It does
  **not** cover the read, the UTF-16 decode or the record copy. A new case is needed that starts from UTF-16
  bytes and ends in `MapTileRecord` (`parse_tile_bytes`, or `map_tile_from_bytes` in `opts-importer`), added
  to the base first.
* `--bench meshes` (`benches/meshes.rs`): its fixtures have no `0x54` chunk. To see site 3 add one skinned case
  (for example 6,000 vertices, 60 bones, 12,000 entries). Report it; do not gate on it.
* The file read itself is not benched: a bench would time the page cache. The load runs cover it.

**Load runs.** Release build with `--features stream-trace`, then `scripts/streaming-perf.py run <label> <map>`.

* Load time is the script's `load_s` (process start to `loading.ready`, `meta.load_s` in `summary.json`).
* Before every run: `python3 scripts/measure_gate.py` (exit 3 means the run is invalid).
* Cold means an empty chain cache and a dropped page cache (protocol §8). Give `DECODER_CACHE` a **new, empty**
  directory per run, because it becomes `XDG_CACHE_HOME` and the chain cache would otherwise persist (the
  script's wording still asks for a descramble copy). `drop_caches` needs root; without it, say so.
* Span sums come from the `pre` part of the trace. `tile.read_parse` covers only the frame-thread take or
  fallback plus `TileParts::new`; the pool parse has no span.
* Chain building dilutes percentages. Report a second set with a filled chain cache and dropped page cache, so
  the owner can see the share without it; the gate stays on cold as protocol §8 defines it.

## 4. Open (not verified without a binary or the game data)

* Every timing: no bench and no load was run. No current cold-load figure exists for any of the three maps.
  The Köln "about 4 s cold" record (BOARD, M-0058) reads as the added cost of building the chains and may not be
  the whole load.
* The run-to-run spread of `load_s`; margin A may be inside it.
* Tile file sizes, tiles per load, and how often the frame-thread fallback runs (Chrono overlays, late prefetch).
* Number and size of `0x54` chunks per map and vehicle.
* Whether `streaming-perf.py` still works with an empty `DECODER_CACHE` (read from the script, not run).
* The share of read and copy inside `o3d.read_parse`: the span covers both read and parse.
* Whether root is available for `drop_caches`, and who runs the measurement (protocol §9).
* The protocol page itself is not yet accepted by the owner.
