# Performance paradigm audit (2026-12-11)

Branch `agent/audit-perf-paradigms`, based on `master` (`bb18f624`). Read-only audit: no source file was edited, no build was run, and no game was started. The machine is shared with another session (the instancing research records load averages of 20 to 80 on 16 threads), so every figure below is either a code fact, a figure already recorded in `docs/`, or labelled as an estimate.

Conventions: **P0** = do first, high gain for the effort; **P1** = after the P0 items or needs a decision; **P2** = later or only if a measurement asks for it. "Code" pointers are `path:line` in this worktree. Where I give only a crate header, the crate was not read in depth; section 3 says which.

---

## 1. Summary

### 1.1 Top 10 recommendations (ranked by expected gain per unit of effort)

1. **Make the measurements trustworthy first (P0, prerequisite).** Run the existing benches and the `render.stats` control command on an idle machine at fixed quality. The board already records that M-0122 frame times cannot separate settings on a loaded machine (`docs/dev/BOARD.md:117`, `:166`). Without this, no other item can be ranked by measured gain. Confirm with: load average under 2 before a run, five repetitions, p50 and p99.
2. **Replace the linear scans and per-step rebuilds in the traffic tick (P0).** The leader lookup is a linear `position` over the lane list (`crates/opts-traffic/src/agent/gaps.rs:38`). `agents_by_lane` is rebuilt twice per step (`crates/opts-traffic/src/agent/step.rs:19`, `:24`). `add_phantoms` scans every lane for every obstacle and collects the lane IDs into a fresh `Vec` each time (`crates/opts-traffic/src/obstacles.rs:88-92`). `blocked_by_obstacle` walks each lane in 1 m steps per agent (`obstacles.rs:57-68`). Confirm with a new traffic bench at 1k, 5k and 10k agents (section 7).
3. **Spread tile spawning over frames with an entity budget (P0).** The profile records 40 to 80 ms frames when a tile subtree spawns, and 23 ms `propagate_parent_transforms` spikes (`docs/src/architecture/performance-profiling.md:33-36`). The doc already names the fix (`:40`). It maps onto the existing per-frame budget (`advanced.streaming_budget_ms`, default 8 ms, `docs/src/architecture/hybrid-streaming.md:65`) and the single-tile-per-frame rule (`crates/opts-world-load/src/load_job.rs:90-91`). Confirm with the p99 frame time during a drive on an idle machine.
4. **Shed mirror-camera cost earlier on the automatic ladder (P0 for effort, a design decision).** Two mirrors cost about 9 ms of a 17 ms frame on Spandau (34,474 entities), and about 17 ms of process CPU per frame (`docs/src/architecture/lod-culling.md:106-133`). Option 1 there (`mirror_every = 4` from level 1 or 2) halves it. Confirm with `render.stats` at the same map and the same camera pose.
5. **Productise static merging (instancing research layer c) (P1).** It cut process CPU per frame by 16 to 18 % in two of three scenes and halved the extra cost of two mirrors (17 ms to 9 ms CPU, `docs/src/architecture/instancing-research.md:16`, `lod-culling.md:122-124`). The research already proposes the milestone (`instancing-research.md:138`). Gating code is `crates/opts-bevy-instancing/src/lib.rs` (`OPTS_INSTANCING`). Confirm with the instancing bench on an idle machine.
6. **Index and widen the tile-parse coordinator (P0, small change).** `is_known` is a linear scan of the queue on every request (`crates/opts-bevy/src/map_stream/coordinator.rs:77-81`, called from `:39-42`), which is quadratic when a large map is requested. `PREFETCH_IN_FLIGHT` is 2 on a 16-thread machine (`crates/opts-world-load/src/load_job.rs:25`). Replace the queue scan with a key set and make the in-flight limit a function of the logical core count. Confirm with the cold-cache load time of the three reference maps (open item, `BOARD.md:320`; Köln cold about 4 s, warm 0.2 s).
7. **Move ground-layer composition off the frame thread and make it vectorisable (P1).** `compose_tile_ground` is a per-pixel, per-layer loop that allocates `size*size*4` bytes (`crates/opts-bevy-ground/src/compose.rs:20-45`), and it runs from the tile build on the frame path (`crates/opts-world-load/src/tile_ground/terrain.rs:82`). Confirm with a Criterion bench at 256 and 512 pixels, and with the frame time at a tile spawn.
8. **Global allocator and reusable scratch buffers in the per-step code (P1).** The traffic step allocates `Vec` and `HashMap` values in every phase (`agent/step.rs:19-27`, `gaps.rs`), and `flush` drains and sorts a `HashMap` on each bake (`crates/opts-bevy-instancing/src/bake.rs:92-95`). Measure allocation counts per step before choosing an allocator (`mimalloc` is not in the dependency list). Confirm with the traffic bench and the count of allocations per step.
9. **Zero-copy read path for OMSI tiles and meshes (P2 until measured).** Every map tile and object file is read whole with `std::fs::read` (`crates/opts-omsi-reader/src/read.rs:32`, `crates/opts-bevy/src/map_stream/parse.rs:28`), and bone payloads are copied (`crates/opts-omsi-binary/src/formats/o3d/chunks.rs:132`). The parse already runs off the frame thread, so the gain is likely small (estimate). Confirm with the parser benches (`opts-benchmark/benches/parsers.rs`) and the load time of the cold-cache run.
10. **Content-addressed derived-data store for all derived products (P1).** The DXT mip chain already uses a SHA-256-keyed cache with atomic writes and a 4 GiB LRU (`crates/opts-bevy/src/texture/chain_cache.rs:1-20`, `BOARD.md:135`). The same pattern applies to merged instancing meshes, composed ground textures and glass premultiplication. Confirm with the warm-versus-cold load ratio on the three reference maps.

### 1.2 Counts

- Standard paradigms catalogued: 15 (section 4).
- Novel paradigms: 9 (section 5, N1 to N9).
- New-crate proposals: 6 (section 6).
- Crates: 130 (section 3 covers each one: 30 of them in depth or with a code pointer, the rest by header and dependency list).

---

## 2. Machine model

### 2.1 What was measured on this machine (read from `lscpu`, `/sys`, `/proc/cpuinfo`, `lspci`)

