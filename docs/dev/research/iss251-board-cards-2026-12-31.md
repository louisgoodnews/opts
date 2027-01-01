# OPTS-251 preparation: board cards without an issue file, and issue files not on the board

Date: 2026-12-31. Branch `agent/swarm-iss251`, based on `a108bf3b`, milestone M-0182. Preparation only: no issue file, no `BOARD.md` line and no `ROADMAP.md` line was changed, and no issue was created. The counts come from scripts run in `/home/user/opts-scratch-logs/swarm/OPTS-251/` (`scan.py`, `issues.py`, `board_iss.py`, `primary.py`, `open.py`, `gen.py`); the tables below are generated from the same data.

Reading rules. Open means `[ ]`, `[~]` or `[!]`; `[!]` does not occur in BOARD.md. "Without ISS" means the card line contains no `ISS-` number. Commit checks use the local `origin/master` ref, which equals `a108bf3b` and was not re-fetched. Classes: **M** milestone card (its title is the milestone name in `docs/src/roadmap/`); **D** duplicate of an issue or another card (the words are quoted); **I** needs its own issue file (proposed title, type, priority); **X** probably finished (commit checked with `merge-base --is-ancestor`); **?** unclear (reason given). Priority map from the card emoji: 🔴 critical, 🟠 high, 🟡 medium, 🟢 low.

## 1. Open cards without an ISS number (92)

