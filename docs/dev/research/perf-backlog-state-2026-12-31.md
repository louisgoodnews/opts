# Performance backlog state: OPTS-159, 161, 163, 164, 165, 168 (2026-12-31)

| Metadata | Value |
| :--- | :--- |
| Scope | Desk research: code at `bc1d05c2` (this worktree), docs, git log, existing traces in docs. No cargo build or test, no game run, no OMSI data, no trace. |
| Owner decisions | Respected as recorded in the tickets (R5, R7, R9, R10, Q2, Q3, Q4, Q6, Q7, Q8, margin B). Not re-asked here. |
| Earlier notes | [decision memos 2026-12-27](decision-memos-2026-12-27.md), [spawn cost 2026-12-23](iss157-161-170-spawn-cost-2026-12-23.md), [file read and derived store 2026-12-23](iss163-175-file-read-and-derived-store-2026-12-23.md), [OPTS-163 margin 2026-12-25](iss163-margin-proposal-2026-12-25.md), [OPTS-165 2026-12-24](iss165-2026-12-24.md) |

Tags: **[V]** verified by me in this worktree (grep, file read, git log). **[D]** read second hand from a doc in the repository (not re-run). **[W]** web source, snippet level unless stated.

## 0. Summary table

| Ticket | Verdict | Next step |
| :--- | :--- | :--- |
| OPTS-159 static merging | Code landed (setting, default off). Bench not run. Evidence so far is 2 repetitions on a loaded machine. | Run the existing `scripts/instancing-bench.sh` on an idle machine, 5 repetitions, 3 scenes, off vs merge. Add the merge flush span. Owner to confirm the default. |
| OPTS-161 ground compose | Premise wrong in function name, and the measured frame cost is small. `terrain.material` is 23 % of the terrain stage and no Spandau frame exceeds 37 ms after step 2. | Split `terrain.material` into mask DDS decode versus `mask_array` resample in a trace. Only then decide. Re-scope the acceptance bench to `mask_array`. |
| OPTS-163 zero-copy read | Margin B chosen. Read sites still as described. The Chrono-overlay double read named in the note is already gone. Nothing measured. | One three-map cold trace with the read and parse spans. Stop at the ceiling check (read and parse ≥ 20 % on two maps) before any build. |
| OPTS-164 derived data | Premise holds: no store exists, chain key still uses constant `GENERATOR_VERSION = 1`. First product not chosen. | Cold cost per product from the same trace. Owner to confirm the first product (see §4). |
| OPTS-165 frame ledger | Partly stale: the first slice (entity cap, 500, streaming only) landed 2026-12-25. The 40 to 80 ms premise predates the step-2 fix. No ledger design. | Re-baseline worst frame, p99 and time-to-last-tile on current master before any ledger code. Define the time-to-last-tile metric. |
| OPTS-168 N4 store | Premise holds. Falsifier as written compares against a chain cache that is already on. | Define the falsifier with the chain cache on in both arms. Measure cold cost per product first. |

Recommended order: one measurement campaign on current master first (it serves OPTS-163, 164, 168, 165 and 161 at once), then OPTS-159 bench in the same idle window, then the decisions. No code change is recommended before the campaign. See §6.

---

## 1. Measurements that already exist (second hand unless marked)