| Item | Reading | Note |
| :--- | :--- | :--- |
| CPU | Intel Core i9-11900K, 8 physical cores, 2 threads each (16 logical) | The brief says 16 cores; that is 16 logical threads. Per-core L1 and L2 are shared between the two SMT threads. |
| L1d | 384 KiB over 8 instances (48 KiB per core) | `lscpu` |
| L2 | 4 MiB over 8 instances (512 KiB per core) | `lscpu` |
| L3 | 16 MiB, one instance | `lscpu` |
| ISA | AVX2, FMA, BMI2, AVX-512F, AVX-512DQ, AVX-512VL present | `/proc/cpuinfo`. No code in the workspace uses SIMD intrinsics or `std::simd`. |
| RAM | 31 GiB total, 4 used, 23 free, 26 available at the time of reading | `free -g` |
| GPU | NVIDIA GA106, RTX 3060 (PCI `10de:2504`), proprietary `nvidia` driver | `lspci`, `/sys/class/drm`. Vulkan details were not read (`vulkaninfo` is not installed). |
| NVMe | Three drives: two Crucial CT1000P2SSD8 (8 hardware queues, `max_sectors` 256 KiB) and a Samsung 980 1 TB (12 queues, 2048 KiB). `nvme0n1` uses scheduler `none`, `nr_requests` 1023. | `/sys/block` |

### 2.2 What it implies (assumptions marked)

- **Parallelism.** Eight physical cores are the realistic ceiling for compute-bound work; SMT threads give maybe 10 to 30 % on the integer-heavy parsing (assumption, not measured). Work that is memory-bound should target 8 workers, not 16. The pool sizes in use are Bevy's defaults (not read here).
- **Cache.** 512 KiB of L2 per core and 16 MiB of L3 hold roughly 10k to 20k traffic agents' hot fields if they are stored compactly (estimate: about 48 to 80 bytes per agent in the hot loop; the agent struct itself was not sized). This matters for the traffic rewrite (P0 item 2).
- **Memory bandwidth.** Not measured. A dual-channel DDR4 system of this class gives a theoretical 40 to 50 GB/s (assumption, the DIMM configuration was not read). The instancing research shows the scene is CPU-bound, not bandwidth-bound (`docs/src/architecture/instancing-research.md:90`), so bandwidth is not the first constraint.
- **Vector width.** AVX-512 is available, but on Rocket Lake the frequency penalty under wide vector loads is a known effect (assumption). Any SIMD work should be measured with AVX2 as well as AVX-512.
- **I/O.** Three NVMe drives with deep hardware queues. Cold tile loads are read-bound per file, and the files are small (estimate). `io_uring` would help only with many concurrent small reads, which the map loader does not issue (section 4).
- **GPU.** The RTX 3060 has 12 GB of VRAM (product specification, assumed here, not read from `nvidia-smi`). Bevy 0.20 already uses GPU preprocessing and multi-draw indirect on this class of GPU (`instancing-research.md:46`). GPU time is 2 to 4 ms per frame in the recorded runs (`instancing-research.md:90`, `lod-culling.md:112-116`). The frame is CPU-bound.
- **Profiling limits.** `perf` and `gdb -p` are not available because `ptrace` is blocked (`performance-profiling.md:24`). Profiling is limited to Bevy's `trace` feature and the 15-second summary in the `profile` layer. This is a real constraint on the measurement plan (section 7).

### 2.3 What was not measured

Memory bandwidth, cache-miss rates, the GPU identity under Vulkan, the Bevy thread-pool sizes, and every frame time in this report. All frame and load numbers come from the docs cited inline.

---

## 3. Crate-by-crate audit

Legend for the table columns: **now** = current paradigm; **hot** = hot path owned; **proposal** = paradigm to adopt; **gain** = expected gain (estimate with basis); **risk**; **pri** = P0/P1/P2.

### 3.1 Frame path, rendering and Bevy glue

| Crate | now | hot | proposal | gain | risk | pri |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `opts-bevy` | ECS plugin; async tasks for tile parse (`map_stream/coordinator.rs`), hot-reload, capture and PNG encode (`reporting/capture.rs:119`); `std::thread::spawn` in control server | tile spawn, model load, texture decode, control server | Off-thread tile parse already; extend it to decode and compose (see `opts-bevy-ground`); spawn budget (N1) | spike reduction 40 to 80 ms → target below 25 ms (estimate from the M-0122 criterion) | medium: spawn order visible to player | P0 |
| `opts-bevy-instancing` | `OPTS_INSTANCING` switch, bake by `(material, cell, tile)` into one mesh (`bake.rs:18-95`), pool keyed by `(u64,u64)` (`pool.rs:25-26`) | static scenery entity count | productise merge; content-hash pool keys (N4) | CPU per frame −16 to 18 % (measured, `instancing-research.md:16`) | culling granularity; memory | P1 |
| `opts-bevy-ground` | per-pixel CPU compose, `vec!` per call (`compose.rs:20-45`), BC decode (`bc.rs`) | ground texture per tile on the frame path | move to pool; SIMD over RGBA rows | unknown; bench needed | none significant | P1 |
| `opts-bevy-core` | shared Bevy helpers (header only) | n/a | none | none | none | P2 |
| `opts-bevy-moon-material` | material for the moon disc (header only) | one entity | none | none | none | P2 |
| `opts-bevy-season` | season state from variables (header only) | per-frame state, small | none | none | none | P2 |
| `opts-bevy-bus-stops` | bus stop entity placement (header only) | per-tile | include in spawn budget | none measured | none | P2 |
| `opts-bevy-texture-sentinel` | benchmark-only missing-texture sentinel | none in game | none | none | none | P2 |
| `opts-main-camera` | marker component | none | none | none | none | P2 |
| `opts-ambient-occlusion` | `graphics.ao` setting, off by default | GPU pass | pending AO branch (OPTS-132 to 135) | not measurable yet | visual | P2 |
| `opts-anti-alias` | `graphics.aa` setting (`off`, `msaa4`, ...) | GPU pass | none beyond the setting | GPU-bound effect is small (2 to 4 ms GPU total, `lod-culling.md:112-116`) | none | P2 |
| `opts-light-quality` | governor and ladder (`ladder_preset`) for lights and mirrors | mirror cost | the mirror decision (P0 item 4); temporal reuse (N7) | 9 ms at two mirrors (measured) | visual | P0 |
| `opts-light-quality-core` | Bevy-free ladder logic | none | none | none | none | P2 |
| `opts-exhaust` | puffs for the nearest vehicles (M-0117) | per-frame particles for N vehicles | pool particles; limit N by budget | not measured | visual | P2 |
| `opts-tree-foliage` | classifies objects as foliage by texture name | load time | cache the classification (N4) | not measured | none | P2 |
| `opts-vehicle-script-texture` | dynamic script textures of vehicles | per-frame texture write for scripted panels | write only when a script changes a pixel | not measured | none | P2 |
| `opts-script-canvas` | CPU canvas for `[scripttexture]` | per-frame pixel writes | dirty rectangles | not measured | none | P2 |
| `opts-minimap-zoom-canvas` | RGBA8 pixel buffer for the mini map | per-frame buffer | dirty rectangles; incremental | not measured | none | P2 |
| `opts-scene-trace` | records which mesh is placed where (M-0087) | diagnostic | keep off the hot path | none | none | P2 |
| `opts-road-surf` | fine unevenness from `.surf` bitmaps (M-0146) | load time | derived-data cache (N4) | not measured | none | P2 |
| `opts-repaints` | repaint discovery for the vehicle selection tab | UI, not per frame | none | none | none | P2 |
| `opts-position-tag` | position for log messages | none | none | none | none | P2 |
| `opts-gui` | Material Design 3 widgets on Bevy | UI layout per frame | retained layout; dirty flags | not measured | UI behaviour | P2 |

