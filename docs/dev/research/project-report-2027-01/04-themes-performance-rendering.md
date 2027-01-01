# Project report, part 04: themes A1 and A2 (performance, rendering)

Status as of 2027-01-01 (UTC), from `origin/master` at `df9593de`. Covers every open ticket (status not `done` or `dropped`) under `docs/planning/issues/` whose title or labels put it in performance or rendering. Content, maps, vehicles and simulation are in [05](05-themes-content-vehicles-sim.md).

Scope notes:
- Anima language tickets (ISS-252, ISS-255 to ISS-263) belong to the language theme. Only the Anima performance epics are here (ISS-320 to ISS-323, ISS-330).
- Audio (ISS-073, ISS-277, ISS-296, ISS-304, ISS-305), file-format readers (ISS-102 to ISS-124) and the crate split epics are excluded.
- "In progress" and "blocked" count as open. Decision briefs are desk-prepared (2026-12-31); the owner has not confirmed them.
- Commit hashes were checked with `git merge-base --is-ancestor <hash> origin/master`. All cited hashes below are on master unless marked otherwise.

## Summary

| Theme | State | One-line evidence |
| :--- | :--- | :--- |
| A1 Performance | **partly working** | Four critical frame-cost fixes are merged (spawn cap, mirror cadence, tile-coordinator lookup, traffic tick). None has a confirmed after-measurement. Most of the N- and C-items are backlog with no code. Three spikes were answered "no-go as specified" on the desk. |
| A2 Rendering | **partly working** | Glass and ambient-occlusion (AO) copies reach traffic, trains and scenery on master. Sign-off is open on every visual check. Snow and cab-rain tickets have code traces only. Water, alpha and texture-harness items are mostly backlog. |

Blocking factor for both: the decisive numbers and looks need runs on the owner's machine (idle machine, installed maps, game runs, visual checks). The agents cannot produce them from the repository.

---

## A1. Performance

### A1.1 Open tickets

Status as written in the ticket header. "no brief" = the ticket has no Decision brief section.

**Critical and high, in progress or decided**