| Source | What it measured | Conditions and limits |
| :--- | :--- | :--- |
| [D] `docs/src/architecture/streaming-performance.md` §8–§9 | Spandau flight: worst frame 166 ms at baseline, 61–81 ms after step 1, 36.9 ms after step 2; frames above 50 ms: 13, 7, 0. Terrain stage 919 ms → 471 ms over 55 tiles. | Master `547fec4`, 2026-10-18, 16-core machine, load average < 1.5, radius 1. **Predates the entity cap (`fbaab6c7`, 2026-12-25) and the prefetch change (`6efed867`, 2026-12-31).** |
| [D] same doc, §9 table | Terrain stage parts after step 2: `terrain.material` 214 ms (at most 16 ms), surfaces 160 ms (at most 19 ms), carve. "None of them makes a frame above 37 ms." | Same run. |
| [D] same doc, §4 | Aachen cold: `o3d.parts_miss` 4.5 s over about 1,100 loads, at most 62 ms each, texture about half. | Aachen is not one of the three maps named in the OPTS-163 margin plan. |
| [D] `docs/src/architecture/instancing-research.md` §6 table | Static merge vs off: process CPU per frame Spandau 19.5 → 16.0 ms (−18 %), Gladbeck 15.5 → 12.7 (−18 %), Grundorf 15.5 → 15.0 (−3 %). Load time Spandau 31 → 42 s (noisy). Transient RSS 1.1 GB once on Gladbeck. | Two repetitions per mode. The doc says the machine ran 20 to 80 load average on 16 cores and frame times are not reliable. Not the OPTS-159 acceptance protocol. |
| [D] `docs/planning/BOARD.md:320` | Köln cold about 4 s, warm 0.2 s (DXT chain cache). | Second hand. Only Köln. |
| [V] `scripts/wave-183` log | `/home/user/opts-scratch-logs/wave-183/instancing.log` is a failed build ("No space left on device"). | No data from it. |

Conclusion: there is no valid three-map cold trace and no valid OPTS-159 bench for current master. The campaign in §6 is the first real measurement.

---

## 2. Per ticket

### 2.1 OPTS-159 static merging

**What exists [V].**
- Setting `graphics.static_merging`, off by default: `crates/opts-game/src/settings_registry/static_merging.rs:1-12`; read once per load in `loading_pipeline/init.rs:48-51`; passed to `job.set_static_merging` (`opts-world-load/src/job/options.rs:14`), `ContentCache::set_static_merging` (`opts-bevy/src/model/cache.rs:80`).
- `OPTS_INSTANCING=merge` still forces merging (`merge.rs:54-57`, `lib.rs:31-35`).
- Merge flush is at tile finish: `tile_build/steps.rs:22-24` (`job.cache.merger.flush`). The `Finish` phase is exempt from the frame budget (`tile_build.rs:116`: `if b.phase != Phase::Finish && !budget.allow()`). So the whole flush of a tile lands in one frame with no budget check.
- Merge rules: blended materials are never merged (`merge.rs:72`); vertex cap 200 k per merged mesh (`merge.rs:10`).

**What was measured [D].** See §1. Two repetitions, loaded machine. The 16 to 18 % figure is CPU per frame, not frame time, on two of three scenes. The ticket's "bench on an idle machine, five repetitions, three scenes" has not been run.

**Premise check [V].** The research said "no per-frame merge work, so streaming spikes are unchanged" ([D] instancing-research §8). That is true per frame but not per tile: the flush happens in the exempt `Finish` step. The flush cost is not measured anywhere.

**Verdict.** Code is in, measurement is not. The gain on Spandau is plausible; Grundorf showed none; the load-time cost on Spandau is not yet quantified without noise.

**Smallest next step.**
1. Idle machine, `scripts/instancing-bench.sh` (exists, [V]), five repetitions, Spandau, Gladbeck, Grundorf, off versus merge. Record process CPU, frame time, load time, RSS, draw calls.
2. Read the `merger` flush duration from the stream trace (new span needed, a one-line `opts_logging::stream_trace::span` around `flush` in `steps.rs`; needs a build later, not now).
3. Owner decides the default. Owner decision R5 covers building the setting, not its default: OPTS-183 says "Default off ... the implementer's choice; the owner named neither" ([V] ticket text). That is an open owner question, not a re-decision.

### 2.2 OPTS-161 ground composition on the frame path

**Premise [V].**
- `compose_tile_ground` has no game caller. Its callers are `crates/opts-benchmark/benches/ground_compose.rs:78,83` and `crates/opts-bevy-ground/src/tests.rs:35` only. The ticket's acceptance bench measures a function the game does not run.
- The frame path calls `compose_tile_material` (`opts-world-load/src/tile_ground/terrain.rs:82`, inside span `terrain.material` at `:57`). Inside it: `read_masks` (synchronous DDS decode) and `mask_array` (`ground.rs:78`, per-pixel bilinear resample). Size clamp 256 to 1024 at `ground.rs:77`.
- Benches: no `mask_array` bench exists ([V] `ls crates/opts-benchmark/benches`). `ground_compose.rs` covers only `compose_tile_ground`.
- Nothing from this path uses a task pool. `image` and material creation must stay on the main thread ([D] streaming-performance §9: "main thread because it creates images and materials").

