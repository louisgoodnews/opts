# 0096: Owner decisions accepted in advance, 2027-01-02: performance

- **Status:** Accepted
- **Date:** 2027-01-02
- **Decided by:** the decision agent, under the owner's advance authorisation of 2027-01-02
- **Scope:** 71 decisions in 33 tickets; 3 points stay open
- **Overview:** [all decisions of the day](../dev/research/decisions-delegated-2027-01-02.md)

## Context

On 2027-01-02 the owner asked for a decision agent: it makes an informed proposal for each open decision, and the
proposal counts as accepted once it is made. Every decision below was taken by that agent, not by the owner in person.
The owner can change any of them.

How to read the evidence: the pointers under **Evidence** come from the decision briefs. The agent checked on
`98c541c0` only that the cited files exist. It did not run a build, a test or the game. The option texts are shortened
from the briefs.

**Open** marks a point that was not decided: vision, licences, sign-offs by a person, game runs, owner hardware or
data, milestone assignments, and the policy on protected files. It carries a recommendation only.

## Decision

### OPTS-157: Tile subtree spawn causes 40 to 80 ms frames: spread spawning with an entity budget

[Ticket](../planning/issues/tasks/OPTS-157-perf-tile-spawn-spikes.md)

**Q1. Which step causes the 40 to 80 ms frame, and does the cap fix it?**

