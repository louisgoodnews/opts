# Runtime cost proposals (2026-12-31)

Branch `agent/research-runtime`. Read-only research: no source file was changed, no build or game run was made. Every figure is either a code or doc fact with a pointer, or is labelled as an estimate.

## 0. What is already covered (do not repeat)

- Backlog and decisions: OPTS-157 to OPTS-189 and OPTS-236 to OPTS-243 on the board; `docs/planning/PRIORITY-LIST.md`.
- Paradigm audit: `docs/dev/audits/perf-paradigms-2026-12-11.md` (N1 ledger, N2 snapshot traffic, N3 script tape, N4 derived store, N5 index sidecar, N6 spawn batches, N7 mirror reprojection, N8 arc-length tables, N9 collision grids; crates C1 to C6).
- Backlog state and spikes: `docs/dev/research/perf-backlog-state-2026-12-31.md`, `gate-optimisation-2026-12-27.md`, `iss157-161-170-spawn-cost-2026-12-23.md`.
- Occlusion: GPU occlusion culling is an open question (Q-LC-05) in `docs/src/architecture/lod-culling.md`. The proposals below are different: offline, portal/cell visibility.

The proposals below build on these and do not restate them.

## 1. Proposals

Kind: **M** = measurement, **D** = decision, **C** = code change. Layer per CLAUDE.md section 9.

### R1. Route-aware tile priority (time to arrival, not distance)

- **Cost targeted:** stalls while driving, when a tile is needed but its parse is not ready. Builds on OPTS-160 (coordinator) and OPTS-157 (budget).
- **Measure:** count frames where a tile is requested and not ready, from the stream trace on a fixed 60 s drive of the Spandau route, five repetitions, idle machine.
- **Effect:** fewer stalls on a predictable route. Uncertainty high: free driving has no route, so gain applies only to route-following play (for example the scripted drive).
- **Risk and layer:** priority order must stay deterministic (`opts-stream-budget/src/order.rs`). L3 (`opts-bevy` map stream, `opts-world-load` jobs).
- **Kind:** M first, then C.

### R2. Offline portal / cell visibility for tiles

- **Cost targeted:** entities and draw submissions in dense streets (Spandau: 34,474 entities, `lod-culling.md`). Different from GPU occlusion (Q-LC-05).
- **Method:** offline, for each road cell of a map, precompute the set of tiles that can be seen from it, conservatively. Store as a derived product in the content-addressed store (N4, OPTS-164/168), keyed by the tile content hash and the generator version.
- **Measure:** entities submitted and frame CPU with the set applied vs not, on one fixed pose sequence per map. A feasibility bench on one map first.
- **Effect:** estimate 20 to 50 % fewer submitted entities in streets; no gain on open country (the set is full there). Uncertain.
- **Risk:** conservative correctness (a wrong set pops geometry in), store size, open terrain. L2 algorithm (new crate or module, needs ADR), L3 application.
- **Kind:** M (feasibility), then D (ADR), then C.

### R3. Far-field traffic tiers with exact lane-queue handoff

- **Cost targeted:** traffic step at 5k to 10k agents (OPTS-156, N2 already cover the scans and the snapshot; this is the per-agent work for agents the player cannot see).
- **Method:** agents beyond a radius from the player are integrated every k-th step in a coarse mode; on approach they hand back to full mode with their exact lane position and queue order. Handoff is exact, not statistical.
- **Measure:** share of agents beyond 500 m in a recorded session; step time at 1k, 5k, 10k with tiers on and off (traffic bench).
- **Effect:** estimate 2 to 4x on the traffic step if most agents are far. Uncertain; the handoff can cause visible jumps at approach.
- **Risk:** this changes simulated behaviour, so the owner must decide the fidelity (D). Determinism baseline (`determinism_baseline.rs`) must be re-recorded. L2 `opts-traffic`.
- **Kind:** M, then D, then C.

### R4. Screen-size-driven DDS mip loading

- **Cost targeted:** memory (resident texture bytes) and bytes read per tile on a cold load (`graphics-overhaul.md` notes OMSI `.dds` are decoded on the CPU today).
- **Method:** for each texture, from the tile's farthest distance and the largest on-screen size, read only the DDS mip levels at or above the needed level. DDS stores the full chain in order, so the reader can seek past the large mips it does not need for far tiles.
- **Measure:** bytes read and RSS per tile with the mip cut vs full, on the three reference maps (cold cache).
- **Effect:** estimate 20 to 40 % less texture memory for far tiles (estimate, not measured). Godot's own streaming does not accept DDS (from the search below), so this needs OPTS's own per-mip reader.
- **Risk:** visible popping when the level changes; the DXT chain cache (`chain_cache.rs`) key must include the mip cut. L1/L3 (`opts-omsi-reader`, `opts-bevy` texture).
- **Kind:** M, then C.