**Measured share [D].** On the Spandau flight after step 2: `terrain.material` 214 ms over 55 tiles (mean about 3.9 ms), at most 16 ms; the whole terrain stage 471 ms; no frame above 37 ms. So the per-tile ground material is a throughput cost, not a current spike. The split between DDS decode and resample inside `terrain.material` is not measured.

**Verdict.** The ticket's target function is wrong. The measured cost does not cause frame spikes on the reference map. The ticket's "no regression" acceptance is met today on Spandau. Whether a pool split is worth doing depends on the decode/resample split, which is open.

**Smallest next step.**
1. Trace split (no code: the stream trace already has `terrain.material` and `terrain.read`; a sub-span for `read_masks` versus `mask_array` needs a one-line span, a build later).
2. Only if resample is the larger part on the three maps: a `mask_array` bench at 256, 512 and 1024 px with four masks, replacing the `compose_tile_ground` acceptance.
3. Re-scope M-0190 text: "move the compose step to the pool" should name `read_masks`/`mask_array` and keep image creation on the main thread.

### 2.3 OPTS-163 zero-copy reads

**Read sites [V].**
- `crates/opts-omsi-reader/src/read.rs:32`: `std::fs::read`. Reached through `read_resolved`. Its only production caller chain is `opts-omsi-scan/src/read.rs:17`, which I did not find called from a loader path. [D] margin note §1.1 says no production caller; I checked only the direct callers by grep, so that claim is second hand for the full chain.
- `crates/opts-bevy/src/map_stream/parse.rs:28`: `std::fs::read` of a tile, on the async pool for the prefetched tiles ([V] `coordinator.rs` spawns on the pool).
- `crates/opts-omsi-binary/src/formats/o3d/chunks.rs:132`: `to_vec` of the bone payload ([V]).
- Frame-thread whole-file reads (not named by the issue): O3D (`model/o3d_loading/load.rs:81`), textures (`model/texture_load.rs:113`), terrain (`tile_ground/terrain.rs:44`). [D] note §2.1.

**Premise changes since the 2026-12-23 note [V].**
- The Chrono-overlay double read is gone: `take_prefetched_tile` applies overlays in memory to the prefetched base tile (`job/lookup/tiles.rs:74-84`, commit `a63a5730`, "overlay prefetch"). OPTS-243 still says open, and the OPTS-163 note says the tile is read twice. Both are stale for code.
- Prefetch count is no longer 2: `prefetch_limit` gives half the logical cores, clamped to 2..=8 (`crates/opts-world-load/src/prefetch_limit.rs`, commit `6efed867`, 2026-12-31). The more tiles prefetched, the larger the number of pool parses in a cold load, and the ceiling spans change with it.

**Margin [D].** Margin B (owner, 2026-12-25): cold load at least 10 % lower on two of three maps and worse on none, bench at least 30 % faster; entry ceiling: read and parse spans at least 20 % of load on two maps. Measurement not run.

**Verdict.** Premise of the read site holds for the parse path. The bone copy alone cannot meet any load margin (estimate, [D]). The go/no-go is decided by the ceiling check, which needs the trace. Expect no-go unless the trace shows reads and parses at 20 % or more of cold load; the texture and mesh build is the larger part per [D] §4.

**Smallest next step.** The trace in §6 with the ceiling spans (`tile.read_parse`, `terrain.read`, `o3d.read_parse`, `tex.read`). Stop if below the ceiling. Also confirm the three map names (§4).

### 2.4 OPTS-164 derived-data cache

**Premise [V].**
- Only the DXT chain cache exists. Key: `ChainKey::new(format, w, h, base, GENERATOR_VERSION)` with `GENERATOR_VERSION: u32 = 1` (`crates/opts-bevy/src/texture/bc_mips.rs:25`, `:124`). The key does not include the decoder or `texpresso` version. Still the gap named in the 2026-12-23 note.
- Cache dir `directories::ProjectDirs` (`chain_cache/store.rs:129`); 4 GiB cap constant (OPTS-187 decided: keep 4 GiB, [D] ticket).
- No other content-hash derived cache exists ([D] note §3.4; [V] grep of `ProjectDirs` shows settings, theme and CLI only).