- Options: (A) Owner runs a trace on an idle machine, then the five-repetition measurement (p99 and max frame time over 60 s, with and without …; (B) Accept the merged cap without measurement
- Evidence: brief in the ticket, lines 56 to 63
- **Decision:** A trace on an idle machine, then five repetitions with and without the ledger. The run is the owner's.
- Reason: The cause is unproven.
- Confidence: medium.

**Q2. The acceptance threshold and the deterministic order check.**

- Options: see the brief
- Evidence: brief in the ticket, lines 65 to 70
- **Decision:** Keep 30 %; an agent writes the order test.
- Reason: The owner set the figure on 2026-12-12.
- Confidence: high.

### OPTS-158: Two mirror cameras cost about 9 ms of a 17 ms frame on Spandau

[Ticket](../planning/issues/tasks/OPTS-158-perf-mirror-cost.md)

**Q1. The target of "two mirrors below 5 ms of frame CPU" is not met on the existing data (about 4 ms saved at rate 4, from the desk note). What is the target now?**

- Options: (A) Measure option 1 (`render.stats`, five repetitions, same map and pose) and set the target to the measured value; (B) Keep the 5 ms estimate and accept it as a hope
- Evidence: brief in the ticket, lines 56 to 61
- **Decision:** Measure first, then set the target to the measured value.
- Reason: 5 ms is not met on existing data (about 4 ms saved).
- Confidence: medium.

**Q2. Change the default ladder after measurement?**

- Options: (A) The owner decides after the measurement; (B) Keep the ladder as it is and use option 1 only at level 1 or 2 for the player's own mirror
- Evidence: brief in the ticket, lines 63 to 70
- **Decision:** The default ladder stays until the measurement.
- Reason: No number supports a change.
- Confidence: medium. Would change it: The measurement.

### OPTS-159: Static merging (instancing layer c) is researched but not productised

[Ticket](../planning/issues/tasks/OPTS-159-perf-static-merging.md)

**Q1. Default value of `graphics.static_merging`: off or on, after the bench?**

- Options: (A) Default off until the bench on three scenes shows the gain, five repetitions on an idle machine; (B) Default on now
- Evidence: brief in the ticket, lines 56 to 61
- **Decision:** Off by default until the bench shows a gain on three scenes.
- Reason: That is the present state, and the gain is unproven.
- Confidence: high. Would change it: The bench.

**Q2. Run the instancing bench on an idle machine (five repetitions, three scenes).**

- Options: see the brief
- Evidence: brief in the ticket, lines 63 to 66
- **Open.** Recommendation: Five repetitions on an idle machine.
- Reason: It needs a machine the owner names as idle.

### OPTS-160: Tile-parse coordinator: `is_known` scans the queue on every request; in-flight limit is fixed at 2

[Ticket](../planning/issues/tasks/OPTS-160-perf-tile-coordinator-quadratic.md)

**Q1. Cold and warm times of the three reference maps: who measures them?**

- Options: (A) Owner runs the cold and warm timing on the three maps on the machine with the install; (B) Agent runs it if the install is present on the agent machine
- Evidence: brief in the ticket, lines 57 to 64
- **Decision:** The owner measures cold and warm times on the machine with the install and records the core count.
- Reason: The in-flight limit depends on the cores.
- Confidence: medium.

**Q2. Accept the in-flight limit "half the logical cores, 2 to 8" as the recorded rule?**

- Options: (A) Accept the rule as written and record it in the ticket; (B) Hold it until the bench at 100, 1,000 and 5,000 queued tiles is done
- Evidence: brief in the ticket, lines 66 to 73
- **Decision:** Accept "half the logical cores, 2 to 8" as the recorded rule.
- Reason: It is in the code (`6efed867`); the bench can still correct it.
- Confidence: medium. Would change it: The bench.

### OPTS-161: Ground composition allocates and runs per pixel on the frame path

[Ticket](../planning/issues/tasks/OPTS-161-perf-ground-compose-frame-thread.md)

**Q1. Which function should the acceptance bench measure, and is the ticket's target still right?**

- Options: (A) Keep as written: bench `compose_tile_ground` at 256 and 512 px; (B) Re-scope to the real path: first split `terrain.material` into `read_masks` and `mask_array` in a trace, then bench `mask_array` …; (C) Close as no-go: the measured cost does not cause spikes. Per the state note (second-hand from …
- Evidence: brief in the ticket, lines 57 to 67; cites `docs/src/architecture/streaming-performance.md`
- **Decision:** Trace `read_masks` and `mask_array` first; bench `mask_array` only if resampling is the larger part.
- Reason: The function in the ticket cannot meet its own target.
- Confidence: medium. Would change it: The trace.

**Q2. May any of the ground work leave the main thread?**

- Options: (A) Move `read_masks` and `mask_array` to the pool, keep image and material creation on the main thread; (B) Keep all of it on the main thread
- Evidence: brief in the ticket, lines 69 to 80
- **Decision:** Ground work stays on the main thread until the trace shows a large inner step.
- Reason: Image and material creation must stay there.
- Confidence: medium. Would change it: The trace.

### OPTS-162: Allocation per traffic step and per bake: measure before choosing an allocator

[Ticket](../planning/issues/tasks/OPTS-162-perf-allocation-per-step.md)

**Q1. Should the product use a global allocator (for example `mimalloc`)?**

- Options: (A) No, not now; (B) Add `mimalloc` globally; (C) Use a counting allocator only in a bench or test (already the case)
- Evidence: brief in the ticket, lines 94 to 104
- **Decision:** No global allocator.
- Reason: The ticket requires a recorded decision, and a code change can remove the cost.
- Confidence: high.

**Q2. Should buffer reuse in `flush` be done?**

- Options: (A) Yes, reuse the vertex and index buffers; (B) No for `flush`; pre-size the `bake` vectors instead. The ticket's own data says the reallocations come from `Vec` growth in …; (C) Close the allocation work with the recorded counts
- Evidence: brief in the ticket, lines 106 to 116
- **Decision:** Pre-size the vectors in `bake`; leave `flush` alone.
- Reason: The reallocations come from `bake`.
- Confidence: medium. Would change it: The count does not fall.

**Q3. What allocation reduction counts as success, and which idle-machine window runs the traffic bench?**

- Options: (A) set a reduction target now, for example 50 % fewer allocations per step, with the owner confirming; (B) accept "no regression" only
- Evidence: brief in the ticket, lines 118 to 122
- **Decision:** The target is 50 % fewer allocations per step, with no p50 or p99 regression.
- Reason: Without a number the ticket cannot close; 50 % is the brief's example, not a measurement.
- Confidence: low. Would change it: The first measurement. The owner names the idle window.

### OPTS-163: OMSI tiles and meshes are read whole and bone payloads are copied

[Ticket](../planning/issues/tasks/OPTS-163-perf-zero-copy-omsi-read.md)

**Q1. Run the three-map cold trace now, and accept the margin as the go/no-go rule?**

- Options: (A) Run the trace first (recommended). Read and parse spans must reach 20 % of cold load on two maps before any build (owner margin …; (B) Close as no-go now, on the expectation from the state note that the texture and mesh build is the larger part; (C) Build the safe copy removals now. Not allowed by the ticket (no build before measurement). Not recommended
- Evidence: brief in the ticket, lines 66 to 76
- **Decision:** Trace first. Read and parse must reach 20 % of cold load on two maps before anything is built.
- Reason: The owner's margin of 2026-12-25.
- Confidence: high.

**Q2. Which three maps are the reference set?**

- Options: (A) Köln plus two maps; (B) the instancing set (Spandau, Gladbeck, Grundorf); (C) a set that includes Aachen (which the state note says is not in the margin plan)
- Evidence: brief in the ticket, lines 78 to 86
- **Decision:** The reference maps are Köln, Spandau and Bad Hügelsdorf.
- Reason: The protocol names the Spandau and Bad Hügelsdorf routes, and the research uses Köln. No page lists the three, so this is an inference.
- Confidence: low. Would change it: The owner means other maps.

**Q3. Which `unsafe` rule applies, and what ADR is the reference?**

- Options: (A) correct the ticket to cite the OPTS-182 record; (B) keep the wrong reference
- Evidence: brief in the ticket, lines 88 to 94; cites `docs/decisions/0071-replay-format.md`
- **Decision:** Cite OPTS-182 instead of ADR 0071; no memory mapping.
- Reason: 0071 is the replay format; a mapped file that changes is undefined behaviour.
- Confidence: high.

### OPTS-164: Derived products are cached ad hoc; extend the DXT chain cache to all derived products

[Ticket](../planning/issues/tasks/OPTS-164-perf-content-addressed-derived-data.md)

**Q1. Which product is the first one in the store?**

- Options: (A) Instancing meshes (owner R10, M-0189), as approved; (B) Parsed O3D records; (C) Mask arrays for ground material
- Evidence: brief in the ticket, lines 65 to 75; cites `crates/opts-game/src/settings_registry/static_merging.rs`
- **Decision:** The cold-cost trace chooses the first product; if costs are close, the part mesh comes before the merged mesh.
- Reason: A merged mesh is keyed by placement and not shared between maps.
- Confidence: medium. Would change it: The trace.

**Q2. What is the falsifier's baseline?**

- Options: (A) chain cache on in both arms, store on versus off (recommended); (B) chain cache off in both arms, which mixes in the chain cache gain and makes 2× too easy
- Evidence: brief in the ticket, lines 77 to 83
- **Decision:** Chain cache on in both arms; only the store is switched.
- Reason: Otherwise the chain cache's gain counts for the store.
- Confidence: high.

**Q3. What goes into the key?**

- Options: (A) bump a hand-written constant (today's approach; easy to forget, as the gap shows); (B) a fingerprint of the decoder and `texpresso` versions from `Cargo.lock` (state note §4.2); (C) both
- Evidence: brief in the ticket, lines 85 to 91; cites `docs/src/adr/0002-clean-room-policy.md`
- **Decision:** The key uses a fingerprint of the decoder and `texpresso` versions from `Cargo.lock`.
- Reason: A hand-written constant is easily forgotten. It needs a `build.rs`, so that change runs the whole workspace.
- Confidence: medium. Would change it: The cost of that build step.

**D1 to D9. Design of the derived store**

- Options: accept the nine points; change single points
- Evidence: `docs/dev/research/iss164-derived-store-design-2026-12-31.md` section 2
- **Decision:** Accept D1 to D9 as the design. D7 stays an environment variable for the measurement. Nothing is built before the trace of Q1.
- Reason: It reuses the write and corruption handling of the chain cache. D2 needs a `build.rs`, so that change runs the whole workspace.
- Confidence: medium. Would change it: The trace, or the cost of D2.

### OPTS-165: N1: frame work-budget ledger across systems

[Ticket](../planning/issues/tasks/OPTS-165-perf-n1-frame-work-budget-ledger.md)

**Q1. Is a full ledger needed, or does the measured baseline already meet the target?**

- Options: (A) Write the ledger design now (frame target, cost classes, p90 window), as the ticket's owner decision says; (B) Re-baseline on current master first, then decide (state note §2.5 and §3); (C) Close the ledger if the baseline meets the 50 ms milestone (the milestone in `streaming-performance.md:45` is "no frame above 50 …
- Evidence: brief in the ticket, lines 52 to 60
- **Decision:** Measure the baseline again, then decide on the full ledger.
- Reason: The cap already limits spawn work.
- Confidence: high. Would change it: The baseline.

**Q2. What metric does the 30 % time-to-last-tile rule use?**

- Options: (A) wall-clock time from the first streaming request to the last tile spawned, on a fixed flight, median of five runs (recommended); (B) a frame count; (C) no metric, keep the threshold as a placeholder
- Evidence: brief in the ticket, lines 62 to 70
- **Decision:** Wall clock from the first streaming request to the last tile spawned, fixed flight, median of five.
- Reason: It is what the 30 % rule describes.
- Confidence: high.

### OPTS-167: N3: compile vehicle scripts to a flat tape per vehicle class (research)

[Ticket](../planning/issues/tasks/OPTS-167-perf-n3-script-tape.md)

**Q1. Reopen the tape?**

- Options: (A) Keep the no-go (recommended); (B) Build the tape now; (C) Measure real vehicle scripts first, counting executed ops by kind on the owner's installation. Only this can reopen the tape
- Evidence: brief in the ticket, lines 58 to 68
- **Decision:** Keep the no-go.
- Reason: No evidence that dispatch dominates; OPTS-237 measures it.
- Confidence: high. Would change it: OPTS-237 shows that it does.

### OPTS-168: N4: content-addressed store for every derived product

[Ticket](../planning/issues/tasks/OPTS-168-perf-n4-derived-store.md)

**Q1. Which product goes into the store first?**

- Options: (A) instancing meshes (owner approval, M-0189); (B) parsed O3D records; (C) mask arrays
- Evidence: brief in the ticket, lines 54 to 58; cites `crates/opts-game/src/settings_registry/static_merging.rs`
- **Decision:** As OPTS-164 Q1: the trace chooses.
- Reason: Same question.
- Confidence: medium. Would change it: The trace.

**Q2. Is the falsifier defined with the chain cache on in both arms?**

- Options: see the brief
- Evidence: brief in the ticket, lines 60 to 64; cites `crates/opts-bevy/src/texture/bc_mips.rs:124`
- **Decision:** As OPTS-164 Q2: chain cache on in both arms.
- Reason: Same question.
- Confidence: high.

**Q3. Which generator version goes into the key?**

- Options: see the brief
- Evidence: brief in the ticket, lines 66 to 70
- **Decision:** As OPTS-164 Q3: a `Cargo.lock` fingerprint; a lockfile change may empty the cache.
- Reason: Same question.
- Confidence: medium.

### OPTS-170: N6: pre-serialised spawn batches applied on the frame thread in chunks

[Ticket](../planning/issues/tasks/OPTS-170-perf-n6-spawn-batches.md)

**Q1. Close N6 now, or run the Spandau profile first?**

- Options: (A) Close N6 as falsified on the micro bench; (B) Run the Spandau profile (`OPTS_SYSTEM_TIMING`, five repetitions, `performance-measurement-protocol.md`), then decide (recommended); (C) Build the batch format anyway. Not recommended; the micro result is against it
- Evidence: brief in the ticket, lines 56 to 64
- **Decision:** Run the Spandau profile; if the apply share is small, close as no-go.
- Reason: The micro bench is against it, but the named map is untested.
- Confidence: medium. Would change it: The profile.

**Q2. Bevy 0.20 changes to spawn and hierarchy**

- Options: see the brief
- Evidence: brief in the ticket, lines 66 to 70
- **Decision:** An agent reads the Bevy 0.20 notes and records any change.
- Reason: They were not reachable before.
- Confidence: medium.

### OPTS-171: N7: mirror image reprojection (render at low rate, reproject in between)

[Ticket](../planning/issues/tasks/OPTS-171-perf-n7-mirror-reprojection.md)

**Q1. Build reprojection, keep the slower refresh only, or drop N7?**

- Options: (A) Keep the slower refresh only (recommended for now); (B) Build reprojection with a custom material and exclusion of virtual panels; (C) Close N7
- Evidence: brief in the ticket, lines 52 to 60
- **Decision:** Keep the slower refresh; decide on reprojection only after the three-way measurement.
- Reason: It is in the code, and reprojection is exact only for rotation.
- Confidence: medium. Would change it: The measurement.

**Q2. Which ticket governs N7 now?**

- Options: see the brief
- Evidence: brief in the ticket, lines 62 to 66
- **Decision:** One rule for OPTS-171, 180 and 189: slower refresh now, reprojection only after the measurement.
- Reason: The three tickets disagree.
- Confidence: medium.

### OPTS-172: N8: arc-length lookup tables for lane geometry (research)

[Ticket](../planning/issues/tasks/OPTS-172-perf-n8-arc-length-tables.md)

**Q1. Build the cumulative table, cache the lane samples, or both?**

- Options: (A) No table (recommended for the table); (B) Cache per-lane sample lists (the state note's small go); (C) Both. Not recommended until (B) is measured
- Evidence: brief in the ticket, lines 58 to 66
- **Decision:** Build neither the table nor the cache now.
- Reason: The table misses the 1e-9 m criterion, and OPTS-238 measured the sample build below 10 % of the pass. This differs from the brief, which would build the cache if OPTS-238 supported it.
- Confidence: medium. Would change it: A later measurement with a larger share.

**Q2. Change the 1e-9 m criterion?**

- Options: (A) keep 1e-9 m and accept no table (then only the cache is possible); (B) set the tolerance to the measured table error bound and say so in the ticket
- Evidence: brief in the ticket, lines 68 to 72
- **Decision:** Keep 1e-9 m.
- Reason: No table is built, so nothing needs a looser limit.
- Confidence: medium. Would change it: A table is built after all.

### OPTS-173: N9: static CSR collision grid and per-class traffic grids

[Ticket](../planning/issues/tasks/OPTS-173-perf-n9-class-collision-grids.md)

**Q1. Build the static CSR grid now, run the 1.5× bench first, or close?**

- Options: (A) Run the bench first (recommended); (B) Build the CSR grid now; (C) Close N9 as no-go. Reasonable if the bench shows less than 1.5× at 10k boxes
- Evidence: brief in the ticket, lines 58 to 66
- **Decision:** The bench has run; no CSR grid.
- Reason: 1.35 and 1.34 against the required 1.5 (OPTS-239).
- Confidence: high.

**Q2. Drop the per-class traffic grid?**

- Options: see the brief
- Evidence: brief in the ticket, lines 68 to 72
- **Decision:** Drop the per-class traffic grid from N9.
- Reason: It has no consumer.
- Confidence: medium. Would change it: A consumer.

### OPTS-174: C1: new crate `opts-spatial-lanes` (L2) for lane grids, arc-length tables and CSR collision

[Ticket](../planning/issues/tasks/OPTS-174-perf-c1-opts-spatial-lanes.md)

**Q1. New crate, or module in `opts-traffic-lanes`?**

- Options: (A) Module first (recommended); (B) New crate now, as the owner decided on 2026-12-11 (ADR 0065 approved)
- Evidence: brief in the ticket, lines 52 to 59
- **Decision:** Module in `opts-traffic-lanes` first; a crate only if the bench shows the need.
- Reason: As OPTS-184.
- Confidence: medium. Would change it: The bench.

**Q2. ADR 0065: when is it written?**

- Options: see the brief
- Evidence: brief in the ticket, lines 61 to 63
- **Decision:** ADR 0065 is written in the milestone that creates the crate.
- Reason: Nothing is built yet.
- Confidence: high.

**Q3. Which threshold applies to the obstacle pass?**

- Options: see the brief
- Evidence: brief in the ticket, lines 65 to 71; cites `crates/opts-benchmark/benches/traffic_step.rs:58`; also cites `crates/opts-traffic/src/gaps.rs` (short or outdated path, not found as written)
- **Decision:** No threshold until the baseline has run.
- Reason: 1 ms is an estimate.
- Confidence: medium. Would change it: The baseline.

### OPTS-175: C2: new crate `opts-omsi-view` (L1) for zero-copy views and the N5 sidecar

[Ticket](../planning/issues/tasks/OPTS-175-perf-c2-opts-omsi-view.md)

**Q1. Create `opts-omsi-view`, or improve the existing crates?**

- Options: (A) No new crate; safe copy removals in the existing reader and parser (recommended); (B) Create `opts-omsi-view` (L1) with memory mapping; (C) Create the crate with only the safe reader
- Evidence: brief in the ticket, lines 57 to 65
- **Decision:** No new crate and no memory mapping; safe copy removals in the existing crates, after the trace of OPTS-163.
- Reason: Least risk.
- Confidence: medium. Would change it: The trace.

**Q2. Which ADR applies?**

- Options: see the brief
- Evidence: brief in the ticket, lines 67 to 71
- **Decision:** No ADR until a measurement justifies the crate.
- Reason: Nothing to decide yet.
- Confidence: high.

### OPTS-176: C3: new crate `opts-derived` (L1) for the content-addressed store

[Ticket](../planning/issues/tasks/OPTS-176-perf-c3-opts-derived.md)

**Q1. Build the crate now, or keep it deferred until N4 is signed off?**

- Options: (A) Keep deferred (recommended); (B) Create `opts-derived` (L1) now
- Evidence: brief in the ticket, lines 51 to 58
- **Decision:** The crate stays deferred until two products use the store.
- Reason: No design needs it yet.
- Confidence: high.

**Q2. Cache size and clean-room rule**

- Options: see the brief
- Evidence: brief in the ticket, lines 60 to 64; cites `docs/src/adr/0002-clean-room-policy.md`
- **Decision:** 4 GiB. Derived data may stay in the user's cache; it is never committed, shipped or shared.
- Reason: The present cap, and the reading of ADR-0002 in the store design (D8).
- Confidence: medium.

### OPTS-177: C4: new crate `opts-frame-ledger` (L2) or extension of `opts-stream-budget`

[Ticket](../planning/issues/tasks/OPTS-177-perf-c4-opts-frame-ledger.md)

**Q1. New crate `opts-frame-ledger`, or an extension of `opts-stream-budget`?**

- Options: (A) Extend `opts-stream-budget` (recommended); (B) New L2 crate `opts-frame-ledger`
- Evidence: brief in the ticket, lines 51 to 58
- **Decision:** Extend `opts-stream-budget`; no new crate.
- Reason: The budget type, its users and its tests are there.
- Confidence: medium. Would change it: A design that the crate cannot hold.

**Q2. What p99 target applies during streaming?**

- Options: see the brief
- Evidence: brief in the ticket, lines 60 to 66; cites `docs/src/architecture/streaming-performance.md`
- **Decision:** The p99 target comes from the OPTS-165 baseline; 25 ms stays an estimate.
- Reason: The worst frame is above it today.
- Confidence: medium. Would change it: The baseline.

### OPTS-178: C5: new crate `opts-simd-math` (L1) for batched IDM and ground probes

[Ticket](../planning/issues/tasks/OPTS-178-perf-c5-opts-simd-math.md)

**Q1. Build a SIMD crate, write scalar SoA code first, or wait?**

- Options: (A) Scalar structure-of-arrays code first, measured (recommended; the ticket's owner decision says "start with a scalar version"); (B) The `wide` crate (stable; the state note gives Zlib OR Apache-2.0 OR MIT and Rust 1.90); (C) `std::simd`. The state note says it is nightly-only (snippets only, not fetched). Not recommended on the pinned stable toolchain
- Evidence: brief in the ticket, lines 57 to 65
- **Decision:** Scalar structure-of-arrays code first, measured; a crate only if that shows a gain.
- Reason: The owner asked to start with a scalar version.
- Confidence: high. Would change it: The bench.

**Q2. How much `unsafe` is allowed, and which ADR?**

- Options: see the brief
- Evidence: brief in the ticket, lines 67 to 69
- **Decision:** No `unsafe` unless Q1 fails; then one reviewed crate under OPTS-182.
- Reason: The existing policy.
- Confidence: high.

**Q3. Must the SIMD path match the scalar bits?**

- Options: see the brief
- Evidence: brief in the ticket, lines 71 to 75
- **Decision:** The SIMD path must match the scalar bits, so no FMA.
- Reason: The determinism rules rest on equal bits.
- Confidence: medium. Would change it: A change to ADR 0070.

### OPTS-180: Owner decision Q1: approve a mirror-refresh change on the ladder?

[Ticket](../planning/issues/tasks/OPTS-180-perf-q1-mirror-ladder.md)

**Q1. Start the halved refresh at level 1 or at level 2?**

- Options: (A) Level 1, as in code (recommended); (B) Level 2
- Evidence: brief in the ticket, lines 53 to 60
- **Decision:** Halved refresh starts at level 1.
- Reason: As in the code, with the larger saving.
- Confidence: medium. Would change it: The picture is visibly stale.

**Q2. Do ambient panes follow the ladder?**

- Options: see the brief
- Evidence: brief in the ticket, lines 62 to 64
- **Decision:** Ambient panes keep refreshing every eighth frame.
- Reason: Answered on 2026-12-26.
- Confidence: high.

**Q3. Measurement and visual check**

- Options: see the brief
- Evidence: brief in the ticket, lines 66 to 70
- **Open.** Recommendation: Compare levels 0 and 1 and check a mirror at speed.
- Reason: It needs a run and an owner look.

### OPTS-181: Owner decision Q2: generalise the streaming budget into a frame ledger, and accept a visible spawn delay?

[Ticket](../planning/issues/tasks/OPTS-181-perf-q2-frame-ledger-delay.md)

**Q1. Define the metric for the 30 % rule**

- Options: (A) Wall-clock time from the first streaming request to the last tile spawned, on a fixed flight, median of five runs (recommended); (B) Count of frames until the last tile; (C) Keep the 30 % as a placeholder with no metric
- Evidence: brief in the ticket, lines 50 to 58
- **Decision:** As OPTS-165 Q2; the fixed flight is the Spandau route.
- Reason: One metric for all tickets.
- Confidence: high.

**Q2. Is the 30 % value still right?**

- Options: see the brief
- Evidence: brief in the ticket, lines 60 to 64; also cites `opts-bevy-instancing/src/render_stats/frames.rs` (short or outdated path, not found as written)
- **Decision:** 30 % stays.
- Reason: The owner's decision of 2026-12-12.
- Confidence: high. Would change it: The baseline.

### OPTS-184: Owner decision Q5: approve ADR 0065 for the traffic index, and choose new crate or module

[Ticket](../planning/issues/tasks/OPTS-184-perf-q5-traffic-index-crate.md)

**Q1. Crate or module?**

- Options: (A) Module first, in `opts-traffic-lanes` (recommended); (B) New crate `opts-spatial-lanes`, as decided on 2026-12-11
- Evidence: brief in the ticket, lines 50 to 57
- **Decision:** Module first in `opts-traffic-lanes`; a crate only after the bench. This replaces "new crate" of 2026-12-11.
- Reason: The main gain (M-0185) landed without a crate, and the ticket itself deferred the choice to the bench.
- Confidence: medium. Would change it: The bench of M-0196.

**Q2. When is ADR 0065 written?**

- Options: see the brief
- Evidence: brief in the ticket, lines 59 to 63
- **Decision:** ADR 0065 is written when a crate is created.
- Reason: As the ticket says.
- Confidence: high.

### OPTS-185: Owner decision Q6: frame target for 60 fps versus 30 fps on the lower settings

[Ticket](../planning/issues/tasks/OPTS-185-perf-q6-frame-target.md)

**Q1. Which setting chooses 60 or 30 fps?**

- Options: (A) An explicit frame-target setting with two defaults, 60 on high and 30 on low (recommended); (B) Tie it to the ladder level (level 0 to 1 gives 60, the rest 30); (C) Tie it to a named graphics preset (if one exists; not checked by me)
- Evidence: brief in the ticket, lines 50 to 60
- **Decision:** The existing target-fps setting carries the value through the profiles: `performance` 30, `balanced` and `quality` 60.
- Reason: No new setting. In custom mode the governor does not react (`resolve.rs:14-32`), so there the value is only what a run is judged by. This differs from the brief, which adds a setting. It is pass or fail only once the owner accepts the measurement protocol.
- Confidence: medium. Would change it: The owner wants the governor to act on `performance`.

### OPTS-186: Owner decision Q7: measure the two other reference maps cold before any load-time decision?

[Ticket](../planning/issues/tasks/OPTS-186-perf-q7-cold-maps.md)

**Q1. Which two maps, and who runs the measurement?**

- Options: (A) The owner runs the cold protocol (§8 of the performance protocol) on two named maps, on their machine (recommended); (B) Defer until a later milestone
- Evidence: brief in the ticket, lines 50 to 57
- **Decision:** The owner runs the cold protocol on Spandau and Bad Hügelsdorf, with Köln as the third map.
- Reason: Same set as OPTS-163 Q2, with the same uncertainty.
- Confidence: medium. Would change it: The owner means other maps.

**Q2. Which load-time decision waits on this?**

- Options: see the brief
- Evidence: brief in the ticket, lines 59 to 63
- **Decision:** OPTS-163, OPTS-164 and OPTS-168 wait for it.
- Reason: They need the cold numbers.
- Confidence: high.

### OPTS-189: Owner decision Q10: accept a slightly delayed mirror picture (N7) to save CPU?

[Ticket](../planning/issues/tasks/OPTS-189-perf-q10-mirror-lag.md)

**Q1. Keep the slower refresh, or go further?**

- Options: (A) Keep the slower refresh, after a visual check (recommended); (B) Revert to full refresh; (C) Add reprojection (OPTS-171). Not for this decision; it needs its own measurement
- Evidence: brief in the ticket, lines 49 to 57
- **Decision:** Keep the slower refresh, after a check that covers rotation and translation.
- Reason: As OPTS-171.
- Confidence: medium. Would change it: The check fails.

**Q2. Which written rule governs the mirror picture?**

- Options: see the brief
- Evidence: brief in the ticket, lines 59 to 63
- **Decision:** The rule of OPTS-171 Q2 goes into M-0187.
- Reason: One written rule.
- Confidence: medium.

### OPTS-191: Replay format for saved sessions and traffic runs

[Ticket](../planning/issues/tasks/OPTS-191-perf-replay-format.md)

**Q1. Accept option C (input log with keyframes)?**

- Options: (A) Input log only; (B) Full state snapshot per step; (C) Input log with keyframes (ADR recommendation)
- Evidence: brief in the ticket, lines 61 to 69
- **Decision:** Accept ADR 0071, option C: input log with keyframes.
- Reason: It finds the first divergent keyframe. ADR 0071 allows the owner or a delegated reviewer to accept it.
- Confidence: medium. Would change it: The measured keyframe size.

**Q2. Keyframe interval and keyframe content**

- Options: see the brief
- Evidence: brief in the ticket, lines 71 to 73
- **Decision:** K = 64 with full state, as a starting value.
- Reason: A divergence can be inspected.
- Confidence: medium. Would change it: The measured size.

**Q3. Widen the §6 gate from six fields to the step-relevant state?**

- Options: see the brief
- Evidence: brief in the ticket, lines 75 to 77
- **Decision:** Widen the section 6 gate before any replay claim. This changes a determinism rule, so the owner applies the text.
- Reason: The six fields can match while other state differs.
- Confidence: medium.

**Q4. Which seed rule is right?**

- Options: see the brief
- Evidence: brief in the ticket, lines 79 to 81
- **Decision:** Correct the doc comment of `TrafficWorld::new` (`world.rs:54`) after one more search for a draw in the lane-change code.
- Reason: The only draw found is for route branches.
- Confidence: medium. Would change it: A draw is found.

**Q5. First scope**

- Options: see the brief
- Evidence: brief in the ticket, lines 83 to 87
- **Decision:** Traffic step only; saved sessions come later.
- Reason: The vehicle step has no bit-equality test.
- Confidence: medium.

### OPTS-238: cache lane sample lists and measure the obstacle pass

[Ticket](../planning/issues/tasks/OPTS-238-perf-lane-sample-cache-and-obstacle-pass.md)

**Q1. Waive the acceptance item "cache `arc_samples` per lane", since the measured sample build is under 10 % of the obstacle pass (ticket lines 78-80)?**

- Options: (A) Waive: no cache, close with the measured split (recommended); (B) Build the cache as a separate variant anyway; (C) Re-run the bench with the default settings before deciding
- Evidence: brief in the ticket, lines 90 to 97
- **Decision:** Waive the cache. The ticket stays open until its text is updated.
- Reason: The sample build is below 10 % of the pass in every run, although the numbers are noisy.
- Confidence: medium. Would change it: A repeat at default settings above 10 %.

**Q2. Memory per lane on the three reference maps.**

- Options: (A) Owner runs the loader and records the figure; (B) Accept the derived estimate (recommended)
- Evidence: brief in the ticket, lines 99 to 103
- **Decision:** Accept the derived estimate of memory per lane.
- Reason: It matters only if the cache is built.
- Confidence: medium.

### OPTS-239: CSR collision grid bench against the HashMap grid

[Ticket](../planning/issues/tasks/OPTS-239-perf-collision-grid-csr-bench.md)

**Q1. Accept the no-go for the CSR grid?**

- Options: (A) Accept the no-go; keep the HashMap grid (recommended); (B) Change only the hasher to an Fx-style hasher; (C) Re-measure with a lookup-only timing first
- Evidence: brief in the ticket, lines 104 to 112; cites `crates/opts-collision/src/grid.rs:10-12`
- **Decision:** Accept the no-go and keep the `HashMap` grid.
- Reason: 1.35 and 1.34 against the required 1.5, with identical results.
- Confidence: high.

**Q2. Is the remove cost of the HashMap grid a concern for tile unloading?**

- Options: (A) Measure the remove cost (recommended before any CSR revisit); (B) Skip it
- Evidence: brief in the ticket, lines 114 to 118
- **Decision:** Measure the removal cost only if CSR is considered again.
- Reason: It does not affect the no-go.
- Confidence: medium.

### OPTS-240: owner decision: how allocation counts are taken in benches and tests

[Ticket](../planning/issues/tasks/OPTS-240-owner-decision-unsafe-counting-allocator.md)

**Q1. Ratify the delegated choice of `stats_alloc` (option a), or allow `unsafe` in test and bench allocators (option b)?**

- Options: (A) Ratify decision 0075 (recommended); (B) Allow `#[allow(unsafe_code)]` in test allocators under a new ADR
- Evidence: brief in the ticket, lines 81 to 88; cites `docs/decisions/0075-counting-allocator-via-stats-alloc.md:5`
- **Decision:** Confirm decision 0075: `stats_alloc`.
- Reason: No `unsafe` in OPTS; MIT; no dependencies; already in use (`15b3ea0b`).
- Confidence: high.

### OPTS-242: measure the apply cost of tile spawns before any spawn batch

[Ticket](../planning/issues/tasks/OPTS-242-perf-spawn-batch-measurement.md)

**Q1. Who runs the Spandau profile baseline (five repetitions with `OPTS_SYSTEM_TIMING`)?**

- Options: (A) Owner runs it on their machine (recommended); (B) Close OPTS-170 on the micro bench alone; (C) Keep the ticket open and do nothing
- Evidence: brief in the ticket, lines 60 to 67; cites `crates/opts-benchmark/benches/spawn_batch.rs`
- **Open.** Recommendation: Run the Spandau profile five times.
- Reason: It needs the owner's machine and data.

**Q2. Should the micro bench be re-run with the `ChildOf` relationship instead of the plain `PartOf` component?**

- Options: (A) Yes (recommended); (B) No
- Evidence: brief in the ticket, lines 69 to 73
- **Decision:** Repeat the micro bench with `ChildOf`.
- Reason: It matches a real hierarchy.
- Confidence: medium.

### OPTS-311: Vehicle assets are not released on despawn

[Ticket](../planning/issues/bugs/OPTS-311-vehicle-assets-are-not-released-on-despawn.md)

**Q1. Which release policy for per-vehicle images and meshes?**

- Options: (A) Do not cache per-vehicle sources that are not path-backed; load them per spawn; (B) Hold the four caches through weak handles; (C) Reference count per vehicle and evict on the last despawn
- Evidence: brief in the ticket, lines 39 to 52; cites `crates/opts-bevy/src/model/cache.rs:39-53`, `crates/opts-bevy/src/model/o3d_loading/part_builder/texture_and_material.rs`; also cites `crates/opts-bevy/src/model/texture_and_material.rs:28` (short or outdated path, not found as written)
- **Decision:** Sources without a path are not cached; they load per spawn.
- Reason: Smallest change that stops the growth.
- Confidence: medium. Would change it: Spawn time gets noticeably worse.

### OPTS-331: Owner decisions from the cross-runtime proposals (CLAUDE.md touch rule, budget target, Anima metering)

[Ticket](../planning/issues/tasks/OPTS-331-owner-decisions-from-cross-runtime-proposals.md)

**Q1. May the touch rule change after OPTS-328?**

- Options: (a) keep it until measured; (b) change it now
- Evidence: `docs/dev/research/opts-240-323-331-owner-briefs-2027-01-01.md` section 3.1
- **Decision:** Keep the rule until OPTS-328 has a measurement. No rule text changes now.
- Reason: It prevents a failure that has happened, and the saving is not measured.
- Confidence: high. Would change it: The measurement of OPTS-328.

**Q2. Which time target must the predicted-cost budget of OPTS-329 meet?**

- Options: (a) frame target; (b) time to last tile; both
- Evidence: `docs/dev/research/opts-240-323-331-owner-briefs-2027-01-01.md` section 3.2
- **Decision:** 60 fps on high and 30 fps on low settings, and at most 30 % growth of the time to the last tile.
- Reason: Owner decisions of 2026-12-11 and 2026-12-12. The frame target is not pass or fail until the owner accepts the measurement protocol.
- Confidence: medium. Would change it: The OPTS-165 baseline.

**Q3. Are Anima steps metered before the runtime exists?**

- Options: (a) no; (b) yes
- Evidence: `docs/dev/research/opts-240-323-331-owner-briefs-2027-01-01.md` section 3.3
- **Decision:** No. The step budget of the specification stays the rule; metering waits for the runtime.
- Reason: There is nothing to measure yet.
- Confidence: high.

## Rule change for the owner to apply

This record does not change the determinism page.

**Replay check (OPTS-191 Q3).** Proposed addition to `docs/src/architecture/determinism-replays.md` section 6, which
also extends item 5 of [decision 0070](0070-determinism-rules.md):

> Before a feature claims replay support, the state hash covers every field that a later step reads, not only
> `id`, `lane`, `s`, `speed`, `accel` and `lateral`. It is compared at every keyframe and at the end of the run.

## Consequences

- [Decision 0071](0071-replay-format.md) is accepted by this record (OPTS-191). No feature claims replay support until the check exists and passes.
- OPTS-239, OPTS-240 and OPTS-331 are done: this record answers their last open item.
- OPTS-241 is no longer blocked by OPTS-240; its status is left to its own ticket.
- All other work that follows stays in the ticket named in each heading. This record changes no code.
