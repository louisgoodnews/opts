# Project report, part 05: themes A3 and A4 (content and maps, vehicles and simulation)

Status as of 2027-01-01 (UTC), from `origin/master` at `df9593de`. Covers every open ticket (status not `done` or `dropped`) under `docs/planning/issues/` whose title or labels put it in content and maps or in vehicles and simulation. Performance and rendering are in [04](04-themes-performance-rendering.md).

Scope notes:
- Excluded as other themes: audio (OPTS-073, OPTS-277, OPTS-296, OPTS-304, OPTS-305), file-format readers and spec bookkeeping (OPTS-102 to OPTS-124), the crate split epics, gate and CI tooling (OPTS-232, OPTS-235, OPTS-278), and product or economy items (OPTS-046, OPTS-047, OPTS-048, OPTS-050, OPTS-051, OPTS-053).
- "In progress" and "blocked" count as open. Decision briefs are desk-prepared (2026-12-31); the owner has not confirmed them.
- Commit hashes were checked with `git merge-base --is-ancestor <hash> origin/master`.

## Summary

| Theme | State | One-line evidence |
| :--- | :--- | :--- |
| A3 Content and maps | **blocked** for the map defects, **partly working** for map features | Six map defects (three Ahlheim, Köln, Bremen, Berlin) are backlog. Each needs a screenshot or a position from the project lead. AI buses on the maps are merged in four commits; the release measurement and in-game check are open. |
| A4 Vehicles and simulation | **partly working** | About fifteen fixes are on master (doors, wipers, rail tracks, creep, free-drive boarding, cash desk, start recipes). Almost every one waits for a game-run check. The vehicles-from-pictures chain is not started and has a legal question open. |

Two items to fix in the repository regardless of the report: the WIP commits `8c0df16d` (OPTS-042) and `689d801f` (OPTS-052) are on master and were never built (see section C).

---

## A3. Content and maps

### A3.1 Open tickets

**Map defects (reports from the project lead)**