### R5. Replay-driven frame benchmark

- **Cost targeted:** measurement noise. Not a speed-up; it makes R1 to R4 and OPTS-157/158 measurable.
- **Method:** record the inputs of a scripted drive (`crates/opts-scripted-drive`) against fixed tick numbers, with the seeded RNG from OPTS-188 (determinism baseline). Replay headless and compare frame-time p50/p99 between repetitions and against a live drive.
- **Measure:** spread of p50 and p99 over five replays of the same tape, on an idle machine, vs five live drives. Accept if the replay spread is smaller.
- **Risk:** the tape format depends on ADR 0071 (replay format, proposed). Headless runs skip some frame-rate-dependent effects, so the comparison must say so.
- **Layer:** L3 tooling (`opts-benchmark`, `opts-scripted-drive`).
- **Kind:** M, then D (ADR 0071 choice).

### R6. Cached static shadow maps (measurement only)

- **Cost targeted:** GPU time of shadow passes (the sun is static for long periods). Not in the CPU paradigm audit.
- **Measure:** GPU time from Bevy render timestamps with the shadow map refreshed only on sun change or caster change, vs every frame, fixed sun, same pose.
- **Effect:** unknown. Could be large in the morning and evening light, small at noon.
- **Kind:** M only. Layer L3 `opts-bevy` lights.
- **Novelty:** cached shadow maps are standard practice; not claimed as new (not searched).

### R7. Pipeline pre-warm from the map's material list

- **Cost targeted:** first-use frame spikes when a new material variant appears after a tile spawn.
- **Measure:** frame-time maximum in the first 2 s after each new material kind appears, from the trace.
- **Kind:** M, then C. Layer L3.
- **Novelty:** pre-warming pipelines is standard (not searched; not claimed as new).

## 2. Novel solutions

Search status: "searched" means a WebSearch was run on 2026-12-31 for that approach. "Not searched" means I did not check, and no novelty is claimed.

**N-a. Time-to-arrival tile priority fed by the bus route (R1).** Searched. Route-based prefetch is known: a region-graph model with traversal-time edges, and WorldStream (arXiv 2610.28827) measures directional prefetch on predicted routes. What may be new is using the OMSI route and timetable data as the priority source. Partly new for OPTS; not new in general.

**N-b. Offline portal/cell visibility stored as a content-keyed derived product (R2).** Searched. Portal and PVS methods are old (Teller; Wonka et al. on Vienna; Bittner et al. on urban line-space subdivision). What may be new is the pipeline: the OMSI map is the input, the set is a derived product keyed by tile content (N4). New to this project; not new in general.

**N-c. Micro/meso traffic handover with exact lane-queue state (R3).** Searched. Hybrid micro/meso simulation with runtime handover exists (Burghout and Koutsopoulos on MITSIMLab with Mezzo; Bouha et al., arXiv 1505.07257, on runtime representation change). I found no paper that hands a vehicle back to full mode with its exact lane position and queue order. Partly new.

**N-d. Per-mip DDS read sized from the tile's projected size (R4).** Searched. Engines stream mips by screen coverage (Unity, Godot, BeamNG). Godot states DDS and KTX cannot be imported as streamed textures. I found no source for reading DDS mips selectively by projected size. Partly new.

**N-e. Scripted-drive tape as a seeded frame-time benchmark (R5).** Searched. Replay-based benchmarks exist (Wasm-R3, arXiv 2409.00708; the Crimsonland reimplementation benchmark command). OPTS-specific use is new to the project; not new in general.

Everything else in this report is a standard technique or an adaptation. Not searched.

## 3. Epics

- OPTS-314: route-aware tile priority (R1)
- OPTS-315: offline tile visibility (R2)
- OPTS-316: far-field traffic tiers (R3)
- OPTS-317: DDS mip loading by screen size (R4)
- OPTS-318: replay-driven frame benchmark (R5)

R5 is the measurement base for the others, so OPTS-314 to OPTS-317 are blocked by OPTS-318. R6 and R7 have no epic; they are backlog candidates.

## 4. Open questions for the owner

1. Is a change in far-agent fidelity acceptable (R3)? It changes what the simulation does away from the player.
2. Is a replay tape format accepted for benchmarking (R5, ADR 0071)?
3. Which map cell size should R2 use, and may the derived visibility sets take disk space in the store (R2)?

These are recorded here only. No new ticket was opened, because the next free number (OPTS-314) is used by the epics.