| ID | Status | Title (short) | Open item |
| :--- | :--- | :--- | :--- |
| ISS-157 | in-progress, critical | Tile subtree spawn causes 40 to 80 ms frames | Entity cap merged (`a7bfeb65`, PR #38). Measurement and game check open. |
| ISS-158 | in-progress, critical | Two mirror cameras cost about 9 ms of a 17 ms frame on Spandau | Cadence merged (`962e766f`, code `8e925e37`). Five-repetition Spandau measurement open. |
| ISS-160 | in-progress, critical | Tile-parse coordinator: `is_known` scans the queue | Indexed lookup merged (`c2942f39`, code `95eaa2bd`), in-flight limit by core count (`6efed867`). Cold and warm timing open. |
| ISS-180 | in-progress, critical | Owner decision Q1: mirror refresh on the ladder | Decided 2026-12-11 (halve from level 1 or 2). In code from level 1 (`8e925e37`). Measurement open. |
| ISS-189 | in-progress, high | Owner decision Q10: accept a delayed mirror picture | Decided 2026-12-11. Slower refresh in code (`8e925e37`). Visual check against noise floor open. |
| ISS-162 | in-progress, high | Allocation per traffic step and per bake | Per-step counts recorded. Per-bake count and fix not started. No commit. |
| ISS-164 | in-progress, high | Derived products are cached ad hoc | Design and measurement plan written 2026-12-31 (branch `agent/iss164`). No store code. |
| ISS-191 | in-progress, high | Replay format for saved sessions and traffic runs | ADR 0071 drafted as proposed (`63b3a65b`, option C, input log with keyframes). Not accepted. |
| ISS-070 | in-progress, low | Tile streaming has no async chunk jobs | Async parse job merged (`6594cbb7`). Measurement and M-0024 test open. Header says low; the board should be checked. |

**Critical and high, backlog (no code)**

| ID | Status | Title (short) | Open item |
| :--- | :--- | :--- | :--- |
| ISS-165 | backlog, critical | N1: frame work-budget ledger across systems | Adopted 2026-12-11. No design or code. Blocks C4 (ISS-177). |
| ISS-181 | backlog, critical | Owner decision Q2: frame ledger, visible spawn delay accepted? | Decided 2026-12-11. Not in code. |
| ISS-185 | backlog, critical | Owner decision Q6: 60 fps versus 30 fps on lower settings | Decided 2026-12-11 (60 high, 30 low). Not in code. |
| ISS-186 | backlog, critical | Owner decision Q7: measure the two other reference maps cold | Decided. Measurement not done. |
| ISS-161 | backlog, high | Ground composition allocates per pixel on the frame path | Approved, not started. Owner re-scoped 2026-12-21 to "trace first". |
| ISS-168 | backlog, high | N4: content-addressed store for every derived product | Adopted. Choose after the cold-cost trace. |
| ISS-169 | backlog, high | N5: index sidecar for zero-parse record views | Desk spike 2026-12-27: no-go as specified. Scanner count in ISS-241, blocked by ISS-240. |
| ISS-170 | backlog, high | N6: pre-serialised spawn batches | Desk spike: no batch format until apply cost is measured (ISS-242). |
| ISS-171 | backlog, high | N7: mirror image reprojection | Adopted with the mirror change. No code. Recommendation: slower refresh now, reprojection only after measurement. |
| ISS-174 | backlog, high | C1: new crate `opts-spatial-lanes` | Approved 2026-12-11. Crate does not exist. Recommendation: wait for the ISS-238 baseline. |
| ISS-176 | backlog, high, deferred | C3: new crate `opts-derived` | Deferred until N4 is signed off. |
| ISS-178 | backlog, high | C5: new crate `opts-simd-math` | Measure first. Not started. Needs `unsafe` policy (ISS-182, done). |
| ISS-184 | backlog, high | Owner decision Q5: ADR 0065 and traffic-index crate or module | ADR approved, crate not created. Re-check after the M-0196 bench. |
| ISS-242 | backlog, high | Measure apply cost of tile spawns before any spawn batch | Micro bench on `agent/iss242`. Spandau profile run open (owner's machine). |
| ISS-322 | backlog, high, epic | Anima budget and cost measurement | no brief. Depends on Anima work. |
| ISS-326 | backlog, high, epic | Benchmark provenance and replay-driven measurement (P3, P5, P6) | no brief. Prerequisite for ISS-327, ISS-329, ISS-330. |
| ISS-314 | backlog, high, epic | Route-aware tile streaming priority | no brief. Blocked by ISS-318. |
| ISS-240 | backlog, high | Owner decision: how allocation counts are taken in benches and tests | Agent decided 2026-12-27: `stats_alloc` as dev-dependency, no `unsafe`. Crate not yet added (licence and supply-chain check open). Needs owner confirmation. |

**Medium and low**

| ID | Status | Title (short) | Open item |
| :--- | :--- | :--- | :--- |
| ISS-159 | backlog, high | Static merging (instancing layer c) | Setting `graphics.static_merging` merged (`87bf1ea6`, off by default). Bench and game check open, blocked by installed game data. |
| ISS-163 | backlog, medium | OMSI tiles and meshes are read whole | Margin B chosen 2026-12-25. Cold-load trace of three maps not run. |
| ISS-167 | backlog, medium | N3: compile vehicle scripts to a flat tape (research) | Spike 2026-12-27: no-go for the tape as specified. Measurement in ISS-237 (done). |
| ISS-172 | backlog, medium | N8: arc-length lookup tables (research) | Spike: no-go for the cumulative table. Small go for lane-sample cache (ISS-238). |
| ISS-173 | backlog, medium | N9: static CSR collision grid and per-class grids | Spike: traffic half no-go. Static CSR waits for ISS-239 (1.5x bench). |
| ISS-175 | backlog, medium | C2: new crate `opts-omsi-view` | Owner 2026-12-11: measure first. No crate. |
| ISS-179 | backlog, medium, deferred | C6: custom GPU-driven culling | Deferred by owner 2026-12-11. No milestone. |
| ISS-238 | backlog, medium | Cache lane sample lists and measure the obstacle pass | Not Ready. Measurement first. |
| ISS-239 | backlog, medium | CSR collision grid bench against the HashMap grid | Not Ready. The 1.5x criterion decides. |
| ISS-241 | backlog, medium | Allocation count and timing of the OMSI tile scanner | Blocked by ISS-240. Needs one loaded tile and an idle machine. |
| ISS-311 | backlog, medium | Vehicle assets are not released on despawn | Memory growth on despawn. Recommendation A (per-vehicle sources). no commit. |
| ISS-323 | backlog, medium | Anima performance: owner decisions D1 to D5 | no brief. Decisions unrecorded. |
| ISS-320 | backlog, medium, epic | Anima compile speed | Blocked by ISS-260 (Anima lexer, in progress). |
| ISS-321 | backlog, medium, epic | Anima run speed and memory per instance | Blocked by ISS-262 and ISS-323. |
| ISS-327 | backlog, medium, epic | Chain-cache key from a generator fingerprint (P1) | Blocked by ISS-326. |
| ISS-328 | backlog, medium, epic | Fixtures at run time, no post-restore touch (P2) | Blocked by ISS-331 (owner decisions, cross-runtime). |
| ISS-329 | backlog, medium, epic | Stream budget with predicted milliseconds and AIMD (P4) | Blocked by ISS-326. |
| ISS-330 | backlog, low, epic | Count Anima rule steps in the frame ledger (P7) | Blocked by ISS-326 and ISS-331. |
| ISS-315 | backlog, medium, epic | Offline portal and cell visibility for map tiles | no brief. |
| ISS-316 | backlog, medium, epic | Far-field traffic tiers with exact lane-queue handoff | no brief. |
| ISS-318 | backlog, medium, epic | Replay-driven frame benchmark from the scripted drive | no brief. Prerequisite for ISS-314 and ISS-317. |

### A1.2 Done on master (evidence)

| ID | Commits on master | What it delivered |
| :--- | :--- | :--- |
| ISS-155 | `26229920`, `b1fefaa0` | Fixed measurement protocol and idle-machine rule (M-0183). |
| ISS-156 | `5cddc00a`, `6fd93131`, `c24257e6`, `f3fbb22c`, `816c4779` | Traffic tick: skip blocks, logarithmic leader and follower lookups, reuse agents-by-lane map (M-0185). |
| ISS-190 | `f64ea7fd` | N2 spike findings: snapshot-then-commit, no-go as specified (proposed). |
| ISS-236 | `0a1a492e` | Script path looks up written variables instead of scanning (M-0194). |
| ISS-237 | `c9b306c0` | Script VM dispatch bench for the tape decision. |
| ISS-182 | `47721893` (PR #55), `4d6b5650` | Owner decision: `unsafe` allowed in one reviewed crate for memory mapping and SIMD. |
| ISS-243 | `a63a5730` | Chrono-overlay prefetched base parse decision (recorded). |
| ISS-030 | `4b729a36` | Settings frame-time test relative to an idle base. |

Partial fixes that are merged but whose ticket is still open: ISS-157 (`a7bfeb65`), ISS-158 (`962e766f`, `8e925e37`), ISS-160 (`c2942f39`, `95eaa2bd`, `6efed867`), ISS-070 (`6594cbb7`), ISS-159 (`87bf1ea6`), ISS-191 (`63b3a65b`, draft).

### A1.3 Owner decisions needed

| ID | Decision | Owner provides |
| :--- | :--- | :--- |
| ISS-180 (Q1) | Level 1 stands (code as is) | Confirmation. Option B (level 2) is the alternative. |
| ISS-189 (Q10) | Accept a delayed mirror picture, with a check covering rotation and translation | One line in M-0187 naming the accepted delay and check |
| ISS-181 (Q2) | Metric and reference flight (the Spandau flight in the streaming doc) | Confirmation; a different value only after the ISS-165 baseline |
| ISS-185 (Q6) | 60 fps on high, 30 fps on low: which option (A, B or C) | Choice of setting |
| ISS-186 (Q7) | Name the two other reference maps; cold run | Map names and the run |
| ISS-165 | Is the 50 ms milestone the p99 target? | Confirmation or a different number |
| ISS-161 | Option B (trace first) or C | Choice, plus one trace run with the split span |
| ISS-164 / ISS-168 | R10 as is, or "first product chosen by the trace" | Choice after the trace. Brief says do not choose yet. |
| ISS-162 | Record "no global allocator" in the ticket | Decision record (agent can write once owner agrees) |
| ISS-171 / ISS-189 | "Slower refresh now; reprojection only after measurement" | One rule recorded |
| ISS-184 | Crate decision of 2026-12-11 may be re-checked after the bench | Confirmation |
| ISS-191 | Accept ADR 0071 (option C, keyframe K = 64 as start) | Acceptance by owner or delegated reviewer |
| ISS-240 | Agent's `stats_alloc` choice | Confirmation; supply-chain check of the crate |
| ISS-070 | Choice (b) now, then (a) after the second-map measurement | Choice, plus one game run per setting |
| ISS-167 | Optional: op-kind counts from a game run | Counts (only if the question is still wanted) |

### A1.4 Data and machine needed

- **Owner's idle machine**, one window, for: five-repetition Spandau flight (ISS-157, ISS-158, ISS-165, ISS-170), cold and warm tile timing (ISS-160), Spandau profile run (ISS-170, ISS-242), scanner timing (ISS-241).
- **Three installed maps** for cold-load traces: Spandau plus the two other reference maps (ISS-186). One trace set serves ISS-163, ISS-164, ISS-165 and ISS-168 (the briefs say so).
- **Game lock** held for every game run; the benches need an idle machine (no parallel builds, see CLAUDE.md section 4).
- **Lab machine** for ISS-309 (frame time with the spawn menu open) is in [05](05-themes-content-vehicles-sim.md).
- No measurements are in the repository yet that show an after-number for the merged fixes. The status rows of ISS-157, ISS-158 and ISS-160 say so.

### A1.5 Recommended order

1. **One measurement session on the owner's machine** (Spandau flight ×5, cold traces of three maps, bench runs). This single session unblocks ISS-157, 158, 160, 165, 163, 164, 168, 170, 186.
2. **Owner decisions Q2 and Q6** (ISS-181, ISS-185). They set the frame target the ledger (ISS-165) must meet. Then design N1 and decide whether C4 (ISS-177) needs a new crate.
3. **Close the no-go spikes on paper**: record ISS-167, 169, 170, 172, 173 as decided, with the surviving small items (ISS-238, 239) as the only work.
4. **Allocation counting**: owner confirms ISS-240, the crate is added after its licence check, then ISS-241 and ISS-162.
5. **Derived store**: choose ISS-164 / ISS-168 after the cold trace; C3 (ISS-176) only after that.
6. **Mirror follow-ups**: ISS-189 visual check, then ISS-171 reprojection only if the slower refresh is not enough.
7. **Benchmark methodology**: ISS-326 first, then ISS-327, 329, and ISS-318 before ISS-314 and ISS-317.
8. **Not for 1.0**: Anima performance (ISS-320 to ISS-323, ISS-330) waits for the Anima parser; C6 GPU culling (ISS-179) stays deferred; ISS-315 and ISS-316 are post-1.0 unless a map needs them.

Honest state: **partly working**. The critical frame-cost work is in code, but the gains have not been measured on the reference flight, and the two frame-target decisions (ISS-181, ISS-185) are not yet in code.

---

## A2. Rendering

### A2.1 Open tickets

**Glass and ambient occlusion (AO), milestones M-0175 and M-0176**

| ID | Status | Title (short) | Open item |
| :--- | :--- | :--- | :--- |
| ISS-136 | in-progress, high | Window glass brightens and speckles with SSAO | Cause fixed (`a9a5f0f9`, on master). Visual sign-off of cabin view with AO on open. |
| ISS-141 | in-progress, high | Visual check: AI traffic vehicles with and without AO | Van and Civic pairs measured (`1d1c1aa5`). Other vehicles, skipped panes, owner look open. |
| ISS-132 | in-progress, low | Glass material extension and routing | Glass copy with shader (`d6640869`). Unticked story boxes remain. |
| ISS-133 | backlog, low | Pure mapping and classification of the AO override | Desk note only. No commit. |
| ISS-134 | backlog, low | Interplay with the AO setting | Desk note only. No test commit. |
| ISS-135 | in-progress, low | Visual check of glass with AO | Owner accepted before and after images (`fc48e17f`). Bookkeeping and human sign-off open. |
| ISS-137 | in-progress, low | Pool the glass copies per base material | Pool in code (`2f8a66cf`). Research note: misses when `OPTS_INSTANCING` is off. |
| ISS-138 | in-progress, low | Glass copies on traffic vehicles | Store reaches AI traffic (`0b3392b6`). Bus 20 to 30 m check open. |
| ISS-140 | in-progress, low | Glass copies on scenery and tile models | Store threaded through (`1214b8ff`, `f1b9a97a`). Visual checks open. |
| ISS-142 | in-progress, medium | Visual check: train windows from a platform | Light-map code (`efe570e2`). Capture and owner look not done. |
| ISS-143 | backlog, medium | Visual check: scenery facade at street level | Decision 0085: facade picked in game run. Capture not done. |
| ISS-144 | in-progress, low | Scenery light maps on glass: check the exclusion | Decision 0072 in code (`86701345`). Night capture and owner look open. |

**Weather, water, terrain, exhaust**

| ID | Status | Title (short) | Open item |
| :--- | :--- | :--- | :--- |
| ISS-148 | in-progress, medium | Snow on splines, roads and trees flickers with camera distance | Code trace only (`f28d5441`). Defect, decided 2026-12-21. Three-distance game capture first. |
| ISS-149 | in-progress, low | Rain inside the bus; snow setting does nothing | Code trace only (`695fed98`). Decision: keep the cab clear. Cab capture in rain and snow first. |
| ISS-150 | in-progress, low | Exhaust puffs are grey spheres, not smoke | Decision 0064 (soft billboard) accepted 2026-12-21 (`dbd36807`). No code. |
| ISS-290 | in-progress, critical | Water: per-map water textures and the `[water]` marker rule | Nothing committed in the ticket. Check one OMSI screenshot on a shore tile before any change. |
| ISS-071 | in-progress, high | One height service, normal stitching, water waves, Rheinhausen object | Height query, normals and waves on master (`0c31321d`, `1336008b`, `d5b24fbf`). Seam screenshot and Rheinhausen object open. |
| ISS-297 | in-progress, medium | Read `Weather fog and clouds.cfg`; remove hard-coded fallback lighting | Brief: option 1. No commit. |
| ISS-294 | backlog, high | Physical light calibration with cited reference values | Brief: short list of values the reference test needs. Judged on ISS-292 views. |
| ISS-293 | in-progress, high | Coverage-preserving alpha mips and alpha-to-coverage | Brief: (b) now; (a) or (c) after MSAA cost measured. No commit. |
| ISS-292 | backlog, high | Reference-view sweep for the A/B run (6 to 8 views, three maps) | Choose three maps and views. Prerequisite for ISS-290, ISS-294. |
| ISS-295 | backlog, medium | Q-ART-01 sign check: screenshot in a right-hand curve | One check covering alpha and beta. |

**Texture, alpha and mesh pipeline (harness items from M-0054)**

| ID | Status | Title (short) | Open item |
| :--- | :--- | :--- | :--- |
| ISS-299 | in-progress, high | `[matl_alpha] 0` must ignore texture alpha | Brief: B. No commit. |
| ISS-300 | backlog, high | F-TEXT-NOT-SHOWN (408): text textures fed by named string variables | Brief: B, then A for the residue. |
| ISS-301 | backlog, high | F-GEOM-OUTSIDE and F-XFORM-SCALE (104): harness false verdicts | Brief: B with a seeded-fault test. |
| ISS-302 | backlog, high | F-MESH-PROTECTED (1,644): keyed meshes the decoder rejects | Brief: option 1, run once, counts recorded. |
| ISS-303 | backlog, high | F-MESH-MISSING (343): `.o3d` absent from the installation | Brief: option 1; option 2 (repair by name, logged) if more visible objects are wanted. |
| ISS-130 | in-progress, low | Texchange masters not resolved | Default entry resolved (`5599cbf4`). Variable-driven selection open. Needs clean-room approval for script reading. |
| ISS-099 | in-progress, high | Settle the base folder of `[mesh]` in `model.cfg` | Decided from install counts (`c0a3b88e`). In-game check Q-R01 open. |
| ISS-100 | in-progress, high | Texture fallback chain against spec and code | Implemented and tested (`dfc7c169`). In-game fallback test (Q-R03) not run. |
| ISS-101 | in-progress, low | Dangling bump-map and scenery texture references | Binding and fallback on master (`dfc7c169`). Runtime tests and look open. |
| ISS-317 | backlog, medium, epic | DDS mip loading sized by projected texture size | no brief. Blocked by ISS-318. |
| ISS-058 | in-progress, low | MAN EN92 bus roof partly transparent | Fixed in code (`82079af5`). Game screenshot not recorded. Brief: policy decision A or not. |

**Cameras**

| ID | Status | Title (short) | Open item |
| :--- | :--- | :--- | :--- |
| ISS-306 | backlog, low | Default bus camera too close; trailer not fully visible | Brief: B (or A as a quick step). |
| ISS-307 | backlog, low | Cockpit view cannot be zoomed | Brief: (b), cockpit only. |
| ISS-308 | backlog, low | Camera does not follow the steering | Brief: (a); owner sets a maximum pan angle first. |
| ISS-310 | backlog, low | Ego view linked to the player character missing | Brief: (a), it is an addition. |

**Done on master (rendering)**

| ID | Commits | What |
| :--- | :--- | :--- |
| ISS-016 | `6395d448` | Scenery textures follow the snow cover on change. On-screen evidence stays on M-0121. |
| ISS-139 | `504cff2f`, `deb4c66f` | Glass copies on trains; run-time exclusion pinned by tests. Visual check is ISS-142. |
| ISS-193 | `d25eb25d` | Transmap log label: closed as obsolete; orphan file removed. |

### A2.2 Owner decisions needed

| Ticket | Decision | Owner provides |
| :--- | :--- | :--- |
| ISS-136 | Limit value for AO on glass (B, A only if B cannot reach 0) | Limit value and cabin sign-off with AO on |
| ISS-141, ISS-142, ISS-143 | Look at the pairs (`m0176/pair/`, `pair2/`) | Owner look, then one line in M-0176 |
| ISS-148 | Three-distance game capture with same weather and time | Permission and the game run |
| ISS-149 | Keep the cab clear of precipitation (decided); windscreen overlay check | Cab capture in rain and snow |
| ISS-150 | Target look (soft billboard, 0064) and texture source | Confirmation |
| ISS-290 | Water look against one OMSI screenshot of a shore tile | Project-lead screenshot. The agent must not copy OMSI images into the repo (CLAUDE.md §8). |
| ISS-071 | Flat water: option A (parity test first) or B (now, A later) | Choice |
| ISS-293 | Alpha-to-coverage: (a) vs (c) after MSAA cost is measured | Measurement, and whether per-class cutoffs are in scope (brief: defer) |
| ISS-294 | Short list of light values; step the Vivid values | Judgement on ISS-292 reference views |
| ISS-292 | Three maps with different character (river or shore, city, rural) and 6 to 8 views | Selection |
| ISS-058 | Policy A or not; game screenshot with camera position | Screenshot, and whether `82079af5` changed the roof or only a test |
| ISS-130 | Script reading under the clean-room rule | Approval and a game check of one variant vehicle |
| ISS-306 / ISS-308 | Camera: option B; max pan angle | Angle value |

### A2.3 Data and machine needed

- **Game runs** with the game lock: three-distance snow capture (ISS-148), cab capture in rain and snow (ISS-149), night capture for glass light maps (ISS-144), train window from a platform (ISS-142), scenery facade at street level (ISS-143).
- **Visual checks by the owner**: glass pairs (ISS-135, ISS-138, ISS-140, ISS-141), cabin AO (ISS-136), Q-ART-01 curve (ISS-295).
- **Installed maps and one OMSI screenshot** of a shore tile (ISS-290). Screenshots of OMSI content stay outside the repo.
- **Reference-view sweep** (ISS-292) needs the three maps chosen first.
- **MSAA cost measurement** (ISS-293) needs the performance measurement window in [A1.4](#a14-data-and-machine-needed).

### A2.4 Recommended order

1. **Fix the reference set** (ISS-292: three maps, 6 to 8 views). Everything in water, light and alpha uses it.
2. **One game session** for the captures that are already specified: snow at three distances (ISS-148), cab in rain and snow (ISS-149), night glass (ISS-144), train window (ISS-142). Then the owner's looks in one pass (ISS-135, 136, 138, 140, 141, 143).
3. **Close the glass chain**: ISS-132, 133, 134 (AO classification and interplay, tests-first), ISS-137 (pool gap when `OPTS_INSTANCING` is off, a test on the loader path), then the AO sign-off.
4. **Water and terrain**: ISS-290 after one screenshot check; ISS-071 flat-water decision, then the seam screenshot.
5. **Texture and alpha pipeline**: ISS-299 (B), ISS-301 (harness, seeded-fault test first, so real defects still fail), ISS-300, ISS-302 and ISS-303 run once with counts recorded. These change verdicts in the M-0054 harness, not the game.
6. **Light and alpha mips**: ISS-297 (option 1), ISS-293 (b), then ISS-294 stepwise on the reference views.
7. **Cameras and effects** (low priority): ISS-150 (decided look, needs code), ISS-306 to ISS-310.
8. **Texture bookkeeping** (ISS-099, 100, 101, 130): confirm the chosen rules, then their in-game checks.

Honest state: **partly working**. The glass copies are in code across the three vehicle paths, and the AO fix is on master, but no visual sign-off is recorded yet. Snow and cab-rain tickets have traces only. The water, light and alpha items are decisions waiting for reference views, and the harness items are backlog.

**Blocked** (items that cannot move without outside input): ISS-148, 149, 142, 143, 144 (game captures); ISS-290 (OMSI screenshot from the project lead); ISS-317 (waits for ISS-318).

---

## A. Cross-cutting findings

1. **Master has two WIP commits that were never built.** `8c0df16d` (ISS-042, electric state of charge) and `689d801f` (ISS-052, component swaps) are titled `wip(...): uncommitted agent work, not built`, and their messages say the pre-commit hook was skipped. CLAUDE.md §2 and §5 forbid merging unchecked code. Both need a gate run or a revert; this belongs to the vehicle theme, recorded here because it is in master history. Not changed in this report.
2. **Many "done" claims are partial.** Several open tickets cite merged commits in their status row, but the measurement or the visual check is still open (ISS-157, 158, 160, 136, 135). Treat the status as "code merged, outcome unverified".
3. **Decision briefs are desk-prepared** (2026-12-31 by a research agent). They recommend options; they do not record an owner decision unless the ticket says "owner decided".

## Sources

- Ticket files: `docs/planning/issues/{tasks,epics,bugs,stories,gaps}/ISS-*.md`, read from `origin/master` at `df9593de`.
- Commit checks: `git merge-base --is-ancestor <hash> origin/master`, run in this worktree.
- Scratch data: `/home/user/opts-scratch-logs/report/open.txt` (open list), `/home/user/opts-scratch-logs/report/perf-briefs.txt`, `render-briefs.txt`, `cv-briefs.txt` (brief extracts).