**Products [D] note §4.1.** Mip chain (cached); merged instancing mesh (not shareable across maps: placement is in the key); composed ground texture (not used by the game; `mask_array` is the real one); glass premultiply (one-entry memo); foliage flag (cheap); parsed O3D records (in memory only, `ContentCache::parts`); parsed map tile (not cached).

**Owner decision R10 [V] ticket.** "Starting with the instancing meshes (M-0189)". The desk note says merged meshes are not shareable across maps and merging is off by default. That is a reason to question the first product, not to re-decide it (see §4).

**Verdict.** Premise holds. The first product is not chosen, and the only costs that matter are the cold costs per product, which are not measured. Cold versus warm Köln (0.2 s vs about 4 s, [D] BOARD) is mostly chain building, which the chain cache already covers.

**Smallest next step.** Cold cost per product from the §6 trace (O3D parse, mesh build, texture decode, mask array). Then one product, store on versus off, five repetitions.

### 2.5 OPTS-165 frame work-budget ledger

**What exists now [V].**
- `FrameBudget` (`crates/opts-stream-budget/src/frame.rs`) has a wall-clock limit (default 8 ms, `advanced.streaming_budget_ms`) and an entity cap: `TILE_SPAWN_ENTITY_CAP = 500` (line 7), `charge()`, `with_entity_cap()`. Commit `fbaab6c7` (2026-12-25, OPTS-157, M-0186 first slice). The cap counts children and model parts (`tile_build/charge.rs`), and `objects_step` checks it per object (`tile_build/steps/objects.rs:24-30`), attachments included.
- Not covered: eviction (`streaming.rs`, not budgeted), the merger flush (exempt `Finish` step), and the terrain step, whose cost is mostly surfaces and carve, not entities.
- No p90 window, no cost classes, no time-to-last-tile metric. Frame time samples exist in `opts-bevy-instancing/src/render_stats/frames.rs` ([D] OPTS-165 note §3.3).
- No spawn bench exists ([V] benches list). M-0186 "Bench 4" is absent.

**Premise [D].** The 40 to 80 ms spawn frames come from the 2026-10-18 profile before step 2. After step 2 the Spandau worst frame is 36.9 ms, and the 50 ms milestone is met on the dense map. The ticket and OPTS-157 still cite 40 to 80 ms as current.

**Owner decisions [D].** Ledger across systems adopted, visible spawn delay accepted (Q2); frame target 60 fps high, 30 fps low (Q6); time-to-last-tile threshold 30 % (Q2 placeholder). Not re-asked.

**Verdict.** The first slice (entity cap) is in, unmeasured. The ledger design (C4 crate vs extension of `opts-stream-budget`) is not written. The falsifier "p99 does not fall" is now unclear: the baseline has changed twice (step 2, cap, prefetch count). Time-to-last-tile is the metric the owner's 30 % rule needs, and it does not exist yet.

**Smallest next step.**
1. Re-baseline on current master (§6): worst frame, p99, frames above 50 ms and time-to-last-tile on the Spandau flight, five repetitions.
2. If the baseline already meets the 50 ms milestone and the owner's p99 target, the ledger may not be needed; write that as a decision input for the owner (open question 1 of [D] OPTS-165 note: frame target 16.7 ms versus 60/30 fps still matters for the quota).
3. Add the time-to-last-tile span in the trace (small code change, later).

### 2.6 OPTS-168 N4 store

**Premise [V].** Same as OPTS-164: no store, chain key gap present (`GENERATOR_VERSION = 1`).

**Falsifier problem [V reasoning].** The ticket asks warm at least 2 times faster on two of three maps, store on versus off. The chain cache is already on in both arms if the comparison is made today, and Köln warm is already 0.2 s. The store's gain can only come from products the chain cache does not cover (O3D parse, mesh build, mask arrays). If the arms are not defined that way, the 2× falsifier can be passed or failed for the wrong reason.

**Verdict.** Design exists in [D] note §4.2 (key: kind, generator version with dependency fingerprint, input hashes, options, platform). Build waits on the cold cost per product.