### 3.2 World load, streaming and spatial data

| Crate | now | hot | proposal | gain | risk | pri |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `opts-world-load` | synchronous build of one tile per frame; `WorldLoadJob` with many `HashMap`s (`load_job.rs:72-120`) | tile build, object spawn, ground, traffic setup | per-frame entity budget (P0 item 3); command-buffer batches (N6) | spike reduction (see item 3) | determinism of spawn order must stay | P0 |
| `opts-tile-loading` | how much of the map stays resident (TileMode) | residency decision | none beyond the budget | none | none | P2 |
| `opts-stream-budget` | frame-budget and priority helpers (`policy`, `order`, `cap`, `spread`) | streaming order | becomes the budget ledger (N1) | depends on N1 | policy tuning | P0 |
| `opts-world-session` | resolved content paths and menu request | none | none | none | none | P2 |
| `opts-world-stats` | counters and camera parameters | diagnostic | none | none | none | P2 |
| `opts-ground-height` | ground index of resident tiles (`index.rs:16`) | per-frame ground probe for vehicles | cache per-vehicle last cell; SIMD batch probes (C5) | not measured | none | P1 |
| `opts-terrain-core` | tile height grid, `EdgeIndex`, `TriIndex` (`align/index.rs`, `cut/index.rs:11`) | terrain carve at load | spatial hash over edges (exists); check build cost | not measured | none | P2 |
| `opts-attachments` | `SplineIndex` (`index.rs:9`) | attachment placement at load | none | none | none | P2 |
| `opts-collision` | `ColliderGrid<K>` as `HashMap<(i32,i32), Vec<…>>` (`grid.rs:10-12`) | static collision queries | flat cell arrays (CSR) for static scenery (N8 family) | not measured | none | P1 |
| `opts-spatial-zones` | tunnel and zone membership for the player and camera | per-frame test | none | none | none | P2 |
| `opts-spatial-zones-core` | Bevy-free membership | per-frame test | none | none | none | P2 |
| `opts-spatial-zones-model` | zone data | load | none | none | none | P2 |
| `opts-consist-plan` | file plan for consists | load | none | none | none | P2 |
| `opts-session-vehicles` | session registry types | per-spawn | none | none | none | P2 |
| `opts-rail-state` | rail-bound vehicle state | per-frame state | none | none | none | P2 |

### 3.3 Simulation core and AI

| Crate | now | hot | proposal | gain | risk | pri |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `opts-sim` | f32 physics for axles, chassis, brakes, drivetrain (`vehicle/step.rs:50`, `chassis.rs:108`); f64 for trailers (`trailer.rs:138`, `DVec2`); `Vec` per vehicle | per-vehicle step at 64 Hz | struct-of-arrays for multi-vehicle batches; SIMD across axles (C5); script tape (N3) | not measured; the physics bench exists | determinism across ISA (FMA) | P1 |
| `opts-sim-passengers` | passenger model per vehicle | per-step | keep off the hot path | not measured | none | P2 |
| `opts-sim-passenger-model` | passenger data and graph | load | none | none | none | P2 |
| `opts-sim-pedestrian` | pedestrian net and gait (not read in depth) | per-frame walkers | SoA for walkers; spatial hash for neighbours | not measured | none | P1 |
| `opts-sim-rail` | rail-bound vehicles | per-step | none | none | none | P2 |
| `opts-kinematic` | cheap acceleration model for AI vehicles (M-0103) | per-AI step | keep; it is the cheap path | none | none | P2 |
| `opts-car-following` | IDM, pure function (`lib.rs:142`) | per AI agent per step | SoA batch over lanes (see 5, N2) | part of traffic P0 | none | P0 |
| `opts-vehicle-traits` | from vehicle file to driving traits | load | none | none | none | P2 |
| `opts-vehicle-gears` | stand-in gear model for AI | per-step | none | none | none | P2 |
| `opts-scripted-drive` | planner for near-vehicle drive (M-0103) | per-step | none | none | none | P2 |
| `opts-signals` | traffic-light programs | per-step | none | none | none | P2 |
| `opts-pedestrian-rules` | rules for the footpath network | load and step | none | none | none | P2 |
| `opts-passenger-spec` | passenger specs | load | none | none | none | P2 |
| `opts-in-game-types` | ECS components and resources for the session | per-frame access | none | none | none | P2 |
| `opts-traffic` | `TrafficWorld` with `Vec<Agent>`, `retain` (`obstacles.rs:140`), `HashMap` by lane | per-step over all agents | P0 item 2 | estimate: the leader and phantom passes dominate with many agents (not measured) | determinism of lane order | P0 |
| `opts-traffic-lanes` | lane graph (`petgraph`) | path queries | CSR graph with precomputed arc-length tables (C1) | estimate | none | P1 |
| `opts-traffic-density` | lane density model | load | none | none | none | P2 |
| `opts-traffic-schedule` | timetable | per-frame clock lookup | none | none | none | P2 |
| `opts-traffic-weather` | grip and visibility for AI drivers | per-step | none | none | none | P2 |
| `opts-challenge` | facade over the challenge model | none | none | none | none | P2 |
| `opts-challenge-model` | rules, challenge, scoring model | none | none | none | none | P2 |
| `opts-challenge-scorer` | scorer fed by runs | per-run | none | none | none | P2 |