| ID | Status | Title (short) | Open item |
| :--- | :--- | :--- | :--- |
| OPTS-276 | backlog, high | Ahlheim V5 Eichenhöhe Bf: curbs below the ground; one slab over the road | Brief: C (ask for screenshots), then A with a map-wide probe. No commit. |
| OPTS-280 | backlog, high | Ahlheim V5 Eichenhöhe Bf: platforms below the asphalt plane | Brief: A. Needs platform position (taxi or track side) and screenshot. |
| OPTS-279 | backlog, high | Bus-stop sign fonts too small (any stop of Ahlheim V5) | Brief: C, with A meanwhile. Needs the screenshot and the size the owner expects. |
| OPTS-282 | backlog, medium | Köln and Ahlheim ground decals: hatch island 10 cm above the asphalt | Find the reference first (the ticket's first box). Needs a height reference. |
| OPTS-283 | backlog, medium | Bremen Borchsholt: street texture | Brief: A, with C in parallel. Needs description, screenshot, report date and camera position. |
| OPTS-284 | backlog, medium | Berlin Westerwaldstraße: floating cars | Brief: A. Needs place, time of report and screenshot. |
| OPTS-060 | in-progress, high | Barriers at Falkensee Bahnhof turned wrongly | Crossing arms turned 90 degrees (`89c0025f`, test in `tile/tests.rs`). Fails-on-parent result not recorded. One game check open. |

**Content fidelity and map data**

| ID | Status | Title (short) | Open item |
| :--- | :--- | :--- | :--- |
| OPTS-291 | in-progress, critical | Content fidelity pass: pedestrians, parked and driving cars, Hamburg, Wuppertal stations, T-crossings | Brief: A (if no junction arrives, B). Measure first on Köln (the plan's step 1), then A if Köln meets the target. Owner reads each entry's trace. No commit in the ticket. |
| OPTS-105 | in-progress, low | Re-count the map tiles that exist; fix the spec figure | Partly resolved (`bf4383b3`). The spec's 11,471 figure is not reproduced. Route-required count open. |
| OPTS-128 | in-progress, medium | AI buses on the mini map and full-size map | Stages 1 to 4 on master (`caf982db`, `ca4f8e64`, `846cea3f`, `8f7c9ebf`). Docs stage done 2026-12-29. Stage 5 (release-build measurement, full workspace test) and in-game visual check open. |
| OPTS-054 | backlog, low | Roaming emergency and service vehicles depend on `global.cfg` | Decided 2026-12-27 (decision 0084): roaming uses the map's group lists and density. One-map game check open. Siren priority stays in M-0049 Phase E. |
| OPTS-197 | in-progress, medium | Mesh fidelity: project-lead sign-off and size-limit regression test | Regression test on master (`7aa1d6f8`). Lead sign-off and audit rerun open. |

**Content pipeline (Blender agent toolkit, M-0201)**

| ID | Status | Title (short) | Open item |
| :--- | :--- | :--- | :--- |
| OPTS-200 | in-progress, medium, epic | Blender agent toolkit for OPTS content | Strategy accepted; owner answers D1 to D7 given 2026-12-25. Confirm the answers into the strategy recommendations. |
| OPTS-208 | in-progress, low | Bench kit `sdk/kits/bench.py`: spec check and glTF export | Step 1 on master (PR #50, `903f5f4c`, `e4d62f77`). Step 2 (glTF export) on `agent/iss208-step2`, Blender run open. |
| OPTS-209 | in-progress, low | Module `28-assets`: Khronos validator, counts and bounds | Module commit `347017da` is on master, but the ticket still says "on branch". The `gltf-validator` npm package (network download, not pinned) is open. Ticket needs a status update. |
| OPTS-210 | blocked, low | Committed fixtures `assets/test/bench/` and `expected.json` | Blocked by OPTS-208 step 2 (fixtures come from the glTF export). No Blender binary on PATH. |
| OPTS-211 | backlog, low | Tool wrappers `blender_run` and `asset_validate` | No branch. Brief: A for both; default timeout is the owner's. |
| OPTS-212 | backlog, low | SDK primer, topic index and size guard | No branch. Start in order after D1 to D7. |
| OPTS-213 | backlog, low | OPTS glTF importer rules in Rust | No branch. Brief: B. |
| OPTS-214 | backlog, low | Module `29-blender-export` (extra): re-export and compare | No branch. Optional. |
| OPTS-145 | backlog, medium, epic | Editor builder tool for procedural generation, and an asset library | Blocked until the editor exists (M-0051, not started). Brief: A (vegetation first). Post-1.0 in practice. |

**Done on master (content and maps)**

| ID | Commits | What |
| :--- | :--- | :--- |
| OPTS-059 | `6b1cb80c` | Barrier animation at Berlin Spandau and Btfh: closed, not reproduced (the swing matches the model). |
| OPTS-201, OPTS-202 | none in frontmatter | Research: how an agent drives Blender; OPTS content formats an agent must know. Done. |

### A3.2 Owner decisions needed

| Ticket | Decision | Owner provides |
| :--- | :--- | :--- |
| OPTS-276 | Curbs: probe the map | Project-lead screenshots or position; permission for a read-only probe of installed Eichenhöhe map data (read of data, not binaries) |
| OPTS-280 | Platform height: option A | Position (taxi or track side) and a screenshot |
| OPTS-279 | Sign size | Screenshot or position; the expected size |
| OPTS-282 | Decal height: A, B or C | Height reference (editor reference or project lead's check) |
| OPTS-283 | Street texture: A with C in parallel | Description and screenshot |
| OPTS-284 | Floating cars: A | Place, report time, screenshot |
| OPTS-291 | A (B if no junction arrives); per-entry trace reading | Owner reads each entry's trace; Köln measurement |
| OPTS-128 | Confirm yes; brief A | Confirmation |
| OPTS-054 | Roaming services use group lists (decision 0084) | Which service "Emergency" means in the maps the owner plays, if known |
| OPTS-197 | Lead sign-off (A) | One line with the map and position |
| OPTS-200 | D1 to D7 answers copied into the strategy | Confirmation of the copy |
| OPTS-208 / OPTS-210 | Step 2 by option A now, C if possible | Blender source or binary on a machine the agent can reach |
| OPTS-145 | Generator order, vegetation first | Decide after the editor exists |

### A3.3 Data and machine needed

- **Project-lead screenshots and positions** for the six map defects (OPTS-276, 279, 280, 282, 283, 284). Without them, the agent can write the desk fix but not verify it.
- **Installed maps, read-only**: Eichenhöhe (OPTS-276 probe), Köln (OPTS-291, OPTS-282), Falkensee (OPTS-060), Wuppertal, Hamburg (OPTS-291), Berlin (OPTS-284). Data reads only; no OMSI binaries or assets in the repo (CLAUDE.md §8).
- **Game runs** under the game lock: Falkensee barrier (OPTS-060), one-map emergency check (OPTS-054), AI bus visual check (OPTS-128 stage 5).
- **Blender** on a machine the agent can reach (OPTS-208 step 2, OPTS-210). None is on PATH here.
- **Release build and full workspace test** for OPTS-128 stage 5: one build at a time (CLAUDE.md §4).

### A3.4 Recommended order

1. **Ask the project lead once for the batch**: screenshots and positions for Ahlheim (OPTS-276, 279, 280), Köln decals (OPTS-282), Bremen (OPTS-283), Berlin (OPTS-284). One request closes six tickets' unknowns.
2. **Köln measurement for OPTS-291** (critical): decide A or B from the number. Then read the per-entry traces with the owner.
3. **Falkensee (OPTS-060)**: record the fails-on-parent result (BOARD DoD 10) or say it was omitted, then one game check.
4. **AI buses (OPTS-128)**: stage 5 measurement and in-game check. Cheap to finish; the feature is already visible on master.
5. **Desk-only items that are already decided**: OPTS-054 (game check of one map), OPTS-105 (route-required count), OPTS-197 (lead sign-off).
6. **Blender toolkit**: fix OPTS-209's status row first (its commit is on master). Then OPTS-208 step 2 on a machine with Blender, then OPTS-210, then OPTS-211 to OPTS-213.
7. **Post-1.0**: OPTS-145 (editor and procedural generator wait for M-0051).

Honest state: **blocked** for the map defects (nothing can be verified without reports), **partly working** for the AI-bus map feature and the Falkensee and Spandau fixes, which are in code with game checks open.

---

## A4. Vehicles and simulation

### A4.1 Open tickets

**In progress, high and medium**

| ID | Status | Title (short) | Open item |
| :--- | :--- | :--- | :--- |
| OPTS-036 | in-progress, high | Free drive boards no passenger | Rule and tests on master (`7e465ce7`, `d834b520`, `7960b323`). `vehicle.passengers` exposes `dest` (2026-12-30). One game run: free drive at a stop with waiting passengers. |
| OPTS-074 | in-progress, high | Vehicle controls, start procedures, dashboard displays | Start recipe tests (`c3d6f406`). M-0141 and M-0100 items not all covered. Brief: C, with a list of families the owner wants started and a frame budget. |
| OPTS-075 | in-progress, high | Trailer-front seam (pitch and roll) and unsupported trailers | Trailer tests and `[couple_front]` reader on master (`c4690d73`, `6221c0ca`, `f4e99701`). Recorded pitch and roll numbers and game check open. Brief: A; owner gives tolerance. |
| OPTS-313 | in-progress, high | Blocking paths for specific vehicle types | Brief: option 1 with a test that pins it. Add the rule only when a tile with that type exists; otherwise note in the tiles page that the files do not contain it. No commit. |
| OPTS-151 | in-progress, medium | MAN SD200 creeps from rest in neutral and in drive | Fix with regression tests (`513485ee`). Script reading, game measurement and owner look open. Brief: C, with A until a stop brake is needed. |
| OPTS-153 | in-progress, medium | Rail vehicles drive on the normal railroads | Fix on master (`e5641ea5`, `b2890743`); `opts-world-load::rail::ai` tests pass (3/3, 2026-12-30). Wuppertal2 game check open. Brief: B, then A. |
| OPTS-273 | in-progress, medium | Doors 3 and 4 do not open with Shift+/ or Shift+* | Fixed (`6c764613`). One game check. Brief: A. |
| OPTS-274 | in-progress, medium | Wipers cannot be switched on except with W | Fixed (`6c764613`, Ctrl+W). One game check that W no longer presses the throttle. Brief: A, gamepad as follow-up (C). |
| OPTS-077 | in-progress, low | Passengers: cash desk and open boarding items | Cash desk model on master (`8f548da4`). Driver interaction and game run open. Brief: A when M-0101 is active. |
| OPTS-076 | in-progress, low | Pedestrians: crossings, signals, holidays, separation, LOD | Crossings, holds, separation and holidays on master (`f3ef8075`, `12f24830`, `c2e49332`). Game run showing a walker holding at red (Q4) and LOD measurement open. Brief: A. |
| OPTS-078 | in-progress, low | AI scripts near the player: unscheduled AI, pedal path, kinematic model | Items 1 and 4 closed (`9b779f06`). Items 2, 3, 5 open. Brief: A. |
| OPTS-072 | in-progress, low | AI traffic control methods, splines, legacy AI lists, calibration | Legacy AI list reader on master (`be8ece11`). Control methods, `[splinehelper]` arms and calibration open. Brief: A, after checking M-0049's checklist. |
| OPTS-195 | in-progress, low | Spurhalteassistent (lane-keeping assist) | Hint-only logic, threshold and `I` binding in code (no commit hash in frontmatter). Brief: B, with C as fallback. Needs an OMSI installation for the corpus check, or owner accepts C. |
| OPTS-042 | in-progress, low | Electric bus state of charge is not read | `8c0df16d` reads the `electric_battery` family, but that commit is an unbuilt WIP commit on master (see C). `elec_battery_load`, units and names open. Brief: A, then confirm on an OMSI installation. |

**Backlog**

| ID | Status | Title (short) | Open item |
| :--- | :--- | :--- | :--- |
| OPTS-043 | backlog, low | ABS and ASR driver aids are not evidenced | In scope by owner decision 2026-11-22; M-0165 proposed. Brief: A; keep proposed until Q2 is answered. |
| OPTS-081 | backlog, low | SD200 script-driven animation: in-game screenshot check | Comparison not run; desk note only. Brief: A. |
| OPTS-309 | backlog, low | 3D vehicle preview in the spawn menu | Brief: measure first (frame time with menu open, on the lab machine). |
| OPTS-312 | backlog, low | W cannot be bound in the tram layout | Brief: A. |
| OPTS-264 | backlog, low, epic | Vehicles and complex objects from pictures | Brief: A, after OPTS-271. Keep low until Q1 is answered. |
| OPTS-265 | backlog, low, epic | References and facts for a rebuild | Brief: A; the licence check needs machine-readable fields. |
| OPTS-266 | backlog, low, epic | Modular system of vehicle parts | Brief: B first, then A once OPTS-265 has a reference sheet. |
| OPTS-267 | backlog, low, epic | Rebuild loop from pictures | Brief: B (dimensions in the reference sheet); C for numbers set by the owner. |
| OPTS-268 | backlog, low, epic | From a rebuilt shape to a vehicle for the game | Brief: A with owner approving numbers; C for the first slice, B after. |
| OPTS-269 | backlog, low, epic | Scripting rebuilt objects with Anima | Brief: A, matching OPTS-266. Depends on Anima. |
| OPTS-270 | backlog, low | Research: earlier project's findings and state of the art | No brief. Not started. |
| OPTS-271 | backlog, low | Research: rights on pictures, designs and names | Brief: a (until the legal review is done). **Legal review not scheduled.** |
| OPTS-272 | backlog, low | Strategy: rebuilding vehicles from pictures, first slice | Blocked by OPTS-270 and OPTS-271. |

**Done on master (vehicles and simulation)**

| ID | Commits | What |
| :--- | :--- | :--- |
| OPTS-013 | `9f38f95c` | Door pneumatic arming: arming is in the scripts; Rust reads the flags; readback test. |
| OPTS-057 | `0891abfe` | Steering sensitivity: closed by owner 2026-11-25, no code change. |
| OPTS-079 | `a46a5df3` | Course geometry and path recognition research: owner approved M-0105 on 2026-11-26. |
| OPTS-052 | `689d801f` (WIP), `880b70de` | Vehicle component swaps: status rows and decision 0083 recorded. **The code commit is the WIP `689d801f`, see C.** |

### A4.2 Owner decisions needed

| Ticket | Decision | Owner provides |
| :--- | :--- | :--- |
| OPTS-036 | Free-drive boarding: B (C if the spec line is missing) | One game run with a bus at a stop serving waiting passengers |
| OPTS-074 | Start procedures: C; list of families; frame budget number | Vehicle families the owner wants started; frame budget |
| OPTS-075 | Seam tolerance | Tolerance value (the spec's figure or a choice) |
| OPTS-313 | Option 1 (pinned by a test) | Confirmation; an in-game check of what a rule does to a truck or bus |
| OPTS-151 | Creep fix: C, with A until a stop brake is needed | Look on flat ground and on a slope; one game run |
| OPTS-153 | Rail: B, or accept A explicitly | Choice; Wuppertal2 check |
| OPTS-195 | Lane assist: B with C fallback | OMSI installation for the corpus check, or acceptance of C |
| OPTS-043 | ABS and ASR: A, keep proposed | Answer to Q2 |
| OPTS-072 | Control methods: A | Choice; check of M-0049's checklist |
| OPTS-076 | Pedestrians: A | Game run showing a walker holding at red (Q4) |
| OPTS-077 | Cash desk: A when M-0101 is active | What the player presses |
| OPTS-042 | Electric state of charge: A | Names and units confirmed on an OMSI installation |
| OPTS-271 | Rights on pictures, designs, names | Legal review; until then no rebuild from pictures |

### A4.3 Data and machine needed

- **Game runs** under the game lock, one per ticket or bundled in one session: doors and wipers (OPTS-273, 274), free-drive boarding (OPTS-036), SD200 creep on flat ground and slope (OPTS-151), Wuppertal2 rail (OPTS-153), pedestrian hold at red (OPTS-076), cash desk (OPTS-077), SD200 screenshot (OPTS-081), vehicle start recipes (OPTS-074).
- **OMSI installation, read-only**, for the names and units of the electric battery (OPTS-042), the lane-keeping corpus check (OPTS-195) and the pedal and kinematic reading (OPTS-078).
- **Lab machine** for the spawn-menu frame time (OPTS-309).
- **Legal review** before any work on OPTS-270 to OPTS-272 (rights on pictures, designs and names).

### A4.4 Recommended order

1. **One game session** for the bundled checks above. Most of the vehicle items are merged and only need this run. This is the cheapest progress available.
2. **Fix the two unbuilt WIP commits first** (section C): `8c0df16d` (OPTS-042) and `689d801f` (OPTS-052). Either run the gate on them, or revert and re-land as checked commits.
3. **High-priority open items**: OPTS-036 and OPTS-074 (game runs), OPTS-075 (owner tolerance), OPTS-313 (option 1 with a test; add the rule only when a tile needs it).
4. **Desk-only items already decided**: OPTS-072 (a), OPTS-078 (a), OPTS-077 (a when M-0101 is active), OPTS-312 (A).
5. **Data-dependent items**: OPTS-042 and OPTS-195 once the OMSI installation is available for read.
6. **Post-1.0 or later**: OPTS-043 (waits for Q2), OPTS-309 (measure first), the vehicles-from-pictures chain (OPTS-264 to OPTS-272). Do not start it before the legal review of OPTS-271.

Honest state: **partly working**. The core vehicle behaviours (doors, wipers, rail tracks, creep, free-drive boarding, cash desk, pedestrians) are in code and have tests on master, but almost every open item still needs an in-game check. The vehicles-from-pictures chain is research only and has a legal question open. Two unbuilt WIP commits sit on master.

---

## B. Blocked items, in one list

- **Waiting on project-lead screenshots or positions**: OPTS-276, 279, 280, 282, 283, 284.
- **Waiting on the owner's game runs or looks**: OPTS-036, 060, 074, 075, 076, 077, 078, 081, 151, 153, 273, 274, 054, 128 (stage 5), 197 (lead sign-off).
- **Waiting on a machine with Blender**: OPTS-208 step 2, OPTS-210.
- **Waiting on a decision**: OPTS-043 (Q2), OPTS-145 (editor M-0051), OPTS-271 (legal review).
- **Waiting on an installed OMSI file read (data, not binaries)**: OPTS-042, OPTS-195, OPTS-276 probe.

## C. Cross-cutting findings

1. **Unbuilt WIP commits on master.** `8c0df16d` (`wip(agent/iss-042-electric-state-of-charge): uncommitted agent work, not built`) and `689d801f` (`wip(agent/iss-052-vehicle-component-swaps): uncommitted agent work, not built`). Both messages say the pre-commit hook was skipped and nothing was built or tested. CLAUDE.md §2 says "Never merge a commit with code that was not checked", and §5 says "Merge committed work only". OPTS-052 is marked done on the strength of `689d801f`. Not changed in this report.
2. **Frontmatter and status rows disagree.** OPTS-209's commit `347017da` is on master, but its status row says the work is on a branch. OPTS-200's brief says OPTS-207 is "on agent/bl-s1, not merged", but OPTS-207 is already `done` in its frontmatter. Both need a status pass.
3. **Decision briefs are desk-prepared** (2026-12-31). Recommendations are not owner decisions unless the ticket says "owner decided".

## Sources

- Ticket files: `docs/planning/issues/{tasks,epics,bugs,stories,gaps}/ISS-*.md`, read from `origin/master` at `df9593de`.
- Commit checks: `git merge-base --is-ancestor <hash> origin/master`, run in this worktree. `git log --oneline origin/master` used for subject lines.
- Scratch data: `/home/user/opts-scratch-logs/report/open.txt`, `cv-briefs.txt`, `done.txt`.