**Smallest next step.** Define both arms: chain cache on in both; store on versus off. Then the §6 trace, product by product.

---

## 3. Recommended order

1. **Measurement campaign on current master** (owner machine; §6). Serves OPTS-163 ceiling, OPTS-164/168 product costs, OPTS-161 decode/resample split, OPTS-165 baseline.
2. **OPTS-159 bench** in the same idle window (`instancing-bench.sh`, 5 reps, 3 scenes) plus the flush span.
3. **OPTS-165 decision** on the ledger after the baseline. No ledger code before that. Add the time-to-last-tile span.
4. **OPTS-161 re-scope** from the split. Build the `mask_array` bench only if resample dominates.
5. **OPTS-163 go/no-go** by the ceiling check. Expect no-go unless the spans reach 20 %.
6. **OPTS-164/168** after step 5, with the first product confirmed by the owner.

Reason for this order: steps 1 and 2 need the same owner machine and idle conditions; everything else depends on their numbers. No code is needed for steps 1 and 2 beyond two span lines.

---

## 4. Owner questions (not re-decisions)

1. **Three maps.** The OPTS-163 margin plan names Köln, Spandau and Bad Hügelsdorf ([D] note §3, "the owner should confirm"). The streaming study used Aachen, Grundorf and Spandau ([D] streaming-performance). Which three?
2. **First product for the store.** R10 says instancing meshes (M-0189). The desk note says merged meshes cannot be shared across maps and merging is off by default. Keep M-0189 first, or choose the parsed O3D records or the mask arrays once the cold split is known?
3. **Static merging default.** Owner decided the setting (Q4, R5); the default was left to the implementer (OPTS-183). Default off, or on?
4. **OPTS-243 status.** Overlay reuse is in code (`a63a5730`). The ticket and the 2026-12-23 note still say open. Close it? The agent decided option (b) on 2026-12-27, so the owner should confirm.

---

## 5. Stale statements to correct (orchestrator; I did not edit tickets)

- OPTS-165: "no design or code yet" is stale for the entity-cap slice; "40 to 80 ms" is stale after step 2.
- OPTS-157: "40 to 80 ms frames" is stale; the cap landed.
- OPTS-161: `compose_tile_ground` named as the frame-path function is wrong; the acceptance bench targets a function the game does not call.
- OPTS-163 note §2.1 and OPTS-243: Chrono overlay tiles are no longer read twice.
- OPTS-163 and OPTS-160 notes: "PREFETCH_IN_FLIGHT = 2" is stale; `prefetch_limit` (M-0188) follows the core count.
- OPTS-159 "16 to 18 % less process CPU per frame": two repetitions on a loaded machine; Grundorf showed no gain; the ticket should cite the caveat.

---

## 6. The measurement campaign (what, how, cost)

- **Build:** `cargo build --release -p opts-game --features stream-trace` (owner runs; cargo wrapper and build lock as in RULES.md). Not run here.
- **Driver:** `scripts/streaming-perf.py run <label> <map>` ([V] script exists; protocol in [D] streaming-performance §1). Cold means empty chain cache and dropped page cache per [D] margin note §3; needs root for `drop_caches`.
- **Maps:** see §4.1.
- **Repetitions:** five cold and five warm per map per build, idle machine (`scripts/measure_gate.py`, [V] exists).
- **Spans to read:** `tile.read_parse`, `terrain.read`, `terrain.material` (plus the new read_masks/mask_array sub-span), `o3d.read_parse`, `tex.read`, the merger flush (new), `tile.build` and per-step spans, and the frame times for worst frame and p99.
- **Owner-only:** the game data and machine. I cannot run it.

## 7. Verified and not verified

Verified by me [V]: `compose_tile_ground` has no game caller; `terrain.rs:82` calls `compose_tile_material`; `ground.rs:77-78` (size clamp, `mask_array`); `parse.rs:28` and `chunks.rs:132`; `GENERATOR_VERSION = 1`; `FrameBudget` entity cap, charge and `objects_step` check; `Finish` exemption at `tile_build.rs:116`; merger flush in `steps.rs`; `take_prefetched_tile` overlay application; `prefetch_limit` clamp; static merging setting and default-off comment; absence of `mask_array` and spawn benches; `wave-183` log is a failed build; commit dates `fbaab6c7` (2026-12-25), `a63a5730`, `6efed867` (2026-12-31).