### 3.4 OMSI readers and data model

| Crate | now | hot | proposal | gain | risk | pri |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `opts-omsi` | leaf adapter, all legacy readers | every file | zero-copy views (C2) | see P0 item 9 | clean-room: no content in the repo | P2 |
| `opts-omsi-binary` | binary mesh readers over a `Cursor` (`cursor.rs:52-60`) | every `.o3d` | borrowed slices for payloads (`chunks.rs:132` copies) | small; estimate | the keyed path is about 4× the plain path (`BOARD.md`, M-0028 note) | P2 |
| `opts-omsi-reader` | `fs::read` whole file (`read.rs:32`); directory walk (`path.rs:23`) | every file | read-once buffer pool; directory index cache | cold-load time (not measured) | none | P1 |
| `opts-omsi-scan` | keyword-block scanner | text files | byte-level scanner with SIMD `memchr`-style search (novel: N5 index) | estimate | none | P2 |
| `opts-omsi-text` | text readers | per file | shared with scan | estimate | none | P2 |
| `opts-omsi-map` | map readers | every tile | index sidecar (N5) | estimate | none | P1 |
| `opts-omsi-scenery` | scenery readers | every object | index sidecar (N5) | estimate | none | P2 |
| `opts-omsi-vehicles` | vehicle readers | vehicle load | none | none | none | P2 |
| `opts-omsi-ailist`, `opts-omsi-amf`, `opts-omsi-dat`, `opts-omsi-html`, `opts-omsi-ipr`, `opts-omsi-itx`, `opts-omsi-kennz`, `opts-omsi-kyb`, `opts-omsi-ocu`, `opts-omsi-off`, `opts-omsi-olf`, `opts-omsi-oop`, `opts-omsi-rdy`, `opts-omsi-rra`, `opts-omsi-sichtbar`, `opts-omsi-sound`, `opts-omsi-timetable`, `opts-omsi-weather`, `opts-omsi-xsli` | format readers (headers only) | per file | none beyond the shared reader | none | none | P2 |
| `opts-types` | geometry and tile-grid types | everywhere | none | none | none | P2 |
| `opts-importer` | OMSI output into `opts-model` | load | none | none | none | P2 |
| `opts-model` | native content model and TOML | load | binary cache of the native model (N4) | estimate | none | P2 |
| `opts-edit` | editor document layer | editor only | none | none | none | P2 |
| `opts-catalogue` | scans OMSI folders with rayon (`scan.rs:5`, `extract.rs:10`, `extract/maps.rs:5`, `extract/files.rs:8`) | catalogue build | keep rayon; add incremental scan keyed by mtime and hash (N4) | estimate | determinism of output order (already sorted?) not checked | P1 |
| `opts-catalogue-service` | background discovery with SQLite | menu | none | none | none | P2 |
| `opts-steam` | Steam library discovery, VDF | start-up | none | none | none | P2 |
| `opts-vdf` | VDF tokenizer and parser | start-up | none | none | none | P2 |
| `opts-wav` | RIFF walk and decode to interleaved `f32` | sound load | decode on the pool | estimate | none | P2 |
| `opts-core` | temporary facade, no code | none | none; do not add code | none | none | P2 |
| `opts-l10n` | Fluent-subset parser and packs | start-up | none | none | none | P2 |
| `opts-settings-io` | settings file and SQLite | start-up, save | none | none | none | P2 |
| `opts-theme-files` | RON theme files | start-up | none | none | none | P2 |

### 3.5 Audio

| Crate | now | hot | proposal | gain | risk | pri |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `opts-audio` | decoded clips in `Arc<[f32]>` (`clip.rs:18`); `Vec<EmitterLevel>` per call (`engine.rs:56`) | per-frame emitter levels | reuse the level buffer; spatial bucketing of emitters | not measured; audio is not in the profile | none | P2 |
| `opts-audio-curves` | pure gain curves | per-emitter | precomputed LUT | negligible | none | P2 |

### 3.6 Shell, UI, tools and the rest

| Crate | now | hot | proposal | gain | risk | pri |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `opts-game` | orchestration; 20 files use threads or tasks; `std::thread::spawn` in `audio_content.rs:141`, `hardware/mod.rs:85`; `IoTaskPool` for thumbnails and livery | start-up, menus | one pool policy (N8 family) | start-up time | none | P1 |
| `opts-game-state`, `opts-game-settings`, `opts-in-game-types` | state types | none | none | none | none | P2 |
| `opts-app-args` | parsed command line resource | none | none | none | none | P2 |
| `opts-cli` | JSON-RPC client; the server side lives in `opts-bevy/src/control` | remote control | none | none | none | P2 |
| `opts-tools` | developer CLI | none | none | none | none | P2 |
| `opts-debugger` | developer toolkit | none | none | none | none | P2 |
| `opts-benchmark` | Criterion benches (`parsers`, `physics`, `meshes`, `splines`, `xfiles`, `configs`) and the scenery supervisor with `std::thread::spawn` (`scenery/supervisor/pool/spawn.rs:53`) | measurement | extend (section 7) | none | none | P1 |
| `opts-logging` | structured logging, non-blocking writers | every log line | keep the non-blocking writer; check the level filter cost | not measured | none | P2 |
| `opts-hardware` | probe with `available_parallelism` and `System::physical_core_count` (`probe/system.rs:68-80`) | start-up | feed the in-flight limits (P0 item 6) | none | none | P1 |
| `opts-map-advice` | load profile and heuristics | advice | none | none | none | P2 |
| `opts-holidays` | holiday calendar | per-day | none | none | none | P2 |
| `opts-load-problem`, `opts-save-error` | error types | none | none | none | none | P2 |
| `opts-fleet-number` | fleet number string | none | none | none | none | P2 |
| `opts-mesh-dir` | vehicle mesh folder | none | none | none | none | P2 |
| `opts-shell-calendar`, `opts-shell-dialog`, `opts-shell-icons`, `opts-shell-keys`, `opts-shell-keys-help`, `opts-shell-nav` | shell UI | none | none | none | none | P2 |
| `opts-hud-keys`, `opts-hud-widgets` | HUD vocabulary | per-frame HUD | cache layout per slot value | not measured | none | P2 |
| `opts-notification` | toasts and banners | none | none | none | none | P2 |
| `opts-debounce` | trailing debounce of file events | hot reload | none | none | none | P2 |
| `opts-pause-report` | report dialog state | none | none | none | none | P2 |
| `opts-new-game-types` | plan-a-drive types | menu | none | none | none | P2 |