| Line | Marker | Class | Short title | Milestone, proposed type and priority, or evidence |
| ---: | :---: | :---: | :--- | :--- |
| 105 | `[~]` | M | M-0161 Rail control scheme | milestone M-0161 |
| 107 | `[~]` | M | M-0153 Stop request and stop-door interlocks | milestone M-0153 |
| 108 | `[~]` | M | M-0154 Alighting on the real stop sequence | milestone M-0154 (duplicated at 249) |
| 109 | `[~]` | M | M-0157 Breakdowns, failures and repair | milestone M-0157 |
| 114 | `[~]` | M | Vehicle controls and systems: the driver's workplace | milestone M-0141 |
| 115 | `[~]` | I | Dashboard displays and ticket printers: remaining printers and dashboards | task; critical; M-0141/M-0100; open part in the card |
| 116 | `[~]` | M | Material overlays and light maps | milestone M-0120 |
| 118 | `[~]` | M | AI traffic depth | milestone M-0111 |
| 119 | `[~]` | M | Hybrid tile and object streaming | milestone M-0114 |
| 120 | `[~]` | M | Weather effects on driving and exhaust | milestone M-0117 |
| 121 | `[~]` | M | OMSI event system research and consolidation | milestone M-0118 |
| 141 | `[ ]` | X | DXT mip chains with the derived cache (M-0058 phase C) | commit 23f669cd on origin/master (ancestor: yes); open part is a look by the project lead while driving |
| 142 | `[ ]` | ? | Camera: driver view, cockpit and Alt-menu jump (M-0084) | says "Done 2026-10-19" on branch agent/ahlheim-camera, but no commit hash in the line and the branch is not in this clone; open for the project lead |
| 143 | `[ ]` | ? | Invisible walls (M-0090 addendum) | two fixes named with no commit hash; open for the project lead check on the maps |
| 172 | `[ ]` | I | Ahlheim V5 Eichenhöhe: curbs below ground; slab over road | bug; high; M-0090 |
| 174 | `[~]` | I | Audio spec: [volcurve] variables and [3d] fall-off | task; medium; M-0027 |
| 198 | `[~]` | M | Native content pack & VBL scripting strategy | milestone M-0207 |
| 202 | `[~]` | I | Local CI: green run of the local-ci job on Windows and macOS | task; medium; no milestone |
| 204 | `[ ]` | D | Desk research of 2026-12-23: act on 14 notes covering 38 issues | duplicates the per-issue "Research (2026-12-23)" sections, e.g. OPTS-044 "## Research (2026-12-23)"; the note names no issue itself |
| 222 | `[~]` | M | Migrate opts-bevy off the opts-core OMSI facade | milestone M-0177 |
| 248 | `[~]` | M | M-0152 Free-drive boarding rule | milestone M-0152 |
| 249 | `[~]` | D | M-0154 Alighting on the real stop sequence (second card) | same title and milestone as line 108 ("M-0154 Alighting on the real stop sequence"); both [~] |
| 253 | `[~]` | M | M-0162 Overhead line and pantograph input | milestone M-0162 |
| 254 | `[~]` | M | M-0163 Cabin climate: auxiliary heater and HVAC | milestone M-0163 |
| 258 | `[~]` | I | AI road traffic: debug overlay and traffic.* control methods | task; high; M-0049 |
| 259 | `[~]` | D | Pedestrians: crossings and signals, holidays, separation/LOD | OPTS-076 (in-progress) "Pedestrians: crossings and signals, holidays, separation and LOD" |
| 260 | `[~]` | I | Script-driven animation: SD200 screenshot check, delay | task; medium; M-0045 |
| 261 | `[~]` | M | Driving with the mouse | milestone M-0143 |
| 263 | `[~]` | M | Sounds of scenery objects and splines | milestone M-0139 |
| 264 | `[~]` | M | Sounds of AI traffic | milestone M-0140 |
| 265 | `[ ]` | M | BRT C2 full fix (deferred) | milestone M-0138; branch agent/c2-full-fix gone |
| 266 | `[~]` | I | Blocking paths for specific vehicle types: open part | task; high; M-0049 |
| 267 | `[ ]` | I | Bus-stop sign fonts too small (Ahlheim V5) | bug; high; M-0100 |
| 268 | `[ ]` | I | Ahlheim V5 Eichenhöhe: platforms below the asphalt plane | bug; high; M-0090 |
| 269 | `[ ]` | I | Migrate the engine crates to opts-model, module by module | task; high; no milestone; Phase 13 follow-up |
| 272 | `[~]` | M | Dynamic LOD, Frustum Culling & Occlusion Systems | milestone M-0029 |
| 273 | `[ ]` | M | DLSS Upscaling (optional) | milestone M-0048 |
| 275 | `[~]` | M | Editor Mode | milestone M-0051 |
| 276 | `[ ]` | M | opts-script_editor: specification model and generator | milestone M-0055 |
| 278 | `[ ]` | M | opts-script_engine: the script runtime as a crate | milestone M-0092 |
| 279 | `[~]` | M | Script Physics Contract: Torque, Brakes and Wheels | milestone M-0097 |
| 280 | `[~]` | M | Script Textures: Canvas, Fonts and the ST* API | milestone M-0100 |
| 281 | `[ ]` | I | Ground decals, Bremen street texture, Berlin floating cars | bug; medium; three bugs bundled: one issue each |
| 283 | `[~]` | M | Sound Events and Force Feedback | milestone M-0102 |
| 284 | `[~]` | M | AI Scripts Near the Player | milestone M-0103 |
| 285 | `[~]` | M | Course Geometry and Path Recognition | milestone M-0105 |
| 291 | `[~]` | M | M-0062: App Shell and Flow | milestone M-0062 |
| 292 | `[~]` | I | Settings registry: controls.rebind and gameplay.time_scale rows | task; medium; M-0063 |
| 294 | `[ ]` | I | M-0061 leftovers: UI scale suggestion, light high-contrast, loading capture | task; low; M-0061 |
| 295 | `[ ]` | I | HUD review sign-off and glance-time measurement | task; medium; M-0064, test |
| 296 | `[ ]` | I | Moderated usability test (5 participants, 6 tasks) | task; high; M-0065, test; needs people |
| 297 | `[ ]` | I | Accessibility audit leftovers: screen reader, gamepad/wheel checks | task; medium; M-0071, M-0083 |
| 300 | `[~]` | I | Water: per-map water textures and [water] marker rule | task; critical; M-0067 |
| 303 | `[~]` | M | opts-hardware crate: privacy, profile, probes | milestone M-0081 |
| 309 | `[~]` | I | Content fidelity pass: remaining R-34 to R-42 items | epic; critical; M-0090; multi-item card |
| 311 | `[~]` | ? | Roadmap drift audit, intake rule, consistency checks | done parts named with files; the open part is "regular review" with no defined unit of work |
| 320 | `[ ]` | I | Reference-view sweep for the scripted A/B run (6-8 views, three maps) | task; high; M-0057, test |
| 321 | `[~]` | I | Coverage-preserving alpha mips and alpha-to-coverage | task; high; M-0059 |
| 322 | `[ ]` | I | Physical light calibration with cited reference values (step 2) | task; high; M-0060 |
| 323 | `[ ]` | I | Cold-cache first-run measurement on the two other reference maps | task; medium; M-0058, test |
| 324 | `[~]` | M | Shadow quality and realism | milestone M-0091 |
| 327 | `[ ]` | I | Q-ART-01 sign check in a right-hand curve (OMSI comparison) | task; medium; M-0053, test |
| 330 | `[~]` | I | [couple_front], chains > 4, parked-vehicle trailers | task; low; M-0053 |
| 333 | `[~]` | I | TileGridManager and coordinate tracking in opts-bevy | task; critical; M-0024 |
| 335 | `[~]` | ? | Chunk eviction and resource despawning (M-0024) | text says eviction exists and tests pass; no commit hash in the line, so X cannot be confirmed |
| 340 | `[~]` | I | GroundElevationQuery as the one height service (GroundIndex) | task; medium; M-0025 |
| 347 | `[~]` | I | One-shot triggers: cabin acoustics filter | task; medium; M-0027 |
| 350 | `[ ]` | I | Extract the world loader from opts-game into opts-bevy | task; high; M-0046/M-0024 |
| 352 | `[~]` | I | Verify spline-attachment repeater span against an OMSI reference | task; medium; M-0025, spec; blocked on the reference |
| 353 | `[ ]` | I | Reproduce and fix floating crossing/object on Rheinhausen | bug; medium; M-0025 |
| 354 | `[~]` | I | Weather fog and clouds.cfg: remove hard-coded fallback lighting | task; medium; M-0025 |
| 358 | `[~]` | X | Runtime repaint switching; repaints for AI and parked vehicles (M-0032) | commit 1d7224ba on origin/master (ancestor: yes); remaining wiring is moved to M-0046 by decision 0057 |
| 387 | `[~]` | I | Script-effect checks S0-S5 (audio recorded only) | task; medium; M-0054, test |
| 390 | `[~]` | I | [matl_alpha] 0 must ignore texture alpha (F-GEOM-PARTIAL, F-RENDER-EMPTY) | bug; high; M-0054; implemented 9a57c94e, not corpus-verified |
| 391 | `[ ]` | I | F-TEXT-NOT-SHOWN (408): text textures from named string variables | bug; high; M-0054 |
| 392 | `[ ]` | I | F-GEOM-OUTSIDE / F-XFORM-SCALE (104): harness false verdicts | bug; high; M-0054 |
| 393 | `[~]` | ? | F-SCO-PARSE / F-MESH-PARSE (13) and 61 version-10 tiles | only the version-10 tiles are reported read (28bbd5a4, on origin/master); the 13 parse findings have no status |
| 394 | `[ ]` | I | F-MESH-PROTECTED (1,644): decoder research and re-triage | task; high; M-0054, research |
| 395 | `[ ]` | I | F-MESH-MISSING (343): decision on optional repair | task; high; M-0054, decision |
| 486 | `[ ]` | I | Doors 3 and 4 do not open with Shift+/ or Shift+\ | bug; medium; found 2026-12-09 |
| 487 | `[ ]` | I | MAN NLC 21: engine sound silent inside the trailer | bug; medium; found 2026-12-09 |
| 488 | `[ ]` | I | Wipers cannot be switched on except with the W key | bug; medium; found 2026-12-09 |
| 489 | `[ ]` | I | Vehicle list: long names are cut off | bug; medium; found 2026-12-09 |
| 490 | `[ ]` | D | Exhaust looks like a flat plume, not gas or smoke | OPTS-150 (in-progress) "Exhaust puffs are plain grey spheres, not smoke"; same defect |
| 491 | `[ ]` | I | AI vehicle sounds: one sound for all, too loud inside the bus | bug; medium; found 2026-12-09; related to OPTS-073 and line 264 |
| 492 | `[ ]` | I | Default bus camera too close: trailer not fully in frame | bug; low; found 2026-12-09 |
| 493 | `[ ]` | I | Cockpit view: mouse wheel zooms instead of cycling views | story; low; requested 2026-12-09 |
| 494 | `[ ]` | I | Camera pans with the steering input | story; low; found 2026-12-09 |
| 495 | `[ ]` | I | 3D vehicle preview in the spawn menu (measure render cost first) | task; low; requested 2026-12-09 |
| 496 | `[ ]` | I | Ego view linked to the player character | story; low; requested 2026-12-09 |
| 502 | `[ ]` | I | Vehicle assets are not released on despawn | bug; medium; M-0108 leak check |
| 641 | `[~]` | M | M-0158 Depot wash and tanking | milestone M-0158 |