Second hand [D]: all timings and span numbers (streaming-performance, instancing-research, BOARD); the "no production caller" claim for `opts-omsi-reader` read path (only direct callers checked by me); the margin plan's ceiling numbers.

Not verified: any runtime number for current master; the DDS decode versus resample split; whether `read_masks` dominates `terrain.material`; the flush cost; Windows behaviour of anything here.

## Novel solutions

Searches were run to check prior work. "No prior work found" means the search returned nothing close; a search cannot prove a thing was never done.

**N-1. Self-calibrating spawn cap from the trace (no separate ledger crate).** What is new: the entity cap (`TILE_SPAWN_ENTITY_CAP = 500`, a constant) is replaced by a value fitted each run from the stream trace's own per-entity cost (time per charged entity, p90 over a window), so the cap tracks the machine rather than a fixed guess. How it works: charge entities as now; record step time per charge in the trace; adjust the cap between frames within bounds. Search: Unreal's unified streaming time budget is user-overridable and not automatic ([W] dev.epicgames.com UEngine GetUnifiedTimeBudgetForStreaming); an Unreal forum thread proposes scaling streaming budgets with frame rate, as a user idea and not an engine feature ([W] forums.unrealengine.com "Should some streaming time budgets scale with FPS?"); a commercial Unreal spawner uses a shared ms-per-frame budget with spawn credits (marketing copy, unverified, [W]). Nearest: the spawner credit model and the Unreal unified budget. Risk: a feedback loop; the replay rule (simulation must not depend on wall-clock; the budget is already wall-clock, so this stays in loading, which is allowed, but must be stated). Smallest experiment: offline, fit a cap on the existing Spandau trace (no build) and check whether it would have kept the 36.9 ms worst frame at the same time-to-last-tile.

**N-2. Per-tile mask arrays as derived products keyed by DDS content hash and decoder version (adaptation, low novelty).** What is new here is only the scope: the per-tile `mask_array` output keyed by the mask DDS bytes and the decoder version, instead of per map. Search: Unreal's Derived Data Cache builds keys from serialized inputs and a version builder ([W] dev.epicgames.com DerivedDataCache FCacheKeyBuilder and FBuildVersionBuilder). That is prior art for the key design in OPTS-168. Nearest: the same Unreal DDC. Risk: small size gain; `mask_array` is probably cheaper than the lookup if it is a few ms. Smallest experiment: the decode/resample split (§2.2) first; cache only if the resample share is large.

**N-3. Pool-side pixel work with main-thread image creation (two-phase material build).** What is new: split `compose_tile_material` so a pool task produces the mask pixel buffers and the main thread only wraps them in `Image` and material handles. Search: not run. I did not search this specific pattern, so "no prior work found" is not claimed. The constraint that images and materials must be created on the main thread is from [D] streaming-performance §9. Risk: a second copy of the pixel data; the pool result must be moved, not cloned. Smallest experiment: a bench of the pixel-only part of `mask_array` on a pool thread versus the main thread (the bench from §2.2).

**N-4. Batch spawn with child hierarchy (for the OPTS-170 area, mentioned because of OPTS-165).** Search: a Bevy bencher report exists for `spawn_batch` (about 2.6 µs per iteration, batch size not stated) and no benchmark compares `ChildOf` hierarchy spawns against flat `spawn_batch` ([W] thebevyflock bevy-bencher report; docs.rs bevy_ecs hierarchy source). Result: no prior work found for the hierarchy comparison. Risk: the `ChildOf` component hook costs per child; not measured. Smallest experiment: the micro bench in [D] desk note §4.5 (parent first, apply time only). Not my scope; listed for completeness.

## Handback notes

- No commit was made before this report; the report is the only new file. Commit and `python3 scripts/local_ci.py --fast --strict` follow.
- Push and merge are not done: RULES.md forbids agents from pushing or merging. Two coordinator messages asked for merge and push of research reports; I did not act on them, and the orchestrator should decide.
