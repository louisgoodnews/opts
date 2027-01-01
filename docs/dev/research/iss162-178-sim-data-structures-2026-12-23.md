# OPTS-162, OPTS-167, OPTS-172, OPTS-173, OPTS-178: simulation data structures (desk research)

| Metadata | Value |
| :--- | :--- |
| Issue(s) | [OPTS-162](../../planning/issues/tasks/OPTS-162-perf-allocation-per-step.md), [OPTS-167](../../planning/issues/tasks/OPTS-167-perf-n3-script-tape.md), [OPTS-172](../../planning/issues/tasks/OPTS-172-perf-n8-arc-length-tables.md), [OPTS-173](../../planning/issues/tasks/OPTS-173-perf-n9-class-collision-grids.md), [OPTS-178](../../planning/issues/tasks/OPTS-178-perf-c5-opts-simd-math.md) |
| Milestones | M-0191, M-0194, M-0195, M-0196, M-0200 (phase 20) |
| Date | 2026-12-23 |
| Base commit | `99709fa0` |
| Scope | Desk research: repository and public sources. No build, no game run, no OMSI installation. |
| Status | Research; proposals need the owner's decision |

Tags: [K] code fact (file and line opened at this commit), 🌐 public literature, 📚 community fact, ❓ unverified.

Note on the M-0185 slices: `6fd93131`, `c24257e6`, `f3fbb22c` and `816c4779` are ancestors of the OPTS-190 baseline `8bfa439c`. They changed the code the audit and the issues cite, so most cited lines are stale (section 8).

---

## 1. Summary