Summary (counted by `gen.py`): M 33, I 48, D 4, X 2, ? 5; total 92 = 92 open cards without an ISS number.

### Result of the class I cards (OPTS-251, M-0182, 2026-12-31)

The 48 class I cards were checked one by one against the issue files and `git log --grep`. Results:

- **New issue files: OPTS-273 to OPTS-311 and OPTS-313 (40 files for 38 cards).** Card 280 became three bugs (OPTS-282 to OPTS-284, one file each, as the report proposes). OPTS-273 to OPTS-275 are the three owner bugs named in the ticket; OPTS-275 is in-progress, OPTS-273 and OPTS-274 are backlog. OPTS-313 (card "Blocking paths for specific vehicle types", line 265 before 266) was missed in the first four batches and got the next free number, so it is out of board order. OPTS-312 is a bug without a card: "W cannot be bound in the tram layout" (from the coordinator).
- **Existing ticket, link only:** "Dashboard displays and ticket printers" to OPTS-074; "AI road traffic: debug overlay" to OPTS-072; "Cold-cache first-run measurement" to OPTS-186; "[couple_front], chains > 4" to OPTS-075; "Implement TileGridManager" to OPTS-070; "Implement GroundElevationQuery" to OPTS-071; "Verify spline-attachment repeater span" to OPTS-071 (partial: OPTS-071 item 4 names F-004 but no separate OMSI reference task; owner to confirm); "Reproduce and fix floating crossing/object on Rheinhausen" to OPTS-071.
- **Existing ticket, not linked:** "Script-driven animation: SD200 screenshot check" is OPTS-081 (backlog). The card is `[~]`, so the board link was removed: the status check would call it a contradiction. The marker is the owner's call.
- **Superseded, no file:** "Extract the world loader ... into opts-bevy" (line 349). OPTS-069 is done: decision 0062 moved the loader home to `opts-world-load`, so the card's target conflicts with it. Owner to close or re-target the card.
- **Cards that seem done or stale:** none confirmed by this pass. Card 257 says `traffic.dump` and `traffic.set_density` are built, while OPTS-072 lists control methods as open; the link follows the open parts (`[splinehelper]`, calibration).
- **Decisions taken:** `[~]` cards got in-progress status, `[ ]` cards backlog, so the markers agree with the statuses. Priorities follow the report, so OPTS-282 to OPTS-284 are medium although the card carries the high icon. OPTS-273 to OPTS-275 take milestones M-0141 and M-0145 from the ticket; the report gave none.