### 3.7 Coverage note

Crates read in code: `opts-bevy` (coordinator, load paths, control server), `opts-world-load` (load job), `opts-traffic` (step, leader, obstacles), `opts-collision` (grid), `opts-bevy-ground` (compose), `opts-bevy-instancing` (bake, pool, lib), `opts-sim` (step signatures), `opts-omsi-reader` and `opts-omsi-binary` (read and cursor), `opts-audio` (clip and engine), `opts-bevy` texture cache, `opts-catalogue` (rayon use). Every other crate was classified from its header and its dependency list. The table rows marked P2 with "none" are header-level judgements, not code reads.

---

## 4. Paradigm catalogue (standard paradigms, where they apply here)

1. **Data-oriented layout (SoA).** Traffic agents: the leader and IDM passes read speed, position and length only; split those into columns (`opts-traffic/src/agent.rs`). Pedestrians: the same (`opts-sim-pedestrian`). Vehicle axles: `opts-sim/src/vehicle/axle.rs`, batched over vehicles only when there are many.
2. **AoSoA / SIMD across lanes.** IDM over 8 agents at once with AVX2 (`opts-car-following/src/lib.rs:142`). Requires a determinism check (section 8).
3. **Arena and bump allocation.** Per-step scratch (the `looks`, `signal`, `held`, `accels` vectors in `agent/step.rs:26-41`). Use a per-step arena with `bumpalo`-style reset (not in the dependency list) or a `Vec` owned by the world and cleared each step.
4. **Job graph.** Tile build as a graph: parse (pool), decode (pool), compose (pool), spawn (frame, budgeted). Today parse is the only pooled stage (`map_stream/coordinator.rs:118-125`).
5. **Work stealing.** Bevy's task pools already steal. Do not add rayon inside Bevy systems without a determinism plan.
6. **SIMD via `std::simd` or intrinsics.** Ground composition (`compose.rs:20-45`), BC decode, glass premultiply (`crates/opts-bevy/src/glass/premultiply.rs`). `unsafe_code = "deny"` in `Cargo.toml` `[workspace.lints.rust]` rules out intrinsics without a decision (section 8).
7. **Streaming I/O.** Replace whole-file reads with chunked or memory-mapped reads for large `.map` and `.o3d` files. `io_uring` is not warranted: the loader issues few, sequential, small reads (estimate).
8. **Zero-copy parsing.** Borrowed slices in `opts-omsi-binary` (`chunks.rs:132` copies the bone payload) and in the text scanner (`opts-omsi-scan`).
9. **Persistent and derived data caches.** The DXT chain cache is the model (`chain_cache.rs`). Extend it to other derived products (novel N4).
10. **Lock-free queues.** The coordinator's `VecDeque` plus `HashMap` is single-threaded (`coordinator.rs`) and needs no lock-free structure. Lock-free only if a second producer appears.
11. **Batching and instancing.** Bevy batches opaque and mask meshes automatically (7 to 11 multi-draw calls per scene, `instancing-research.md:13`). The gap is entity count (`instancing-research.md:57`). Static merging is the answer.
12. **LOD and impostors.** Trees and far scenery (`lod-culling.md:80-92` covers terrain LOD). Impostors for distant trees are a standard option (not in the code).
13. **Temporal reprojection.** Already used by Bevy for some effects; for mirrors it is novel here (N7).
14. **Frame budgeting.** Exists as a streaming budget of 8 ms (`hybrid-streaming.md:65`). Its use across systems is what N1 generalises.
15. **GPU-driven rendering.** Bevy's `GpuPreprocessingMode::Culling` is on when the device supports it (`instancing-research.md:46`). Custom GPU-driven culling is not recommended until a measurement shows the CPU extraction is the limit and not the submission (section 6, C6).

---

## 5. Novel paradigms

Each paradigm has a name, a definition, a sketch on an OPTS subsystem, the expected benefit, a falsification test and the main risk.

### N1. Frame work-budget ledger

**Definition.** Every system that can spawn or compute work registers a *cost class* with a per-frame budget in microseconds, derived from a measured frame time target (16.7 ms at 60 Hz). The ledger records the actual cost of each unit of work (tile spawn, traffic step, ground compose) and sets the next frame's quota from the measured p90 of the last N frames. A unit that does not fit is queued, not dropped.

**Sketch.** Extend `opts-stream-budget` (`cap.rs`, `frame.rs`) into a ledger: `Ledger { quota_us: [f32; K], spent_us: [f32; K] }`, filled from `Time` and the `render.stats` timing. Tile build (`world-load/src/tile_build.rs`) and object spawn draw from the ledger. The existing 8 ms budget (`hybrid-streaming.md:65`) becomes the first entry.

**Expected benefit.** Removes the 40 to 80 ms spawn spikes (`performance-profiling.md:33-36`) by splitting them across frames. Estimate: p99 frame time below 25 ms during tile streaming, from the measured 40 to 80 ms.

**Falsify.** Record p99 and max frame time over a 60-second drive on the Spandau route, with and without the ledger, on an idle machine, five repetitions each. Also record the time to the last tile. The ledger is falsified if p99 does not fall or if time to the last tile grows by more than 30 % (a threshold to be set by the owner).

**Risk.** Spawn order is visible (a tile pops in later). The ledger must keep the deterministic order of `opts-stream-budget/src/order.rs`.

### N2. Snapshot-then-commit traffic phases

**Definition.** Each traffic step reads an immutable snapshot of every agent (positions, speeds, lanes) into flat arrays, computes all new states from the snapshot into a second array, and commits the second array in one pass. No phase reads a value written earlier in the same step. This makes the per-agent computation order-free, so it can be partitioned across threads with a fixed partition and a fixed reduction order, and the result is bit-identical for any thread count.