| Question | Answer | Confidence | Evidence section |
| :--- | :--- | :--- | :--- |
| OPTS-162: per-step allocations | About 15 fixed allocation sites per step, plus one per agent (`lookahead`). Per bake, `flush` allocates and sorts. `by_lane` is already reused, so part of the audit's rebuild cost is gone. | high (sites); low (counts, not measured) | 2.1 |
| OPTS-162: how to count, licences | `stats_alloc` (MIT) or `dhat` (MIT OR Apache-2.0). A hand-written counter needs `unsafe`; the only precedent is test-scoped (`fuzz_parsers.rs:18`). OPTS-182 does not name bench code. | high | 2.3 |
| OPTS-162: proposed | Go on buffer reuse (approved as R8). Measure first on the allocator. No allocator crate without the count. | medium | 2.4 |
| OPTS-167: does the VM look names up at run time? | No, for variables, string variables, constants, curves and system values: all are `Vec` slots resolved at compile time. Run-time name or hash work remains for macro calls, events, external calls, string ops, and on the host side (AI traffic frame). The audit's premise (indexed flat tape) is already the design. | high | 3.1 |
| OPTS-167: proposed | No-go for the tape as specified. Measure first on the host by-name write path (`ai_script/frame.rs:66-68`, `inspect.rs:23-32`). | medium | 3.4 |
| OPTS-172: how `point_at` works now | Closed form for a line or an arc (`geometry.rs:59-71`). No segment search. `s` is already arc length. No cumulative table exists. | high | 4.1 |
| OPTS-172: proposed | No-go for the arc-length table as specified. The 1e-9 m criterion cannot hold with a 1 m table on curves. Measure first on the two real costs: per-step sample build and the O(obstacles × lanes) scan. | high (no-go); medium (measure) | 4.5 |
| OPTS-173: current grid and query | `HashMap<(i32,i32), Vec<(K, Obb)>>`, 16 m cells, one hash lookup per cell in the query window. Users are static and tile-keyed only. No traffic box grid exists. | high | 5.1 |
| OPTS-173: proposed | Measure first. CSR prototype lives in the bench only. Go only if ≥1.5× per query at 10k boxes with identical results. | medium | 5.4 |
| OPTS-178: `std::simd` state | Nightly-only (`portable_simd`, tracking issue #86656), per search snippets. Not usable on the pinned stable 1.97.1. | medium (snippets only; `doc.rust-lang.org` did not resolve) | 6.1 |
| OPTS-178: stable alternatives | `wide` 1.8.0: Zlib OR Apache-2.0 OR MIT, needs Rust 1.90. Also autovectorisable SoA scalar code (no crate, no `unsafe`). | high (licences); medium (fit) | 6.2 |
| OPTS-178: determinism | `powf` in IDM (`lib.rs:149`) is a libm call; a vector `pow` would not keep bits. `sqrt`, `+`, `*`, `/` in fixed order are IEEE-exact. Rust FMA rule: not confirmed by a fetched source. | medium | 6.4 |
| OPTS-178: proposed | Measure first with a scalar SoA batch and a Criterion bench. No crate and no `unsafe` unless the bench shows a gain. | medium | 6.5 |

---

## 2. OPTS-162: allocation per step and per bake

### 2.1 Per-step allocation sites (current code)

"Per agent" sites allocate once for every agent in every step.

| Site | Allocation | Frequency |
| :--- | :--- | :--- |
| `agent/gaps.rs:10` (`lookahead`, `vec![(a.lane, -a.s)]` then pushes) | one `Vec` per agent | per agent per step |
| `agent/step.rs:27-28` | outer `Vec<Vec<…>>` of `looks` | per step |
| `agent/step.rs:29-31` | `signal: Vec<Option<f64>>` | per step |
| `agent/step.rs:32-37` | `held: Vec<bool>` | per step |
| `agent/step.rs:55` | `ids: Vec<AgentId>` | per step |
| `agent/step/accel.rs:13-15` | `accels`, `desired`, `blocked` | per step |
| `agent/step/accel.rs:57-62` (`integrate_agents`) | `travel: Vec<f64>` | per step |
| `agent/step/timeouts.rs:34` | `due` | per step |
| `agent/step/timeouts.rs:49-53` | `released` (collected on every call) | per step |
| `obstacles.rs:89-93` | `grids: Vec<(LaneId, Vec<f64>)>`: one `Vec<f64>` per lane (2001 values for a 2 km lane, `obstacles/footprint.rs:16-24`) | per lane per step, when any obstacle exists |
| `obstacles.rs:95` | `phantoms` | per step with obstacles |
| `lanechange/eval/candidate.rs:30` | `ahead` `vec!` | per candidate evaluation |
| `agent/routing.rs:24-27`, `:74` | `parallel`, `pool` | only when a plan is extended (`routing.rs:108-125`) |

Already reused: the `by_lane` map (`step.rs:19-25`, `:67`; `gaps.rs:93-110`). Lists keep their capacity. This is slice `f3fbb22c`.

Estimate, not measured: about 15 fixed sites plus one per agent, so about N + 15 allocations per step (about 10,000 at 10k agents).

### 2.2 Per-bake allocation and ordering

- `bake.rs:93` `let mut out = Vec::new();` and `bake.rs:94` `self.groups.drain().collect()`: one allocation per flush, then a sort (`bake.rs:95`).
- `merge.rs:42`: `groups` is a `HashMap` with the default hasher, so drain order differs between processes.
- The sort key `(k.1, k.2, k.3)` (cell x, cell z, chunk) leaves out the material id. Groups in the same cell with different materials tie, and the stable sort keeps their random drain order. So merged-entity order can change between runs. [K] from the code; the effect on spawn order was not run. This conflicts with the spawn-order rule in `determinism-replays.md` §2 (section 8).

### 2.3 Counting allocations and the unsafe policy

| Option | Licence (crates.io metadata, fetched) | Latest version (date) | `unsafe` written in OPTS? | Note |
| :--- | :--- | :--- | :--- | :--- |
| `stats_alloc` | MIT | 0.1.10 (2022-03-30) | No: the `GlobalAlloc` wrapper is in the crate | Small and old. Gives count and bytes per region. |
| `dhat` | MIT OR Apache-2.0 | 0.3.3 (2024-02-04) | No | Heap profiler with output files. Heavier; good for attribution. |
| hand-written counter | n/a | n/a | Yes: `unsafe impl GlobalAlloc` | Precedent: `crates/opts-omsi/tests/fuzz_parsers/alloc.rs:25`, allowed by `#[allow(unsafe_code)]` at `crates/opts-omsi/tests/fuzz_parsers.rs:18`. |

OPTS-182 allows `unsafe` in one reviewed crate for memory mapping (M-0197) and one for SIMD (M-0200). It does not name bench or test code. The workspace lint is `unsafe_code = "deny"` (`Cargo.toml:170-171`). The only precedent is test-scoped.

Recommendation (proposed): use `stats_alloc` in a bench binary. Then OPTS writes no `unsafe`, and OPTS-182 is not touched. M-0191 requires an ADR for any new dependency; I did not read the full CONTRIBUTING rule (section 8).

`mimalloc` is not in the lockfile (checked). crates.io: `mimalloc` 3.7.3, MIT, updated 2026-12-23. Measure first.

### 2.4 Proposal and bench definition

- Go (already approved, R8): reuse buffers for `looks`, `signal`, `held`, `accels`, `desired`, `blocked`, `travel`, `ids`, `due`, `released`, and `lookahead` output. Keep iteration order.
- Go (small, separate): cache `arc_samples(length)` per lane (section 4.3). It is a pure function of the lane length.
- Measure first: the global allocator choice. No `mimalloc` without the count.
- Bench (new file, proposed): `crates/opts-benchmark/benches/traffic_alloc.rs`, with a `[[bench]]` entry in `crates/opts-benchmark/Cargo.toml` (pattern at lines 54-57). Setup copies `world()` and `obstacles()` from `benches/traffic_step.rs` (seed 183, 1k/5k/10k agents, 50 obstacles).
  - `#[global_allocator] static A: StatsAlloc<System>` in the bench file only (its own binary).
  - Per size: one untimed step, then a stats region around one `step(1/64)`. Five repetitions; report minimum and median.
  - Per bake: `benches/bake_flush.rs` needs Bevy asset types from `opts-bevy-instancing`. Heavier; define after checking that crate's feature gates (not checked).
  - Acceptance: `traffic_step.rs` shows no p50 or p99 regression under `scripts/bench_compare.py` (5 % rule, audit §7.3), on a machine that passes the idle check (load below 2).

---

## 3. OPTS-167: script VM and the tape

### 3.1 What is resolved at compile time

- Names are interned at compile time. The compiler maps each `(L.L.x)`, `(S.L.x)`, `(L.$.x)`, `(C.L.x)`, `(F.L.x)`, `(L.S.x)`, `(M.L.x)`, `(M.V.x)` to a `u32` (`compiler/token.rs:38-46`). Interning is case-insensitive (`variables.rs:15-24`).
- The op set carries the index: `Load(u32)`, `Store(u32)`, `LoadStr(u32)`, `StoreStr(u32)`, `Const(u32)`, `Curve(u32)`, `Sys(u32)`, `Call(u32)`, `External(u32)`, `Event(EventKind, u32)` (`compiler/bytecode.rs:129-174`).
- Blocks are `Vec<Op>` of `Copy` values (`bytecode.rs:177-185`). The program is already a flat instruction list.
- The repo doc says so: "Names are interned … so execution never hashes a string" (`docs/src/architecture/script-vm.md:17`).

### 3.2 What the VM does at run time

| Op | Run-time work | Evidence |
| :--- | :--- | :--- |
| `Load` / `Store` | `Vec<f32>` index (`variables.rs:54-72`) | `vm/step.rs:82-90` |
| `LoadStr` / `StoreStr` | `Vec<String>` index; `LoadStr` allocates (`to_owned`), `StoreStr` clones twice | `vm/step.rs:91-96` |
| `PushStr` | allocates a `String` clone on every execution | `vm/step.rs:17` |
| `Const` / `Curve` | `Vec` index into resolved tables (refreshed only when dirty) | `vm/step.rs:97-112`, `run.rs:88-102` |
| `Sys` | `Vec<f32>` index | `vm/step.rs:122-124` |
| `Call` | `HashMap<u32, usize>` lookup per call | `vm/step.rs:125-128`, `bytecode.rs:242` |
| `External` | `name.to_owned()` per call, then a `HashMap` entry | `vm/external.rs:33-40` |
| `Event` | `name.to_owned()` per event | `vm/external.rs:67-70` |
| `run_top` | `Stacks::default()` per block run; `Vec` growth on first push | `run.rs:104-108`, `strings.rs:10-18` |

Conclusion: the common data path (variables, constants, curves, system values) does not look names up. The run-time name or hash work is in `Call`, `External`, `Event` and string ops. Their share of time is not known.

### 3.3 Host side: by-name calls

- Per-frame feed: `FeedPlan` resolves variable ids once (`inputs/plan.rs:23-27`); `feed` writes by id (`inputs/plan/query.rs:49-61`). Good.
- `feed_weather` (`opts-bevy/src/vehicle_script/inputs.rs:118-124`) writes by name. Its only caller found is a test (`opts-game/src/in_game/weather/tests/scenery.rs:39`).
- AI traffic, per frame: `opts-world-load/src/traffic/ai_script/frame.rs:66-68` loops over `AiVariables` (a `HashMap<String, f32>`, `opts-bevy/src/ai_variables.rs:19`) and calls `engine.writes(name)`, then `engine.set(name, value)`. `writes` (`opts-sim/src/script/inspect.rs:23-32`) scans every op of every block for a `Store` to that id: O(program size) per name, per frame, per AI vehicle. The audit did not mention this. Whether the frame system runs every frame was not checked in full; the loop sits in a per-vehicle system (`frame.rs:124`).
- Other by-name reads per frame: `vehicle_text.rs:79` (`get_string(&t.variable).to_owned()` per text target).

### 3.4 Proposal and bench definition

- Premise verdict: the audit's sketch ("replace name lookups with indices at load time; variables in a `Vec<f32>`", audit §5 N3) describes what exists. The remaining gain is in dispatch and specialisation, not in names.
- No-go for the tape as specified. Re-open only if the bench shows that dispatch dominates, not `Call`/`External`/`Event`/string ops or host work.
- Measure first, then likely fix: precompute the set of written names per program, so `writes` is a set lookup. This is outside the tape, on the AI traffic path, and needs its own issue.
- Bench (new file, proposed): `crates/opts-benchmark/benches/script_vm.rs`, synthetic script written in the bench (no OMSI text). One `ScriptEngine::from_sources` with a loop-heavy block (arithmetic, `Load`/`Store`, one `Call`, one `Curve`), then `fork()` 1,000 times (`access.rs:43-53`); clones are outside timing.
  - Unit: one `run_frame(1/64, false)` over the 1,000 engines. Time per frame and ns per op from `ops_executed`.
  - Variants: calls removed; string ops removed. This splits dispatch from the other paths.
  - Falsification (audit §5 N3): tape at least 3× faster, and identical outputs (`export_variables`, `inspect.rs:39`) after 1,000 frames.
- The 80 µs median frame figure in `script-vm.md:66` is recorded in the doc from an earlier corpus run. Not re-measured here; not used as a baseline.

---

## 4. OPTS-172: arc-length tables for lanes

### 4.1 How `point_at` works now

- A lane has one `PathGeometry` (`crates/opts-traffic-lanes/src/graph/lane.rs:11-13`): a line or a circular arc (`opts-traffic-lanes/src/geometry.rs:16-27`). No polyline type exists in the traffic or collision crates (search for `Vec<DVec2>`, `polyline`, `cumulative`: no hit).
- `point_at(s)` clamps `s`, then gives `start + (sin h, cos h) * s` for a line, or a chord formula with `turn = s / R` for an arc (`geometry.rs:59-71`). Cost: 2 to 3 trigonometric calls, no search.
- `s` is already arc length on a line or circle, so no cumulative table is needed to map `s` to a point.
- Elevation is analytic (`graph/lane_rules.rs:65-71`, `opts_types::spline_height_offset`).
- `conflicts(lane)` is cached once per lane (`opts-traffic-lanes/src/conflict.rs:86-90`, `OnceCell`), not per step.

### 4.2 Call sites and cited lines

- `blocked_by_obstacle` is now `obstacles.rs:56-75`. It is called from `agent/world/spawn.rs:26` only, at spawn. Not per step per agent. The audit's "once per metre per agent per obstacle" (§5 N8) is wrong for the current code.
- `add_phantoms` is `obstacles.rs:84-133`. Lane lists are built per step (`:89-93`). A coarse test per (obstacle, lane) uses `point_at(length/2)` (`:107-109`). Then `footprint_span` (`obstacles/footprint.rs:28-55`) skips 32-sample blocks whose first sample is far away (`footprint.rs:40-41`).
- `leader` is a binary search on the same lane (`agent/gaps.rs:37-44`) and `first()` on other lanes. Not linear since `c24257e6`; the audit's `gaps.rs:38` is stale.
- Lane-change old-follower lookup: binary search (`lanechange/eval.rs:63-70`, `816c4779`).

### 4.3 Costs that remain (code facts; sizes from the bench topology)

1. Per-step sample build. `add_phantoms` builds `arc_samples(length)` for every lane on every step when any obstacle exists (`obstacles.rs:89-93`, `footprint.rs:16-24`). A 2 km lane gives 2001 values. `traffic_step.rs` has ceil(agents/100) roads of 2 km: 10, 50 and 100 lanes at 1k, 5k, 10k agents. That is about 20k, 100k and 200k pushes and 0.16, 0.8 and 1.6 MB written per step, plus reallocation. It does not depend on obstacle positions. It is the same kind of "sample table" as N8, rebuilt every step. Cache it per lane.
2. O(obstacles × lanes) coarse test: one `point_at` and one distance per pair, per step. A spatial index over lanes is the fix (OPTS-174, C1). An arc table does not change this term.
3. Block-skipping in `footprint_span` is already in place; its effect is not measured.

OPTS-190 phase shares (`docs/dev/audits/iss190-n2-spike-findings.md` §5; base `8bfa439c`, which includes these slices): phantoms 54.9 % (1k), 42.8 % (5k), 46.3 % (10k). These include items 1 and 2 and do not separate them.

### 4.4 Accuracy and the 1e-9 m criterion

- Linear interpolation on a circular arc with step h has chord error of about h²/(8R) (standard circle geometry; [K]-derived, not cited). With h = 1 m: R = 5 m gives 2.5 cm; R = 10 m gives 1.25 cm; R = 50 m gives 2.5 mm. Straight lanes are exact.
- So "outputs agree to 1e-9 m" cannot hold for a 1 m table on curved lanes. It holds only for a table with exact points, which gains nothing over the closed form.
- Memory per lane (OPTS-172 criterion): not measured. Needs the three maps, not available here.

### 4.5 Proposal and bench definition

- No-go for the arc-length table as specified: the gain is replacing 2 or 3 trig calls per `point_at`, and the accuracy criterion rules out a 1 m table.
- Go (small): cache `arc_samples` per lane (4.3 item 1). Measure first with the bench below.
- Measure first: the obstacle-pass cost split (items 1 and 2).
- Bench (existing file, parameterised, proposed): `crates/opts-benchmark/benches/traffic_step.rs`, new group `traffic_obstacle_pass`: agents {1k, 5k, 10k} × obstacles {0, 50, 200}. The obstacle pass is the difference between 0 and N obstacles at the same agent count (`set_obstacles(vec![])` clears them, `obstacles.rs:44-46`). Same seed and 1/64 s step. Record time against lane count (10, 50, 100).
  - Falsification (OPTS-172): speed-up below 3× on the obstacle pass means no-go for the table. For the cached samples, measure as a separate variant after the change.

---

## 5. OPTS-173: collision grids

### 5.1 Current layout and query

- `ColliderGrid<K>`: `cells: HashMap<(i32, i32), Vec<(K, Obb)>>`, square cells (`crates/opts-collision/src/grid.rs:9-13`).
- `insert` adds the box to every cell its bounding circle touches, cloning the key per cell (`grid.rs:33-47`).
- `query(centre, radius)`: one `HashMap` lookup per cell in the square window, then flatten. A box in several cells comes back several times; the caller must cope (`grid.rs:58-68`).
- `remove(key)`: `retain` over all cells and all entries (`grid.rs:50-55`). O(all entries) per tile unload.
- Cell size: 16 m (`opts-world-load/src/collision/index.rs:12`); the ground index uses its own `CELL_M` (`opts-ground-height/src/ground_height/index.rs:63`, `:75`).
- Users (both static, tile-keyed):
  - `opts-world-load/src/collision/index.rs:59-60` `insert_box(tile, body)`; `collision/register.rs:101` removes a tile's boxes.
  - `opts-world-load/src/collision/player/contact.rs:30` queries for the player's contacts.
  - `opts-ground-height/src/ground_height/index.rs:19` field `plates`, queried at `query.rs:83` with radius 0.5 m per ground probe.
- No traffic box grid exists. Traffic uses lane lists and the `by_lane` map. The audit's "per-class traffic grids rebuilt per step" (§5 N9) has no consumer in the repo.
- Each ground probe also allocates `on_road: Vec<(f32, f32)>` (`ground_height/query.rs:65`). That is an OPTS-162-type cost in the probe path, not in the grid.
- Static versus moving: the grid is generic over the key but has no notion of movement; static is the only use. A moving layer would need insert and remove each step, and `remove` is O(all entries) today.

### 5.2 CSR design

- Two-pass build per tile: count boxes per cell, prefix-sum into a `start` array, fill a flat `Vec<u32>` of box indices. Query: compute the cell range, read `start[c]..start[c+1]` per cell. No per-cell hashing.
- Unloading a tile drops its arrays; queries spanning tiles need a tile lookup first.
- Literature (snippets only): sort-by-cell build with cell-start arrays appears in GPU broad-phase work (🌐 snippet, NVIDIA GPU Gems 3 ch. 32, `developer.nvidia.com/gpugems/GPUGems3/gpugems3_ch32.html`: sort object ids by cell id and test runs). A Freiburg uniform-grid report describes index sort, stores one reference per cell, and notes that hashing suits unbounded domains while a plain grid suits bounded ones (🌐 snippet, `tr.informatik.uni-freiburg.de/reports/report263/report00263.pdf`). These support the design for a bounded, tile-local domain. They are not measurements for this code.

### 5.3 Missing numbers

- Rebuild cost per tile load and query cost at 10k boxes: not measured.

### 5.4 Proposal and bench definition

- Measure first. CSR is a go only if at least 1.5× faster per query at 10k static boxes, with identical results (OPTS-173).
- Bench (new file, proposed): `crates/opts-benchmark/benches/collision_grid.rs`, with a `[[bench]]` entry. The CSR prototype lives in the bench file, not in `opts-collision`.
  - Setup: 10k boxes, fixed seed, 16 m cells, half-extents 1 to 4 m, uniform headings. Build `ColliderGrid` and the bench-local CSR from the same boxes.
  - Queries: 10k points at radius 0.5 m (ground probe) and 3 m (contact). Criterion per-query time. Assert both return the same sorted, deduplicated set for each query.
  - Rebuild: time the CSR build and the `ColliderGrid::insert` loop for 1k boxes (one tile) and 10k boxes.
- Acceptance: query speed-up ≥1.5× at 10k boxes, identical results; rebuild cost recorded (three maps not available here).

---

## 6. OPTS-178: SIMD for IDM and ground probes

### 6.1 `std::simd` state

- Search snippets say `std::simd` is still nightly-only, behind `#![feature(portable_simd)]`, tracking issue #86656 (🌐 snippets: `doc.rust-lang.org/std/simd/index.html`, `doc.rust-lang.org/unstable-book/library-features/portable-simd.html`, RFC 2325 at `rust-lang.github.io/rfcs/2325-stable-simd.html`).
- `doc.rust-lang.org` did not resolve from this session (`getaddrinfo ENOTFOUND`), so no official page was fetched. Confirm before any decision.
- Pinned toolchain: `rust-toolchain.toml:2` `channel = "1.97.1"` (rustfmt, clippy). A nightly feature is not usable on this pin.

### 6.2 Stable alternatives (licences from crates.io, fetched)

| Crate | Version (date) | Licence | Rust version | Note |
| :--- | :--- | :--- | :--- | :--- |
| `wide` | 1.8.0 (2026-12-13) | Zlib OR Apache-2.0 OR MIT | 1.90 (`rust_version`) | Portable SIMD types on stable. Maintained, large download count. Not in the lockfile. |
| `std::arch` intrinsics | n/a | n/a | n/a | Needs `unsafe` in OPTS; OPTS-182 covers only a named SIMD crate. |
| autovectorised SoA scalar code | n/a | n/a | n/a | No crate, no `unsafe`. Lanes of 8 in arrays, fixed loop order. |

Recommendation (proposed): start with autovectorisable SoA scalar code in a bench. Add `wide` only if the scalar form cannot reach the gain. No target-CPU setting is in the repo (search of `*.toml` and `*.cargo` found none), so AVX2 and AVX-512 are not built separately; the bench must say so.

### 6.3 Premise check

- The IDM is `acceleration` (`crates/opts-car-following/src/lib.rs:147-155`) with `desired_gap` (`lib.rs:137-140`). The cited `lib.rs:142` is stale: it is inside the IDM body now.
- `powf` for `(v/v0)^delta` at `lib.rs:149`; `powi(2)` for the gap term; `sqrt` in `desired_gap`.
- Ground probes: `height_at` (`ground_height/query.rs`) is branchy: a 3×3 cell loop, a `Vec` per call, `min_by`, and a blend. Not an arithmetic kernel; batching over 8 lanes needs gathers. Gain doubtful.

### 6.4 Determinism and FMA

- The repo rule: a SIMD path must match the scalar path bit for bit (`docs/src/architecture/determinism-replays.md` §4). The same section says Rust does not contract `a * b + c` unless `mul_add` is written. The search returned only `fmaf*` intrinsic pages (snippet), which do not state the contraction rule. ❓ not confirmed from a fetched source; from general knowledge, Rust does not contract implicitly.
- `sqrt`, `+`, `*`, `/` in the same order are IEEE-exact per operation, so a vector form gives identical bits.
- `powf` calls the platform libm (❓ general knowledge: std leaves `powf` precision unspecified; not fetched). A vector `pow` would not match scalar bits. So either keep `powf` per lane or replace it with one deterministic formula used by both paths. Either way the speed-up is limited to the arithmetic unless `pow` changes.
- `powi(2)` may compile to `x*x`. Not verified; the bit test decides.

### 6.5 Proposal and bench definition

- Measure first. No crate yet; create `opts-simd-math` only if the bench shows the gain (OPTS-178).
- Bench (new file, proposed): `crates/opts-benchmark/benches/idm_batch.rs`, with a `[[bench]]` entry.
  - Inputs: 1k and 10k random IDM states (fixed seed): `v`, `v_cap`, `ahead` (gap, lead speed), and the traffic `IdmParams`.
  - Variants: scalar (`acceleration` per agent); SoA batch of 8 in plain arrays; optionally `wide::f64x4` pairs (only if the first shows a gain and the crate is approved).
  - Criterion throughput per agent.
  - Bit test: every variant must return the same `f64` bits as scalar (`to_bits()`), for all inputs. `powf` choice is a separate variant (scalar `powf` per lane vs one deterministic form).
  - Acceptance: bit equality holds and at least 2× on the batched path (audit C5 estimate, not owner-confirmed).

---

## 7. OPTS-182 and the unsafe question (Q3)

- OPTS-182 allows `unsafe` in one reviewed crate per named milestone (M-0197 memory mapping, M-0200 SIMD). A counting allocator in a bench is neither. Options: (a) `stats_alloc`, no `unsafe` in OPTS (recommended); (b) an owner decision that test and bench allocators may use `#[allow(unsafe_code)]`, following `fuzz_parsers.rs:18`.
- OPTS-182 cites "ADR 0071" for the exception. `docs/decisions/0071-replay-format.md` is a different decision. No exception record was found.

---

## Still open

| Question | Who or what can settle it | Exact next step |
| :--- | :--- | :--- |
| Is `std::simd` nightly-only on 1.97.1? (official text) | Anyone with a network path to `doc.rust-lang.org`, or the owner | Open `https://doc.rust-lang.org/std/simd/index.html` and the unstable-book page; record the stability note |
| Allocation counts per step and per bake | Bench on an idle machine (load below 2) | Add `traffic_alloc.rs` (2.4); run before and after the buffer change |
| Does a bench counter need `unsafe`, and is it covered by OPTS-182? | Owner | Choose `stats_alloc` (no `unsafe`), or record a test/bench allowance in a new ADR |
| Allocator choice (system, mimalloc, other) | Allocation counts and the traffic bench | Decide after the counts; record in an ADR |
| Share of `add_phantoms` in dispatch vs cached sample build vs coarse scan | Bench on an idle machine | Run `traffic_obstacle_pass` (4.5) and the cached-sample variant |
| Whether `writes()` per AI vehicle per frame is measurable | Profile on a traffic-heavy map | Count `writes` calls; time the AI frame system; owner decides |
| Dispatch share in the script VM | Bench (3.4) | Run the variants; decide tape only if dispatch dominates |
| CSR query speed-up and rebuild cost | Bench on an idle machine | Section 5.4; 1.5× criterion decides |
| Memory per lane on the three maps | The three reference maps (not in this session) | Run the loader on each map; no table is proposed now |
| Rust FMA contraction rule for 1.97.1 | Rust reference (floating-point section) | Read and confirm; update `determinism-replays.md` §4 |
| `powf` bit behaviour across builds | Test on the machine | Compare scalar and batched `powf` in `idm_batch` |
| `wide` fit and gain | Bench | Section 6.5, only if the scalar batch shows a gain |
| Ground-probe batching value | Profile of the probe path | Count probes per frame and time share before any SIMD work |

---

## Follow-ups for other files

Stale lines and wrong claims found while reading. Not edited here (outside my write scope).

| File | Claim | Finding |
| :--- | :--- | :--- |
| `docs/dev/audits/perf-paradigms-2026-12-11.md` §5 N8 | `blocked_by_obstacle` walks a 1 m grid "per metre per agent per obstacle" | Stale. Called only from `agent/world/spawn.rs:26`. `add_phantoms` is the per-step path. |
| same, §1.1 item 2 and §5 N8 | `gaps.rs:38` is a linear scan | Stale. Binary search since `c24257e6` (`gaps.rs:37-44`). |
| same, §1.1 item 2 | `add_phantoms` "collects the lane IDs into a fresh `Vec` each time" (`obstacles.rs:88-92`) | Stale. The lane list is built per step as `(LaneId, Vec<f64>)` (`obstacles.rs:89-93`); the per-lane sample `Vec` is the current cost. |
| same, §5 N8 sketch | `point_at` does "a segment search per call" | Wrong. Closed form on one line or arc (`geometry.rs:59-71`). |
| same, §7.2 item 1 and §6 C1 | Bench file `opts-benchmark/benches/traffic.rs` | The file is `benches/traffic_step.rs` (used by OPTS-190). |
| same, §6 | "next free number is **0065**, the directory ends at 0064" | Stale. `docs/decisions/` ends at 0073; 0065–0069 are absent. |
| `docs/dev/issues/OPTS-182-perf-q3-unsafe-policy.md` | "ADR 0071 records the exception" | `0071-replay-format.md` is a different decision; exception record missing. |
| `docs/dev/issues/OPTS-178-perf-c5-opts-simd-math.md` | "replaces scalar paths in `opts-car-following/src/lib.rs:142`" | Stale. IDM is `lib.rs:147-155`. |
| `docs/dev/issues/OPTS-172-perf-n8-arc-length-tables.md` | "Used in `blocked_by_obstacle` and `add_phantoms` (`obstacles.rs:57-68`, `:88-112`)" | Stale. `blocked_by_obstacle` is `obstacles.rs:56-75` and spawn-only; `add_phantoms` is `:84-133`. |
| `docs/dev/issues/OPTS-167-perf-n3-script-tape.md` Summary | "The OMSI script VM looks names up at run time" | Wrong for variables, constants, curves and system values (3.1). True for `Call`, `Event`, `External`, string ops and host by-name calls (3.3). |
| `docs/dev/issues/OPTS-173-perf-n9-class-collision-grids.md` | "traffic grid rebuilt per step with a generation counter" | No traffic box grid exists (5.1). |
| `docs/dev/issues/OPTS-162-perf-allocation-per-step.md` | `agent/step.rs:19-27`, `bake.rs:92-95` | Ranges moved (`step.rs:19-37`); `agents_by_lane` is now `refill_agents_by_lane` with reuse. |
| `crates/opts-bevy-instancing/src/bake.rs:95` with `merge.rs:42` | Merged-group order | Sort key omits the material; `HashMap` drain order is random per process. Equal-cell groups can reorder between runs (2.2). Conflicts with `determinism-replays.md` §2. Needs an issue. |
| `docs/src/architecture/determinism-replays.md` §4 | "Rust does not contract `a * b + c`" | Repo claim; no fetched source here (6.4). |
| `docs/src/roadmap/phase-20/M-0196.md` and audit §8 | Bench "`traffic.rs`" | Same as above: `traffic_step.rs`. |

---

## Sources

| ID | Title | URL | How read | Accessed 2026-12-23 |
| :--- | :--- | :--- | :--- | :--- |
| S1 | Rust std::simd docs | https://doc.rust-lang.org/std/simd/index.html | snippet (search result; host did not resolve for fetch) | 2026-12-23 |
| S2 | Unstable Book: portable-simd | https://doc.rust-lang.org/unstable-book/library-features/portable-simd.html | snippet | 2026-12-23 |
| S3 | RFC 2325 (stable SIMD) | https://rust-lang.github.io/rfcs/2325-stable-simd.html | snippet | 2026-12-23 |
| S4 | rustc `fmaf64` intrinsic page | https://doc.rust-lang.org/beta/std/intrinsics/fn.fmaf64.html | snippet (does not state the contraction rule) | 2026-12-23 |
| S5 | wide 1.8.0 crate metadata | https://crates.io/api/v1/crates/wide/1.8.0 | fetched (curl, JSON) | 2026-12-23 |
| S6 | stats_alloc 0.1.10 metadata | https://crates.io/api/v1/crates/stats_alloc/0.1.10 | fetched (curl, JSON) | 2026-12-23 |
| S7 | dhat 0.3.3 metadata | https://crates.io/api/v1/crates/dhat/0.3.3 | fetched (curl, JSON) | 2026-12-23 |
| S8 | mimalloc 3.7.3 metadata | https://crates.io/api/v1/crates/mimalloc/3.7.3 | fetched (curl, JSON) | 2026-12-23 |
| S9 | Freiburg TR263, uniform grids and index sort | https://tr.informatik.uni-freiburg.de/reports/report263/report00263.pdf | snippet | 2026-12-23 |
| S10 | GPU Gems 3, ch. 32, broad-phase collision detection | https://developer.nvidia.com/gpugems/GPUGems3/gpugems3_ch32.html | snippet | 2026-12-23 |

Repo sources cited by path, not in this table: `docs/src/architecture/script-vm.md`, `docs/dev/audits/iss190-n2-spike-findings.md`, `docs/src/architecture/determinism-replays.md`.

---

## Limits

- Nothing here was built, run or measured. Numbers in sections 2 to 6 are code-derived estimates or repo-recorded results, labelled as such.
- No OMSI file, binary or script text was read or used. The bench scripts proposed in section 3 are synthetic and written by us.

---

## Spike answers, 2026-12-27 (OPTS-167, OPTS-172, OPTS-173)

Desk-only answers. Nothing was built or timed in this spike (no cargo, no bench). Each answer names the measurement that would settle it and the ticket that carries it.

### OPTS-167: script tape

- **Answer:** no-go for the tape as specified. The VM resolves variables, constants, curves and system values at compile time (3.1), so a tape would remove no name lookups. The remaining run-time work is `Call`, `External`, `Event`, string ops (3.2) and the host-side `writes()` scan (3.3).
- **New finding (not in the audit):** `writes()` runs per AI vehicle, per name, per frame, and each call is O(program size). It is the one name-based cost on a per-frame path. Follow-up: [OPTS-236](../../planning/issues/tasks/OPTS-236-perf-ai-traffic-writes-per-frame.md).
- **Still open (measurement):** dispatch share of run time. The tape is re-opened only if dispatch dominates. Carried by [OPTS-237](../../planning/issues/tasks/OPTS-237-perf-script-vm-dispatch-bench.md).
- **Decision status:** recommendation accepted as the desk answer; the tape stays closed unless OPTS-237 shows dispatch dominates.

### OPTS-172: arc-length tables

- **Answer:** no-go for the cumulative arc-length and 1 m sample tables as specified. `point_at(s)` is closed form (4.1), so the table would replace 2 or 3 trig calls. The 1e-9 m criterion cannot hold for a 1 m table on curved lanes (4.4): chord error is about h²/(8R), which is 2.5 cm at R = 5 m.
- **Go (small):** cache the per-lane `arc_samples` list, which is rebuilt every step when an obstacle exists (4.3, item 1). Carried by [OPTS-238](../../planning/issues/tasks/OPTS-238-perf-lane-sample-cache-and-obstacle-pass.md), together with the obstacle-pass split.
- **Still open:** the obstacle-pass split and memory per lane on the three maps. The maps are not in this session; the owner runs the loader.
- **Decision status:** no-go on the table; the cache is a go only after the OPTS-238 measurement.

### OPTS-173: collision grids

- **Answer, traffic half:** no consumer. No traffic box grid exists (5.1), so the per-class traffic grid has nothing to replace. Closed as no-go for that half.
- **Answer, static half:** the current layout (`HashMap<(i32, i32), Vec<(K, Obb)>>`) is used only by static, tile-keyed boxes and the ground plates (5.1). A CSR grid is a go only if it is at least 1.5× faster per query at 10k boxes, with identical results (5.4). Not measured.
- **Fact found while reading:** `remove` is O(all entries) on every tile unload (`grid.rs:50-55`). A tile-local CSR drops its arrays on unload, which would remove that cost too. Counted in the same bench.
- **Still open (measurement):** query speed-up and rebuild cost. Carried by [OPTS-239](../../planning/issues/tasks/OPTS-239-perf-collision-grid-csr-bench.md).
- **Decision status:** traffic half closed as no-go; static CSR waits for the OPTS-239 bench.