## 2. Issue files that the board does not name (61)

Board line needed: yes when the status is `backlog`, `in-progress` or `blocked` (open work); no when `done` or `dropped`.

| ID | Status | Folder | Title | Board line needed |
| :--- | :--- | :--- | :--- | :---: |
| OPTS-057 | done | bugs | OPTS-057: Steering sensitivity is too strong | no |
| OPTS-058 | in-progress | bugs | OPTS-058: MAN EN92 bus roof is partially transparent | yes |
| OPTS-059 | done | bugs | OPTS-059: Barrier animations are broken (Berlin Spandau, Btfh Indira-Gandhi-Strasse) | no |
| OPTS-060 | in-progress | bugs | OPTS-060: Barriers at Falkensee Bahnhof are turned wrongly | yes |
| OPTS-061 | in-progress | tasks | OPTS-061: Split opts-bevy to make room under its line budget | yes |
| OPTS-062 | in-progress | tasks | OPTS-062: Split opts-game to make room under its line budget | yes |
| OPTS-063 | in-progress | tasks | OPTS-063: The crate-graph rule that only three crates may depend on Bevy | yes |
| OPTS-064 | in-progress | epics | OPTS-064: Epic: split opts-game into smaller crates | yes |
| OPTS-065 | in-progress | epics | OPTS-065: Epic: split opts-bevy into smaller crates | yes |
| OPTS-066 | in-progress | epics | OPTS-066: Epic: split opts-sim into smaller crates | yes |
| OPTS-067 | in-progress | epics | OPTS-067: Epic: split opts-game's omsi_world into smaller crates | yes |
| OPTS-068 | in-progress | epics | OPTS-068: Epic: split opts-game's shell and pause functions into smaller crates | yes |
| OPTS-070 | in-progress | tasks | OPTS-070: Tile streaming has no async chunk jobs and no opts-bevy module | yes |
| OPTS-072 | in-progress | tasks | OPTS-072: AI traffic control methods, splines, legacy AI lists and calibration | yes |
| OPTS-073 | in-progress | gaps | OPTS-073: Sound events are not wired: announcements, mixer inputs, force feedback, squeal, scene | yes |
| OPTS-074 | in-progress | bugs | OPTS-074: Vehicle controls, start procedures and dashboard displays: open items | yes |
| OPTS-076 | in-progress | tasks | OPTS-076: Pedestrians: crossings and signals, holidays, separation and LOD | yes |
| OPTS-077 | in-progress | tasks | OPTS-077: Passengers: the cash desk and open boarding items | yes |
| OPTS-078 | in-progress | tasks | OPTS-078: AI scripts near the player: unscheduled AI, the pedal path, and the kinematic model | yes |
| OPTS-079 | done | tasks | OPTS-079: Course geometry and path recognition: research waiting for approval | no |
| OPTS-080 | done | gaps | OPTS-080: SD200 acceleration range is not checked against the reference | no |
| OPTS-081 | backlog | gaps | OPTS-081: In-game screenshot check of script-driven animation (SD200) is not done | yes |
| OPTS-083 | in-progress | tasks | OPTS-083: Audit the codebase against the coding rules | yes |
| OPTS-085 | in-progress | epics | OPTS-085: Epic: split opts-traffic into smaller crates | yes |
| OPTS-086 | done | epics | OPTS-086: Epic: split opts-sim-passengers into smaller crates | no |
| OPTS-087 | done | epics | OPTS-087: Epic: split opts-omsi-text into smaller crates | no |
| OPTS-088 | done | epics | OPTS-088: Epic: split opts-audio into smaller crates | no |
| OPTS-089 | done | epics | OPTS-089: Epic: split opts-challenge into smaller crates | no |
| OPTS-090 | in-progress | epics | OPTS-090: Epic: split opts-light-quality into smaller crates | yes |
| OPTS-091 | done | epics | OPTS-091: Epic: split opts-shell-keys into smaller crates | no |
| OPTS-092 | in-progress | epics | OPTS-092: Epic: split opts-spatial-zones into smaller crates | yes |
| OPTS-093 | done | epics | OPTS-093: Epic: code audit, size overruns and budget monitoring | no |
| OPTS-094 | in-progress | tasks | OPTS-094: Move the tests out of src/ into their own tests/ directories | yes |
| OPTS-096 | in-progress | epics | OPTS-096: Epic: opts-debugger, a development toolkit crate | yes |
| OPTS-104 | in-progress | tasks | OPTS-104: Decide the status of the spec-only file types (.rdy, .rra, .ocu, .amf, .oop, .olf) | yes |
| OPTS-131 | done | bugs | OPTS-131: A failed catalogue open leaves the session without a catalogue and without discovery | no |
| OPTS-141 | in-progress | tasks | OPTS-141: Visual check: AI traffic vehicles with and without AO | yes |
| OPTS-142 | in-progress | tasks | OPTS-142: Visual check: train windows from a platform, with and without AO | yes |
| OPTS-144 | in-progress | tasks | OPTS-144: Scenery light maps on glass parts: check the exclusion | yes |
| OPTS-165 | backlog | tasks | OPTS-165: N1: frame work-budget ledger across systems | yes |
| OPTS-166 | dropped | tasks | OPTS-166: N2: snapshot-then-commit traffic phases, bit-identical across worker counts | no |
| OPTS-168 | backlog | tasks | OPTS-168: N4: content-addressed store for every derived product | yes |
| OPTS-171 | backlog | tasks | OPTS-171: N7: mirror image reprojection (render at low rate, reproject in between) | yes |
| OPTS-179 | backlog | tasks | OPTS-179: C6: custom GPU-driven culling (`opts-gpu-cull`) is deferred | yes |
| OPTS-181 | backlog | tasks | OPTS-181: Owner decision Q2: generalise the streaming budget into a frame ledger, and accept a v | yes |
| OPTS-185 | backlog | tasks | OPTS-185: Owner decision Q6: frame target for 60 fps versus 30 fps on the lower settings | yes |
| OPTS-186 | backlog | tasks | OPTS-186: Owner decision Q7: measure the two other reference maps cold before any load-time deci | yes |
| OPTS-202 | done | tasks | OPTS-202: Research: OPTS content formats an agent must know | no |
| OPTS-203 | done | tasks | OPTS-203: Research: export and validation pipeline | no |
| OPTS-204 | done | tasks | OPTS-204: Research: SDK packaging, agent context and safety | no |
| OPTS-205 | done | tasks | OPTS-205: Research: novel approaches | no |
| OPTS-207 | done | stories | OPTS-207: Detect and record the Blender version; declare the supported range | no |
| OPTS-209 | in-progress | stories | OPTS-209: Module `28-assets` (fast): Khronos validator and stdlib counts and bounds | yes |
| OPTS-211 | backlog | stories | OPTS-211: Tool wrappers `blender_run` and `asset_validate`: job folder, timeout, hash log | yes |
| OPTS-212 | backlog | stories | OPTS-212: SDK primer, topic index and size guard | yes |
| OPTS-213 | backlog | stories | OPTS-213: OPTS glTF importer rules in Rust (fixture test in `CARGO_TARGET_TMPDIR`) | yes |
| OPTS-217 | done | tasks | OPTS-217: Research: scripting runtime and engine integration | no |
| OPTS-218 | done | tasks | OPTS-218: Research: built-in IDE-like editor for the scripting language | no |
| OPTS-225 | done | tasks | OPTS-225: Editor spike: 500-line multi-line buffer on Bevy EditableText; written verdict keep Op | no |
| OPTS-227 | backlog | tasks | OPTS-227: Script determinism test and local CI modules 36, 38, 39 | yes |
| OPTS-228 | done | tasks | OPTS-228: Sweep every doc in the repository for stale wording | no |