**Sketch.** The current step already snapshots `by_lane` and `looks` (`agent/step.rs:19-27`), but `lane_change_pass` and `advance_lanes` mutate state in between (`step.rs:20`, `:55`). Move lane changes into a commit phase after the IDM pass. Partition agents by lane (each lane's agents are a contiguous slice in a sorted array) across 8 workers.

**Expected benefit.** With 8 workers and the per-lane partition, the IDM pass scales with the lane count. Estimate: 3× to 5× on the agent pass at 5k agents on 8 cores (estimate, large uncertainty; the memory layout is the limit).

**Falsify.** Output of the traffic bench (100 steps, 5k agents, fixed seed) is bit-identical across 1, 2, 4 and 8 workers (a hash of the final state). If the hashes differ, or the speed-up is below 2× at 8 workers, the paradigm is falsified.

**Risk.** Lane changes depend on neighbours; the snapshot semantics change behaviour, which needs replays to confirm (`determinism-replays.md` is still a stub).

### N3. Script-tape compilation per vehicle class

**Definition.** The OMSI vehicle script (the `.osc` scripts the simulator interprets) is compiled once per vehicle class into a flat tape of typed operations over a columnar state block, and the interpreter is monomorphised per class through const generics or generated match arms. Operands are resolved to indices at compile time, so the per-step cost is a tight loop over the tape with no hash lookups.

**Sketch.** The script VM lives in `opts-sim/src/script/` (`inputs.rs` and the rest). Replace name lookups with indices at load time; store variables in a `Vec<f32>` per vehicle; generate one specialised `step` per vehicle class. Vehicle classes: bus, tram, truck, car (`opts-vehicle-traits` already groups them).

**Expected benefit.** Estimate: the script step drops from tens of nanoseconds per operation to a few. The script step itself is not in the profile (`performance-profiling.md` lists `vehicle_animation_system` at 0.2 ms, `:34`), so the benefit is for many vehicles, not the current single one.

**Falsify.** A script bench of 1,000 vehicles stepped 1,000 times, comparing the current interpreter and the tape, with identical variable outputs. Falsified if the tape is not at least 3× faster, or if outputs differ.

**Risk.** The OMSI script semantics must match exactly. Clean-room rules apply: infer behaviour from the scripts in prose only (CLAUDE.md section 8); do not paste script text into the repository.

### N4. Content-addressed derived-data store

**Definition.** Every derived product (a merged instancing mesh, a composed ground texture, a premultiplied glass texture, a classified foliage flag, a parsed native model) is stored under a key that is the SHA-256 of its inputs and the generator version. Products are shared across maps: two maps that contain the same tree model share one entry.

**Sketch.** Generalise `opts-bevy/src/texture/chain_cache.rs` (key: SHA-256 of format, size and level-0 bytes plus generator version; atomic rename; 4 GiB LRU, `BOARD.md:135`). Add a store trait in `opts-model` or a new L1 crate (C4).

**Expected benefit.** Warm loads: the DXT chain on Köln goes from about 4 s cold to 0.2 s warm (`BOARD.md:320`). Estimate for other products: a similar ratio on the reference maps, which is not yet measured for the two other maps.

**Falsify.** Cold and warm load time of the three reference maps with the store on and off. Falsified if the warm load is not at least 2× faster on two of the three maps.

**Risk.** Cache size and disk writes on the NVMe; cache invalidation when the generator changes; clean-room: the cache lives under the user cache directory and must not be shipped with OMSI derived assets.

### N5. Index sidecar: zero-parse record views

**Definition.** The first load of an OMSI file writes a small index sidecar: the byte offsets of every record, keyed by the file's content hash. Later loads map the file read-only and create typed record views from the offsets without parsing the text. Only records that are actually used are materialised.

**Sketch.** `opts-omsi-scan` already finds keyword blocks (`crates/opts-omsi-scan/src`). Store its block offsets in the N4 store (not a new format). The map reader (`opts-omsi-map`) then parses only the tile being built.

**Expected benefit.** For a tile of which only part is used (the rest is out of range), parse work drops in proportion. Estimate: 2× to 5× on text-heavy tiles; not measured.

**Falsify.** Parse time of `tile_*.map` with and without the index, on the parser bench and on Köln. Falsified if the index is not at least 2× faster for the used records, or if the index costs more to build than it saves in the first run.

**Risk.** Reading the file from the store needs `unsafe` for memory mapping, which the workspace lint denies (section 8). A safe variant reads into a reused buffer.

### N6. Pre-serialised spawn batches

**Definition.** Tile objects are described as a flat, serialised spawn batch (transform, mesh handle index, material index, flags) built on the pool. The frame thread applies the batch with one `World` extension call per tile, instead of one `Commands` call per part.

**Sketch.** `opts-world-load/src/tile_build.rs` builds the spawn list on the frame thread today. Produce a `SpawnBatch` on the pool from parsed records (`map_stream`), then apply it in chunks of about 500 entities (the figure from `performance-profiling.md:40`).

**Expected benefit.** Lower frame-thread time per entity. Estimate: the apply step drops to a fraction of the current cost; not measured.

**Falsify.** Frame-thread time of a tile spawn on Spandau, measured with the `profile` layer, with and without the batch. Falsified if the apply time per 1,000 entities does not fall by at least 40 %.

**Risk.** Handle indices must be stable across the batch; the spawn order must stay deterministic.

### N7. Mirror image reprojection

**Definition.** A mirror camera's image changes slowly for a stationary or slowly moving player. Render the mirror at a low rate, and in between reproject the last mirror image onto the mirror plane using the player's movement since the last render. The main camera pays nothing extra.

**Sketch.** The mirror path is in `opts-light-quality` and the Bevy camera setup (`lod-culling.md:106-133`). A reprojection pass in a custom material or render node samples the stored mirror texture with a plane-based correction.

**Expected benefit.** Replaces the 4.5 ms per mirror at rate 2 (`lod-culling.md:122-124`) with a reprojection cost; estimate: under 0.5 ms per frame.

**Falsify.** Frame CPU with two mirrors at rate 1 versus rate 2 versus reprojection, plus a visual diff against a full-rate reference at a fixed pose sequence. Falsified if the visual diff exceeds the noise floor of the shadow tests, or if the reprojected image shows a visible lag (the docs say a stale mirror "reads as a bug", `lod-culling.md:129`).

**Risk.** The visible artefact. This paradigm needs the owner's approval because it changes what the player sees.

### N8. Arc-length lookup tables for lane geometry

**Definition.** Each lane polyline gets a precomputed table of cumulative arc length at each vertex, plus a fixed-step sample table (1 m). A point at arc length `s` is then one indexed lookup and one linear interpolation, instead of a segment search per call.

**Sketch.** `opts-traffic-lanes` lane geometry; `point_at` is called inside `blocked_by_obstacle` and `add_phantoms` (`obstacles.rs:57-68`, `:88-112`) once per metre per agent per obstacle.

**Expected benefit.** The obstacle pass drops from a per-metre segment search to an index. Estimate: 5× to 20× on that pass, since the search cost is per call.

**Falsify.** The obstacle bench (new, section 7) with 50 obstacles and 5k agents, with and without the table; outputs must agree to 1e-9 m. Falsified if the speed-up is below 3×.

**Risk.** Memory: one table per lane (estimate: a few kB per lane, to be measured on the three maps).

### N9. Per-vehicle-class specialised collision grids

**Definition.** Static scenery collision and dynamic traffic queries use separate grids: static scenery in a read-only CSR (compressed sparse row) grid built once per tile, traffic in a grid rebuilt per step with a generation counter instead of clearing. Per class (cars, lorries, trams) the cell size is tuned to the class's footprint.

**Sketch.** `opts-collision/src/grid.rs:10-12` uses a `HashMap` of `Vec` per cell. A CSR grid replaces it for static data (C1 family).

**Expected benefit.** Estimate: fewer allocations and cache misses per query; not measured.

**Falsify.** Collision query bench at 10k static boxes with the two layouts; falsified if the CSR grid is not at least 1.5× faster per query.

**Risk.** Rebuild cost per tile load.

---

## 6. New-crate proposals

Each proposal names the dependency or in-house code it replaces, the layer (CONTRIBUTING.md: L0 logging, L1 types, L2 engine-agnostic, L3 executables), the target, the measurement, and the decision needed (ADR under `docs/decisions/`; the next free number is **0065**, the directory ends at 0064).

### C1. `opts-spatial-lanes` (L2)

- **Purpose.** A lane-segment bucket grid with arc-length tables (N8) and a CSR layout for static collision (N9).
- **Replaces.** The linear scans in `opts-traffic/src/agent/gaps.rs:38`, `obstacles.rs:57-68` and `:88-92`, and the `HashMap` grid in `opts-collision/src/grid.rs:10-12`.
- **Layer.** L2, no Bevy.
- **Target.** Obstacle pass at 5k agents and 50 obstacles below 1 ms per step (estimate; to be set from the bench baseline).
- **Measurement.** New Criterion bench in `opts-benchmark/benches/traffic.rs`; compare by `scripts/bench_compare.py` (5 % threshold, non-overlapping intervals).
- **Decision.** ADR 0065. Dependency-free; no new external crate.

### C2. `opts-omsi-view` (L1)

- **Purpose.** Zero-copy record views and the index sidecar (N5).
- **Replaces.** `std::fs::read` (`opts-omsi-reader/src/read.rs:32`), the copy at `opts-omsi-binary/src/formats/o3d/chunks.rs:132`, and the whole-file parse in `opts-bevy/src/map_stream/parse.rs:28`.
- **Layer.** L1; file access stays in the reader crate, as the layer rules require.
- **Target.** Parse time per tile below half the current figure on Köln, to be measured. Estimate only.
- **Measurement.** `parsers.rs` bench; cold load of three maps.
- **Decision.** ADR 0066. Memory mapping needs `unsafe`, which `[workspace.lints.rust] unsafe_code = "deny"` forbids. The owner must choose: a narrow, reviewed `unsafe` exception in one crate, or a safe reader with a reused buffer. My recommendation is the safe reader first.

### C3. `opts-derived` (L1)

- **Purpose.** The content-addressed store (N4), generalising `chain_cache`.
- **Replaces.** Ad hoc caches: `ContentCache` `HashMap`s without eviction (`opts-bevy/src/model/cache.rs:30-45`), and the per-process caches in `opts-world-load`.
- **Layer.** L1 (types and the store trait); the file store stays in `opts-bevy`, or moves to a small L1 module.
- **Target.** Warm load of each reference map at least 2× faster than cold (N4).
- **Measurement.** Cold and warm load times on the three reference maps (`BOARD.md:320`).
- **Decision.** ADR 0067. Needs a rule for cache size and for clean-room (the cache is local and never shipped).

### C4. `opts-frame-ledger` (L2)

- **Purpose.** The work-budget ledger (N1).
- **Replaces.** The fixed 8 ms `streaming_budget_ms` and the one-tile-per-frame rule (`load_job.rs:90-91`), generalised across systems.
- **Layer.** L2 (plain data and policy, no Bevy). A thin Bevy adapter sits in `opts-bevy`.
- **Target.** p99 frame time below 25 ms during streaming (estimate, from the M-0122 criterion).
- **Measurement.** Drive protocol in section 7.
- **Decision.** ADR 0068. Could be an extension of `opts-stream-budget` instead of a new crate; the owner decides.

### C5. `opts-simd-math` (L1)

- **Purpose.** Batched IDM and ground probes over 8 lanes with AVX2 or `std::simd`, with a scalar reference that the tests compare against.
- **Replaces.** Scalar paths in `opts-car-following/src/lib.rs:142` and the ground probes in `opts-ground-height`.
- **Layer.** L1 (pure math).
- **Target.** Estimate: 2× to 4× on the batched path. To be measured.
- **Measurement.** Criterion, with AVX2 and AVX-512 builds (section 2.2 assumption on frequency).
- **Risk.** `unsafe` for intrinsics (workspace lint), and FMA changes floating-point results across ISAs, which breaks bit-exact replay. Use `std::simd` on stable only when it is stable, or keep the scalar path as the reference. Decision: ADR 0069.

### C6. `opts-gpu-cull` (L2/L3), not recommended yet

- **Purpose.** Custom GPU-driven culling of tile instance lists.
- **Replaces.** Nothing today; Bevy's preprocessing already culls on the GPU (`instancing-research.md:46`).
- **Layer.** L3 (Bevy-facing).
- **Target.** Only if `render.stats` shows the extraction and CPU visibility passes as the limit (`lod-culling.md:122-124`, five passes over 34,000 entities per view).
- **Measurement.** Extraction time share in the `profile` layer.
- **Decision.** Not proposed for now; revisit after P0 items 3 and 5. Listed for completeness and to say why it is deferred.

---

## 7. Measurement plan

### 7.1 Existing benchmarks and tools

- `opts-benchmark/benches/parsers.rs`, `physics.rs`, `meshes.rs`, `splines.rs`, `xfiles.rs`, `configs.rs`: Criterion, synthetic input (`BOARD.md:361`, M-0028 done).
- `scripts/bench_compare.py`: compares two Criterion runs (slope estimate, 5 % threshold, non-overlapping intervals; `BOARD.md:361`). Not a CI gate: a run under load differed by up to 53 %.
- `scripts/instancing-bench.sh` and `scripts/shadow-cull-bench.sh`: named in the research and the LOD notes (`instancing-research.md:146`, `lod-culling.md:108`).
- `render.stats` control command: frame times, batch counts and CPU per frame (`instancing-research.md:71`). `OPTS_RENDER_DIAG=1` adds GPU time per pass.
- The `profile` feature layer: 40 systems by summed time and 40 by worst run every 15 s (`performance-profiling.md:24`).

### 7.2 New benches needed

1. `traffic.rs`: `TrafficWorld::step` at 1k, 5k and 10k agents, 50 obstacles, a fixed seed. Records the hash of the final state (determinism, N2).
2. `compose.rs`: `compose_tile_ground` at 256 and 512 pixels, 4 layers.
3. `coordinator.rs`: `request` and `poll` at 100, 1,000 and 5,000 queued tiles (the quadratic `is_known`).
4. `spawn.rs`: tile spawn entity count versus frame-thread time (N6).
5. `script.rs`: script step for 1,000 vehicles (N3, when it exists).

### 7.3 Frame-time and load-time protocol

- **Idle check.** Load average below 2 on 16 threads for 60 seconds before each run; abort the run otherwise. Record `uptime` and the other session's lock state (`game.lock`, `heavy.lock`) in the report.
- **Frame time.** Fixed quality (`graphics.light_quality_mode = custom` with fixed counts, as in the LOD notes). Five repetitions. A fixed route on Spandau and on Bad Hügelsdorf. Report average, median, p99 and 1 % low from `render.stats`.
- **Load time.** Cold: clear the derived-data cache and the OS page cache (`echo 3 > /proc/sys/vm/drop_caches` needs root; if unavailable, record the limitation). Warm: second run. Three reference maps.
- **Rule.** A change counts only when outside the run-to-run spread on five repetitions (the rule the M-0122 run used, `BOARD.md:117`).

### 7.4 What "absolute maximum" means as a testable target

| Subsystem | Target | Basis |
| :--- | :--- | :--- |
| Frame | p99 below 25 ms and average below 16.7 ms at 60 fps in a drive | M-0122 criterion (`BOARD.md:117`) |
| Tile spawn | no frame above 25 ms from spawn | N1 target (estimate from the 40 to 80 ms record) |
| Simulation step | each 64 Hz step below 15.6 ms (1/64 s), with the traffic step included | the fixed step (`app.rs:88`) |
| Traffic | 10k agents at 64 Hz on 8 workers, bit-identical to 1 worker | N2 (estimate) |
| Load, cold | Köln cold below 4 s; the two other maps to be measured | `BOARD.md:320` |
| Load, warm | Köln warm below 0.2 s | `BOARD.md:135` |
| Mirror cost | two mirrors below 5 ms of frame CPU on Spandau | option 1 and N7 (estimate; the current figure is 9 ms, `lod-culling.md:122-124`) |

Targets marked "estimate" are proposals for the owner to confirm, not measured baselines.

---

## 8. Risks and non-goals

- **Determinism.** The simulation must stay reproducible. `determinism-replays.md` is a stub (`docs/src/architecture/determinism-replays.md:8`), so the rules are not yet written. The workspace comment warns to use rayon carefully to keep determinism (`Cargo.toml`, the `rayon` line). The fixed step is 64 Hz by default and clamped at 20 to 1000 Hz (`opts-game/src/app.rs:88`). Any change to order (N2, N6, SIMD in C5) must pass a bit-equality test across thread counts and across ISA paths. FMA contraction changes float results, so the scalar path stays the reference.
- **`unsafe` is denied** by `[workspace.lints.rust] unsafe_code = "deny"`. Memory mapping (C2) and intrinsics (C5) need an explicit, reviewed exception or a safe alternative. This is an owner decision.
- **Clean-room.** Derived data (N4, N5, C2) must not hold OMSI assets in the repository, and must not copy script text into code (CLAUDE.md section 8, ADR-0002). Caches stay local.
- **Layer rules.** New crates follow CONTRIBUTING.md: L2 crates may not depend on Bevy; `opts-omsi` and `opts-model` must not depend on each other.
- **File size.** Source files at most 150 code lines and functions at most 80 (CLAUDE.md section 9; `scripts/structure_audit.py`). The traffic rewrite (P0 item 2) will split `agent/step.rs`; grep the audit allow-lists (`docs/dev/structure-known.txt`, `docs/dev/function-known.txt`) when moving code (CLAUDE.md section 10).
- **Non-goals.** No custom allocator, job scheduler, or GPU culling layer now (C6 is deferred; a global allocator is a P1 measurement, not a commitment). No change to the rendering of the player's picture without owner approval (N7, the mirror ladder). No change to OMSI behaviour in the name of speed (N3 must match the scripts exactly).
- **Measurement risk.** The machine is shared; load averages of 20 to 80 have been recorded (`instancing-research.md:19`). Any number taken on a loaded machine is not evidence (CLAUDE.md section 5).

---

## 9. Open questions for the owner

1. Is an approved mirror-cost change acceptable: halve mirror refresh from ladder level 1 or 2 (option 1, `lod-culling.md:122-124`), or keep the current ladder?
2. May the streaming budget be generalised into a frame ledger across systems (N1, C4), and is a visible spawn delay (a tile popping in later) acceptable?
3. Is `unsafe` allowed in one reviewed crate for memory mapping and SIMD (C2, C5), or must the work stay safe?
4. Should static merging (instancing layer c) be productised as a setting now (P1 item 5), given its culling risks?
5. Is ADR 0065 for the traffic index approved, and should `opts-spatial-lanes` be a new crate or a module of `opts-traffic-lanes`?
6. Which approximate figure is the frame target for 60 fps versus 30 fps on the lower settings?
7. Are the two other reference maps to be measured cold (P0 item 6) before any load-time decision?
8. Is a cache of derived data up to a set size (the existing 4 GiB limit, `BOARD.md:135`) acceptable across all derived products (N4)?
9. Should `determinism-replays.md` be written before N2 and C5, since both change order or float paths?
10. Is the owner willing to accept a slightly delayed picture of mirrors (N7 reprojection) to save CPU?