Count: 61 files; board line needed yes 40, no 21.

## 3. Contradictions between board marker and issue status

Primary: the card whose title names the issue. "Verdict" says which side is right, with the evidence from the issue file (its table row and its Done when section, or the lack of one) and the board line.

| Issue | File status | Board line (marker) | Verdict | Evidence |
| :--- | :--- | :--- | :--- | :--- |
| OPTS-016 | done | 122 [~] | file right | Done when is met: test, spec and board hash (`6395d448`, on origin/master). Its on-screen check is on M-0121, as the file says. Board line: mark OPTS-016 `[x]`; keep the M-0121 part open. |
| OPTS-014 | done | 124 [~] (card M-0123) | file right for OPTS-014 | Rig test `9e29cfb9`, decision 0073, both on origin/master. No Done when section in the file, so the evidence is the table. Card M-0123 stays `[~]` for its other items. |
| OPTS-052 | done | 173 [ ] (card M-0135 to M-0137) | file right | Table: "done (2026-12-29)" with the M-0135 scope note, commits `689d801f`, `880b70de`. Board card keeps the open M-0136 and M-0137 work. |
| OPTS-018 | done | 244 [~] | file right, check first | Table: done in `8a0148dc` (origin/master). Done when asks for a regenerated settings reference and two bloom tests; the file does not record those runs. |
| OPTS-049 | done | 262 [~] (keyboard rebinding) | file right | Table: M-0142 and M-0035 agree (decision 0081); keyboard rebinding is done on the board itself. Mark line 262 `[x]` with `a63a5730`. |
| OPTS-049 | done | 293 [ ] (gamepad and wheel) and 478 [~] | board right | The issue title is "Gamepad, wheel and driver's desk input". Line 293 says "gamepad and wheel bindings are open". The done status covers only its decision and milestone text, so the file is ahead. Reopen OPTS-049 or split the bindings into a new issue. |
| OPTS-044 | done | 473 [~] | board right | Done when point 2 needs a test that fails when the chain spread is removed. The file's own Research section says "No test covers it yet" and the test "has not been written or run". Set the file back to in-progress, or write the test. |
| OPTS-183 | done (commit 87bf1ea6) | 443 [~] | ? (lean board) | Table: "done (code): game check open"; the board says the same. No Done when section. The owner must decide whether a game check is part of done. |
| OPTS-188 | done, no commit listed | 437 [~] (card M-0184) | file right | Table: decided 2026-12-11, page 2026-12-12, ADR 0070. Add the commit hashes (the file lists none) before a `[x]` line is possible. |
| OPTS-167 | backlog | 448 [~] | file right | Table: "open: spike answered ... no-go"; the measurement is in OPTS-237. Board says "nothing started", so `[ ]`, not `[~]`. |
| OPTS-172 | backlog | 449 [~] | file right | Table: "open: spike answered ... no-go for the cumulative table", measured in OPTS-238. Board `[ ]`. |
| OPTS-241 | backlog | 450 [~] | file right | Table: "blocked by OPTS-240". Board `[ ]`. |
| OPTS-242 | backlog | 451 [~] | file right | Table: "not Ready. Micro bench first". Board `[ ]`. |
| OPTS-239 | backlog | 452 [~] | file right | Table: "not Ready. Measure first". Board `[ ]`. |
| OPTS-137 | in-progress | 216 [ ] (card M-0176 "proposed") | file right | Table: pool in code `2f8a66cf` (origin/master), both stories ticked; the research note says it misses when `OPTS_INSTANCING` is off. Board `[~]`. |
| OPTS-042 | in-progress | 471 [ ] ("proposed") | file right | Table: `8c0df16d` (origin/master); the `elec_battery_load` item is open. Board `[~]`. |
| OPTS-048 | in-progress | 477 [ ] | ? | Challenge crates exist (`e34b4f9a`, no caller), but the Done when decision (vision and editor README) is not recorded. Whether code without a caller means "started" is the owner's call. |
| OPTS-197 | in-progress | 547 [x] | file right | Table: size-limit test on origin/master (`7aa1d6f8`); the project lead's sign-off and the audit rerun are open. Board `[x]` is wrong: `[~]`. |
| OPTS-196 | in-progress | 106 [x] (card M-0159) | file right | Table: spatial playback implemented per decision 0088; open: a dated game run and the voice-file licence (owner). Board `[x]` is wrong: `[~]`. |
| OPTS-245 | done (decided, no commit) | 573 [ ] | file right on status | Table: decided by the owner 2026-12-27, decision 0077 exists; the worktree CLAUDE.md section 4 has no `--no-verify` rule any more. The `[x]` line needs a commit hash (decision 0077's commit); the file lists none. |
| OPTS-246 | done (decided, no commit) | 574 [ ] | ? | Table: items 1 to 4 decided, records 0075 and 0076 exist. The later rows of the table were not read in full, so the status of the other items is not checked. |
| OPTS-034 | dropped (superseded) | 684 [x] (Recently Done) | file right | Table: superseded; the owner dropped it 2026-11-27 (`6780c232`). The `[x]` marker means "archived"; the line should say dropped. |

Primary contradictions listed: 22 rows (OPTS-226 at line 277 is not one: that card is M-0056 and names OPTS-226 only as an overlap).

Mention-level: an issue number that appears later in a card whose marker belongs to another card. Not counted as a status conflict; "?" means the card text could mean the issue is open.

| Issue | File status | Line | Marker | Verdict |
| :--- | :--- | ---: | :---: | :--- |
| OPTS-025 | done | 125 | `[~]` | ? |
| OPTS-216 | done | 196 | `[~]` | cross-reference |
| OPTS-219 | done | 196 | `[~]` | cross-reference |
| OPTS-220 | done | 196 | `[~]` | cross-reference |
| OPTS-221 | done | 196 | `[~]` | cross-reference |
| OPTS-224 | backlog | 199 | `[~]` | cross-reference |
| OPTS-201 | done | 200 | `[~]` | cross-reference |
| OPTS-206 | done | 200 | `[~]` | cross-reference |
| OPTS-133 | backlog | 215 | `[~]` | ? |
| OPTS-134 | backlog | 215 | `[~]` | ? |
| OPTS-138 | in-progress | 216 | `[ ]` | cross-reference |
| OPTS-139 | done | 216 | `[ ]` | cross-reference |
| OPTS-140 | in-progress | 216 | `[ ]` | cross-reference |
| OPTS-226 | in-progress | 277 | `[ ]` | cross-reference |
| OPTS-159 | backlog | 443 | `[~]` | cross-reference |
| OPTS-237 | backlog | 448 | `[~]` | cross-reference |
| OPTS-238 | backlog | 449 | `[~]` | cross-reference |
| OPTS-169 | backlog | 450 | `[~]` | cross-reference |
| OPTS-170 | backlog | 451 | `[~]` | cross-reference |
| OPTS-173 | backlog | 452 | `[~]` | cross-reference |
| OPTS-162 | in-progress | 457 | `[ ]` | cross-reference |
| OPTS-053 | in-progress | 481 | `[x]` | ? |
| OPTS-232 | in-progress | 557 | `[x]` | cross-reference |
| OPTS-235 | in-progress | 559 | `[x]` | cross-reference |
| OPTS-232 | in-progress | 560 | `[x]` | cross-reference |
| OPTS-208 | in-progress | 568 | `[ ]` | cross-reference |
| OPTS-223 | backlog | 575 | `[x]` | cross-reference |
| OPTS-260 | in-progress | 589 | `[ ]` | cross-reference |

Mention-level rows: 28. "?" rows: OPTS-025 (done, but card line 125 says "reopened 2026-11-18"), OPTS-053 (in progress, card line 481 `[x]` names it), OPTS-133 and OPTS-134 (backlog, card line 215 `[~]` "unpaused 2026-12-04").

## 4. Totals (counted by script)

| Measure | Count |
| :--- | ---: |
| Checklist lines in BOARD.md (all at column 0) | 387 |
| `[x]` / `[~]` / `[ ]` | 189 / 116 / 82 |
| Lines with an ISS number (`[x]` / `[~]` / `[ ]`) | 162 (56 / 63 / 43) |
| Lines without an ISS number | 225 |
| Open without an ISS number | 92 |
| Section 1 classes: M / I / D / X / ? | 33 / 48 / 4 / 2 / 5 (sum 92) |
| Issue files | 249 (status: in-progress 104, done 78, backlog 64, dropped 2, blocked 1) |
| Issue files named on the board | 188 |
| Issue files not named (section 2) | 61 |
| Issue IDs on the board with no file | 22 (OPTS-007 to OPTS-041 range, historical) |
| Primary contradictions (section 3) | 22 |

Ticket figures: the ticket says 373 checklist lines; the file now has 387 (all at column 0). The 225 lines without an ISS number and the 92 open ones match the ticket.

## 5. Recommendation: generate BOARD.md from the issue files?

Not yet, and not in full. (1) Generation would lose the 92 open cards that have no issue file, with their verification notes; 33 of them are milestone cards whose text exists only on the board. (2) It would also lose the legend, the Definitions, the rules and the dated "Last updated" history, which are not in any issue file. (3) The 189 closed lines carry commit hashes that the issue frontmatter does not hold. (4) Feasible first steps: create issue files for the 48 I cards after review; move the 33 M cards into their milestone files as status lines; close the 4 D and 2 X cards. (5) Then generate only the "Board" section between markers. (6) Keep the definitions, legend, rules and history in a hand-written page, and record the change in a new decision; decision 0093 says the board stays hand-written. (7) `roadmap_audit.py` would then read the generated section and the issue frontmatter, and the Status rows of the issue tables would go (ticket AC 3). (8) This is a design decision for the owner.

## 6. Not done

- `scripts/planning/migrate_issues.py report` (ticket AC 2) was not run; it is outside the preparation scope.
- No commit hash of OPTS-245 or OPTS-246 decisions was found in the files; their `[x]` lines need one.
- `docs/dev/research/` has no README or index that lists reports, so no index was edited.
- The `?` classes in section 1 and the "?" verdicts in section 3 need an owner or orchestrator decision.

## 7. Corrected on 2026-12-31

Branch `agent/swarm-iss251b` (M-0182). Each row of section 3 was checked against the issue file and the current `docs/planning/BOARD.md`; the audit's line numbers had moved, and some rows were already true when checked. Commit hashes were checked with `git merge-base --is-ancestor <hash> origin/master` (local ref `a108bf3b`). Board line numbers below are those after this change.

| Item | Change | Evidence |
| :--- | :--- | :--- |
| OPTS-016 | Line 122 (M-0121, `[~]` kept) names OPTS-016 as done and points to its own `[x]` line 682. | File `done`; `6395d448` on master; test `a_texture_loaded_before_the_cover_changes_...` in `crates/opts-bevy/src/model/season_refresh/tests.rs:33`. On-screen check stays on M-0121. |
| OPTS-014 | None. Line 124 (M-0123) already says the battery-off path is closed in M-0160 (OPTS-014). | File `done`; `9e29cfb9` on master. Lines 170 and 251 are two `[x]` cards for OPTS-014 (duplicate, not merged; see below). |
| OPTS-052 | None to the marker. Line 173 (M-0135, `[ ]` kept) and line 480 `[x]`. | File `done`; `689d801f`, `880b70de` on master. |
| OPTS-018 ("check first") | None. The board line already says done. | Both named tests exist (`crates/opts-bevy/src/bloom/tests.rs:71` and `:80`); the settings reference test `reference_page_is_up_to_date` exists (`crates/opts-game/src/settings_registry/tests/descriptors.rs:69`, `UPDATE_SETTINGS_DOC`); the file's Outcome records the 7-pass run and the removal check. `8a0148dc` on master. |
| OPTS-049 | File set to `in-progress`, `resolution: null`; Status row names what is open. Board lines 292 `[ ]` and 477 `[~]` kept. | Board line 292 says gamepad and wheel bindings are open; Done when point 1 (M-0142 and M-0035 agree) not confirmed; hardware wheel test and `hidapi` licence review open. |
| OPTS-044 | File set to `in-progress`, `resolution: null`; Status row names what is open. Board line 472 `[~]` kept. | Done when point 2 (a test that fails without the spread) is not run; the test `large_trailer_push_clamps_joint_and_spreads_remainder_to_head` exists (`crates/opts-world-load/src/collision/player/chain.rs:106`), but no failing-without-spread run is recorded. |
| OPTS-183 | None. Left, see section 8. | File says `done (code)` with the game check open; no Done when section. |
| OPTS-188 | `commits: [b6e2a4aa, 64c0bbdd]` added; line 436 (M-0184, `[~]` kept) cites the hashes. | Page `b6e2a4aa` (2026-12-12); ADR 0070 accepted `64c0bbdd`; both on master. The card is a milestone card, so its marker stays. |
| OPTS-167 | Line 447 (M-0194, `[~]` kept): "OPTS-167 backlog" added. | File `backlog`, spike no-go in the desk note. Marker left (milestone rule), see section 8. |
| OPTS-172 | Line 448 (M-0195, `[~]` kept): "OPTS-172 backlog" added. | File `backlog`. Marker left, see section 8. |
| OPTS-241 | Line 449 (M-0188 mention, `[~]` kept): "OPTS-241 backlog, blocked by OPTS-240, not Ready" added. | File `backlog`, blocked by OPTS-240. Primary card line 457 is `[ ]`. |
| OPTS-242 | Line 450 (M-0189 mention, `[~]` kept): "OPTS-242 backlog, not Ready" added. | File `backlog`. Primary card line 458 is `[ ]`. |
| OPTS-239 | Line 451 (M-0196 mention, `[~]` kept): "OPTS-239 backlog, not Ready" added. | File `backlog`. Primary card line 455 is `[ ]`. |
| OPTS-137 | Line 216 (M-0176 proposed, `[ ]` kept): "in progress" with pool `2f8a66cf` and the open loader and `OPTS_INSTANCING` gap added. | File `in-progress`, `2f8a66cf` on master. |
| OPTS-042 | Line 470 (RG-01, `[ ]` to `[~]`): in-progress text added (`8c0df16d`; `elec_battery_load` open). | File `in-progress`; `8c0df16d` on master. This card names OPTS-042 as its only issue, so the marker follows the issue. |
| OPTS-048 | None. Left, see section 8. | |
| OPTS-197 | Unchanged `[x]`: the owner closed the milestone card M-0066 on 2026-12-21; the open rest is OPTS-197. | Verdict of section 3 withdrawn. |
| OPTS-196 | Unchanged `[x]`: the owner closed the milestone card M-0159 on 2026-12-21; the open rest is OPTS-196. | Verdict of section 3 withdrawn. |
| OPTS-245 | Line 572 `[ ]` to `[x]` with `6085ec78`; `commits: [6085ec78]` in the file. | Decision 0077 added in `6085ec78`, an ancestor of origin/master. |
| OPTS-246 | Line 573 `[ ]` to `[x]` with `01341e89`; `commits: [01341e89]` in the file. | Records 0075 and 0076 in `01341e89`; OPTS-182 points at 0075; OPTS-243 is `done`; the OPTS-221 split is written. Acceptance criteria met on the evidence read. |
| OPTS-034 | Line 683 stays `[x]` (archived), text now says dropped. | File `dropped`; `6780c232` on master. |
| OPTS-025 (mention, line 125) | None. | File `done`; the line names it as the completed records split. |
| OPTS-053 (mention, line 480) | None. | File `in-progress`; the RG-11 card names it only as the printer link. |
| OPTS-133, OPTS-134 (mentions, line 215) | None. | Files `backlog`; the M-0175 card is `[~]` for the milestone, and the two epics are not started. Consistent. |
| D cards, M-0154 (lines 108 and 249) | One line kept (line 108, `[~]`); the verification text of line 249 merged into it; line 249 removed. | Both were `[~]` with the same title and milestone. |

## 8. Left open

- **Marker of milestone cards in `[~]` with "nothing started"** (lines 447 to 451: M-0194, M-0195, M-0188, M-0189, M-0196). The rule keeps milestone markers, but these milestones are `proposed` and nothing is started. Needs a decision on the milestone files (OPTS-167, OPTS-172, OPTS-239, OPTS-241, OPTS-242 are `backlog`).
- **OPTS-183 (line 442)**: file `done (code)` with the game check open, and no Done when section. Owner decides whether the game check is part of done. Not changed.
- **OPTS-048 (line 476)**: `in-progress`, challenge crates exist with no caller; the Done when decision (vision and editor README) is not recorded. Owner's call. Not changed.
- **Duplicate cards for OPTS-014**: lines 170 and 251 are both `[x]` and both name OPTS-014. Not merged (only the M-0154 pair was in scope).
- **OPTS-245 and OPTS-246** are `[x]` in the open section (lines 572 and 573); they could move to "Recently Done". Not moved.
- **Local CI (`local_ci.py --fast --strict`)**: fails on two modules, not caused by this change. `10-hygiene`: the EOF blank line of this report (fixed in this change). `15-format`: `rustfmt --check` fails on Rust files that other agents merged into this branch since `a108bf3b` (for example `crates/opts-sim/src/script/inspect/tests.rs`, changed by `0a1a492e` and `7a6e160b`). Not fixed here: the task is documentation only.
