# Priority list and ticket graph

Status report, part 3 (topic: priority list and ticket graph). Snapshot: `origin/master` at `df9593de`, 2027-01-01 (UTC).
Source of truth: the frontmatter of the 305 files under [docs/planning/issues/](../../../planning/issues/). The generated [PRIORITY-LIST.md](../../../planning/PRIORITY-LIST.md) and [BOARD.md](../../../planning/BOARD.md) are checked against it in section 7.

## 1. Summary

- 305 issue files; 221 are open (status not `done` or `dropped`): 121 `in-progress`, 99 `backlog`, 1 `blocked`. 82 are done, 2 dropped.
- Open by priority: 11 critical, 63 high, 64 medium, 83 low. The 11 critical tickets are the frame-budget and mirror work (OPTS-157 to OPTS-186), OPTS-290 (water textures) and the content epic OPTS-291.
- The blocker graph is thin: 23 open-to-open edges touching 19 blocked tickets, no cycles, longest chain 4 tickets (OPTS-260 → OPTS-261 → OPTS-262 → OPTS-321).
- 202 of 221 open tickets have no open blocker. The graph therefore does not explain the backlog; the limit is the owner-decision gate below.
- 122 open tickets carry a decision brief with at least one owner question (281 questions in total); most have 2 or 3. These are the real gate for the high and critical items.
- The split epics (OPTS-061 to OPTS-068, OPTS-084, OPTS-085, OPTS-126, OPTS-127) are high and in progress, and each has 1 to 4 owner questions.
- The priority table matches the frontmatter for all 221 open tickets (status, priority, type). One blocker differs (OPTS-223).
- 37 open tickets have no reference anywhere in BOARD.md, against the rule that each open ticket has a board line.
- 17 board checkboxes need a hand check; the script reads the first ID on each line, which is not always the item the line is about.
- Ready-now is computed from blockers only, so 121 in-progress tickets count as ready. That means unblocked, not unclaimed.

## 2. Counts

Method: `graph.py` (run with `python3 -I`) parses the frontmatter of every `*.md` under `docs/planning/issues/` (text between the first two `---` lines, one `key: value` per line; `blocked_by` read as a list of `OPTS-nnn` tokens). Open = status not `done` or `dropped`. Tallies are `collections.Counter` over all files and over the open subset.

| Type | All | Open |
|---|---:|---:|
| task | 174 | 130 |
| bug | 55 | 34 |
| epic | 44 | 37 |
| gap | 19 | 9 |
| story | 13 | 11 |
| **total** | **305** | **221** |

| Status | All | Open |
|---|---:|---:|
| in-progress | 121 | 121 |
| backlog | 99 | 99 |
| blocked | 1 | 1 |
| done | 82 | 0 |
| dropped | 2 | 0 |
| **total** | **305** | **221** |

| Priority | All | Open |
|---|---:|---:|
| critical | 18 | 11 |
| high | 85 | 63 |
| medium | 95 | 64 |
| low | 107 | 83 |
| **total** | **305** | **221** |

| Severity | All | Open |
|---|---:|---:|
| critical | 1 | 0 |
| major | 39 | 27 |
| minor | 78 | 54 |
| (none) | 187 | 140 |
| **total** | **305** | **221** |

Severity `(none)` means `severity: null` in the frontmatter (mostly tasks and epics).

## 3. Top 25 open tickets

Order: priority, then severity, then ID, the same rule as [PRIORITY-LIST.md](../../../planning/PRIORITY-LIST.md). Blocker = open blockers only.

| # | ID | Title | Status | Blocker |
|---:|---|---|---|---|
| 1 | [OPTS-157](../../../planning/issues/tasks/OPTS-157-perf-tile-spawn-spikes.md) | Tile subtree spawn causes 40 to 80 ms frames: spread spawning with an entity budget | in-progress | - |
| 2 | [OPTS-158](../../../planning/issues/tasks/OPTS-158-perf-mirror-cost.md) | Two mirror cameras cost about 9 ms of a 17 ms frame on Spandau | in-progress | - |
| 3 | [OPTS-160](../../../planning/issues/tasks/OPTS-160-perf-tile-coordinator-quadratic.md) | Tile-parse coordinator: `is_known` scans the queue on every request; in-flight limit is fixed at 2 | in-progress | - |
| 4 | [OPTS-165](../../../planning/issues/tasks/OPTS-165-perf-n1-frame-work-budget-ledger.md) | N1: frame work-budget ledger across systems | backlog | - |
| 5 | [OPTS-177](../../../planning/issues/tasks/OPTS-177-perf-c4-opts-frame-ledger.md) | C4: new crate `opts-frame-ledger` (L2) or extension of `opts-stream-budget` | backlog | - |
| 6 | [OPTS-180](../../../planning/issues/tasks/OPTS-180-perf-q1-mirror-ladder.md) | Owner decision Q1: approve a mirror-refresh change on the ladder? | in-progress | - |
| 7 | [OPTS-181](../../../planning/issues/tasks/OPTS-181-perf-q2-frame-ledger-delay.md) | Owner decision Q2: generalise the streaming budget into a frame ledger, and accept a visible spawn delay? | backlog | - |
| 8 | [OPTS-185](../../../planning/issues/tasks/OPTS-185-perf-q6-frame-target.md) | Owner decision Q6: frame target for 60 fps versus 30 fps on the lower settings | backlog | - |
| 9 | [OPTS-186](../../../planning/issues/tasks/OPTS-186-perf-q7-cold-maps.md) | Owner decision Q7: measure the two other reference maps cold before any load-time decision? | backlog | - |
| 10 | [OPTS-290](../../../planning/issues/tasks/OPTS-290-water-per-map-water-textures-and-the-water-marker-rule.md) | Water: per-map water textures and the [water] marker rule | in-progress | - |
| 11 | [OPTS-291](../../../planning/issues/epics/OPTS-291-content-fidelity-pass-pedestrians-parked-and-driving-cars-hamburg-wupp.md) | Content fidelity pass: pedestrians, parked and driving cars, Hamburg, Wuppertal stations and T-crossings | in-progress | - |
| 12 | [OPTS-012](../../../planning/issues/bugs/OPTS-012-tunnel-zones-empty-splines.md) | Tunnel and spatial-zone detection never runs in play | in-progress | - |
| 13 | [OPTS-036](../../../planning/issues/bugs/OPTS-036-free-drive-boarding.md) | Free drive boards no passenger | in-progress | - |
| 14 | [OPTS-047](../../../planning/issues/gaps/OPTS-047-career-and-progression.md) | Career and progression are promised but not planned | backlog | - |
| 15 | [OPTS-060](../../../planning/issues/bugs/OPTS-060-falkensee-barriers-orientation.md) | Barriers at Falkensee Bahnhof are turned wrongly | in-progress | - |
| 16 | [OPTS-061](../../../planning/issues/tasks/OPTS-061-split-opts-bevy.md) | Split opts-bevy to make room under its line budget | in-progress | - |
| 17 | [OPTS-062](../../../planning/issues/tasks/OPTS-062-split-opts-game.md) | Split opts-game to make room under its line budget | in-progress | - |
| 18 | [OPTS-063](../../../planning/issues/tasks/OPTS-063-bevy-dependency-rule.md) | The crate-graph rule that only three crates may depend on Bevy | in-progress | - |
| 19 | [OPTS-064](../../../planning/issues/epics/OPTS-064-epic-split-opts-game.md) | Epic: split opts-game into smaller crates | in-progress | - |
| 20 | [OPTS-065](../../../planning/issues/epics/OPTS-065-epic-split-opts-bevy.md) | Epic: split opts-bevy into smaller crates | in-progress | - |
| 21 | [OPTS-066](../../../planning/issues/epics/OPTS-066-epic-split-opts-sim.md) | Epic: split opts-sim into smaller crates | in-progress | - |
| 22 | [OPTS-067](../../../planning/issues/epics/OPTS-067-epic-split-omsi-world.md) | Epic: split opts-game's omsi_world into smaller crates | in-progress | - |
| 23 | [OPTS-068](../../../planning/issues/epics/OPTS-068-epic-split-shell-and-pause.md) | Epic: split opts-game's shell and pause functions into smaller crates | in-progress | - |
| 24 | [OPTS-071](../../../planning/issues/bugs/OPTS-071-terrain-height-service-and-water.md) | One height service, normal stitching, water waves and the Rheinhausen floating object | in-progress | - |
| 25 | [OPTS-074](../../../planning/issues/bugs/OPTS-074-vehicle-controls-and-dashboard-open-items.md) | Vehicle controls, start procedures and dashboard displays: open items | in-progress | - |

## 4. Blocker chains

Edges are the `blocked_by` entries whose blocker is also open. Done and dropped blockers are not edges.

- Open-to-open edges: 23. Blocked tickets: 19. Cycles: none.
- Longest chain: 4 tickets, OPTS-260 → OPTS-261 → OPTS-262 → OPTS-321 (OPTS-321 also waits on OPTS-323).
- Roots with several dependents: OPTS-318 (→ OPTS-314, 315, 316, 317), OPTS-326 (→ OPTS-327, 329, 330), OPTS-331 (→ OPTS-328, 330), OPTS-223 (→ OPTS-224, 227), OPTS-240 (→ OPTS-169, 241).
- OPTS-210 is `blocked` and waits on OPTS-208 (in progress). OPTS-169 (N5 index sidecar, high) waits on OPTS-240, an owner decision on how allocations are counted.

| Blocker | Blocked ticket | Status (blocker → blocked) |
|---|---|---|
| OPTS-208 | OPTS-210 | in-progress → blocked |
| OPTS-223 | OPTS-224 | backlog → backlog |
| OPTS-223 | OPTS-227 | backlog → backlog |
| OPTS-226 | OPTS-227 | in-progress → backlog |
| OPTS-240 | OPTS-169 | backlog → backlog |
| OPTS-240 | OPTS-241 | backlog → backlog |
| OPTS-260 | OPTS-261 | in-progress → backlog |
| OPTS-260 | OPTS-320 | in-progress → backlog |
| OPTS-261 | OPTS-262 | backlog → backlog |
| OPTS-262 | OPTS-263 | backlog → backlog |
| OPTS-262 | OPTS-321 | backlog → backlog |
| OPTS-270 | OPTS-272 | backlog → backlog |
| OPTS-271 | OPTS-272 | backlog → backlog |
| OPTS-318 | OPTS-314 | backlog → backlog |
| OPTS-318 | OPTS-315 | backlog → backlog |
| OPTS-318 | OPTS-316 | backlog → backlog |
| OPTS-318 | OPTS-317 | backlog → backlog |
| OPTS-323 | OPTS-321 | backlog → backlog |
| OPTS-326 | OPTS-327 | backlog → backlog |
| OPTS-326 | OPTS-329 | backlog → backlog |
| OPTS-326 | OPTS-330 | backlog → backlog |
| OPTS-331 | OPTS-328 | backlog → backlog |
| OPTS-331 | OPTS-330 | backlog → backlog |

Blockers that are done or dropped, so not edges: OPTS-222.

## 5. Ready now

Ready = open and no open blocker: **202 of 221** (in-progress 121, backlog 81). OPTS-210 is not ready (blocked by OPTS-208). Ready does not mean free to start: in-progress tickets are already claimed.

Backlog tickets with no open blocker, in priority order:

OPTS-165 (critical), OPTS-177 (critical), OPTS-181 (critical), OPTS-185 (critical), OPTS-186 (critical), OPTS-047 (high), OPTS-159 (high), OPTS-161 (high), OPTS-168 (high), OPTS-170 (high), OPTS-171 (high), OPTS-174 (high), OPTS-176 (high), OPTS-178 (high), OPTS-184 (high), OPTS-240 (high), OPTS-242 (high), OPTS-276 (high), OPTS-279 (high), OPTS-280 (high), OPTS-281 (high), OPTS-288 (high), OPTS-292 (high), OPTS-294 (high), OPTS-300 (high), OPTS-301 (high), OPTS-302 (high), OPTS-303 (high), OPTS-322 (high), OPTS-326 (high), OPTS-143 (medium), OPTS-145 (medium), OPTS-163 (medium), OPTS-167 (medium), OPTS-172 (medium), OPTS-173 (medium), OPTS-175 (medium), OPTS-179 (medium), OPTS-223 (medium), OPTS-238 (medium), OPTS-239 (medium), OPTS-253 (medium), OPTS-282 (medium), OPTS-283 (medium), OPTS-284 (medium), OPTS-287 (medium), OPTS-289 (medium), OPTS-295 (medium), OPTS-304 (medium), OPTS-305 (medium), OPTS-311 (medium), OPTS-318 (medium), OPTS-323 (medium), OPTS-331 (medium), OPTS-043 (low), OPTS-046 (low), OPTS-050 (low), OPTS-051 (low), OPTS-054 (low), OPTS-081 (low), OPTS-133 (low), OPTS-134 (low), OPTS-211 (low), OPTS-212 (low), OPTS-213 (low), OPTS-214 (low), OPTS-264 (low), OPTS-265 (low), OPTS-266 (low), OPTS-267 (low), OPTS-268 (low), OPTS-269 (low), OPTS-270 (low), OPTS-271 (low), OPTS-286 (low), OPTS-306 (low), OPTS-307 (low), OPTS-308 (low), OPTS-309 (low), OPTS-310 (low), OPTS-312 (low)

In-progress tickets with no open blocker, in priority order:

OPTS-157, OPTS-158, OPTS-160, OPTS-180, OPTS-290, OPTS-291, OPTS-012, OPTS-036, OPTS-060, OPTS-061, OPTS-062, OPTS-063, OPTS-064, OPTS-065, OPTS-066, OPTS-067, OPTS-068, OPTS-071, OPTS-074, OPTS-075, OPTS-083, OPTS-084, OPTS-085, OPTS-094, OPTS-095, OPTS-098, OPTS-099, OPTS-100, OPTS-102, OPTS-126, OPTS-127, OPTS-136, OPTS-141, OPTS-162, OPTS-164, OPTS-189, OPTS-191, OPTS-232, OPTS-235, OPTS-293, OPTS-299, OPTS-313, OPTS-128, OPTS-142, OPTS-146, OPTS-148, OPTS-151, OPTS-153, OPTS-197, OPTS-200, OPTS-215, OPTS-226, OPTS-251, OPTS-252, OPTS-255, OPTS-256, OPTS-257, OPTS-258, OPTS-260, OPTS-273, OPTS-274, OPTS-275, OPTS-277, OPTS-278, OPTS-285, OPTS-296, OPTS-297, OPTS-298, OPTS-027, OPTS-042, OPTS-048, OPTS-049, OPTS-053, OPTS-055, OPTS-056, OPTS-058, OPTS-070, OPTS-072, OPTS-073, OPTS-076, OPTS-077, OPTS-078, OPTS-082, OPTS-090, OPTS-092, OPTS-096, OPTS-101, OPTS-103, OPTS-104, OPTS-105, OPTS-107, OPTS-108, OPTS-109, OPTS-110, OPTS-111, OPTS-112, OPTS-113, OPTS-114, OPTS-115, OPTS-116, OPTS-117, OPTS-118, OPTS-119, OPTS-120, OPTS-121, OPTS-122, OPTS-123, OPTS-124, OPTS-130, OPTS-132, OPTS-135, OPTS-137, OPTS-138, OPTS-140, OPTS-144, OPTS-149, OPTS-150, OPTS-195, OPTS-196, OPTS-208, OPTS-209

## 6. Owner-decision list

A ticket is listed when its file has a `## Decision brief` section with at least one question. The count is the number on the line `Number of open questions: N.`; when that line is missing, the number of `### Q<n>` headings is used.

- 221 open tickets: 122 with a brief and at least one question (281 questions), 84 with a brief and zero questions, 15 with no brief.
- All 206 decision briefs in the repository are on open tickets. None sits on a done or dropped ticket.
- Questions per listed ticket: 1 question(s): 24, 2 question(s): 51, 3 question(s): 35, 4 question(s): 10, 5 question(s): 2.

| ID | Priority | Status | Questions | Title |
|---|---|---|---:|---|
| [OPTS-157](../../../planning/issues/tasks/OPTS-157-perf-tile-spawn-spikes.md) | critical | in-progress | 2 | Tile subtree spawn causes 40 to 80 ms frames: spread spawning with an entity budget |
| [OPTS-158](../../../planning/issues/tasks/OPTS-158-perf-mirror-cost.md) | critical | in-progress | 2 | Two mirror cameras cost about 9 ms of a 17 ms frame on Spandau |
| [OPTS-160](../../../planning/issues/tasks/OPTS-160-perf-tile-coordinator-quadratic.md) | critical | in-progress | 2 | Tile-parse coordinator: `is_known` scans the queue on every request; in-flight limit is fixed at 2 |
| [OPTS-012](../../../planning/issues/bugs/OPTS-012-tunnel-zones-empty-splines.md) | high | in-progress | 3 | Tunnel and spatial-zone detection never runs in play |
| [OPTS-036](../../../planning/issues/bugs/OPTS-036-free-drive-boarding.md) | high | in-progress | 1 | Free drive boards no passenger |
| [OPTS-060](../../../planning/issues/bugs/OPTS-060-falkensee-barriers-orientation.md) | high | in-progress | 1 | Barriers at Falkensee Bahnhof are turned wrongly |
| [OPTS-061](../../../planning/issues/tasks/OPTS-061-split-opts-bevy.md) | high | in-progress | 3 | Split opts-bevy to make room under its line budget |
| [OPTS-062](../../../planning/issues/tasks/OPTS-062-split-opts-game.md) | high | in-progress | 3 | Split opts-game to make room under its line budget |
| [OPTS-063](../../../planning/issues/tasks/OPTS-063-bevy-dependency-rule.md) | high | in-progress | 3 | The crate-graph rule that only three crates may depend on Bevy |
| [OPTS-064](../../../planning/issues/epics/OPTS-064-epic-split-opts-game.md) | high | in-progress | 3 | Epic: split opts-game into smaller crates |
| [OPTS-065](../../../planning/issues/epics/OPTS-065-epic-split-opts-bevy.md) | high | in-progress | 3 | Epic: split opts-bevy into smaller crates |
| [OPTS-066](../../../planning/issues/epics/OPTS-066-epic-split-opts-sim.md) | high | in-progress | 2 | Epic: split opts-sim into smaller crates |
| [OPTS-067](../../../planning/issues/epics/OPTS-067-epic-split-omsi-world.md) | high | in-progress | 2 | Epic: split opts-game's omsi_world into smaller crates |
| [OPTS-068](../../../planning/issues/epics/OPTS-068-epic-split-shell-and-pause.md) | high | in-progress | 1 | Epic: split opts-game's shell and pause functions into smaller crates |
| [OPTS-071](../../../planning/issues/bugs/OPTS-071-terrain-height-service-and-water.md) | high | in-progress | 3 | One height service, normal stitching, water waves and the Rheinhausen floating object |
| [OPTS-074](../../../planning/issues/bugs/OPTS-074-vehicle-controls-and-dashboard-open-items.md) | high | in-progress | 2 | Vehicle controls, start procedures and dashboard displays: open items |
| [OPTS-075](../../../planning/issues/bugs/OPTS-075-trailer-front-seam-and-couple-front.md) | high | in-progress | 3 | Trailer-front seam (pitch and roll) and the trailers the data does not yet support |
| [OPTS-083](../../../planning/issues/tasks/OPTS-083-audit-against-coding-rules.md) | high | in-progress | 4 | Audit the codebase against the coding rules |
| [OPTS-084](../../../planning/issues/epics/OPTS-084-epic-split-opts-game-state.md) | high | in-progress | 3 | Epic: split opts-game-state into smaller crates |
| [OPTS-085](../../../planning/issues/epics/OPTS-085-epic-split-opts-traffic.md) | high | in-progress | 3 | Epic: split opts-traffic into smaller crates |
| [OPTS-094](../../../planning/issues/tasks/OPTS-094-move-in-source-tests-to-tests-dirs.md) | high | in-progress | 3 | Move the tests out of src/ into their own tests/ directories |
| [OPTS-095](../../../planning/issues/tasks/OPTS-095-opts-bevy-dependency-cycle.md) | high | in-progress | 2 | The opts-bevy dependency cycle blocks Bevy routing for crate splits |
| [OPTS-098](../../../planning/issues/tasks/OPTS-098-evidence-legend-and-mutation-test-statements.md) | high | in-progress | 5 | Reconcile the evidence legend and the \"no mutation tests\" statements |
| [OPTS-099](../../../planning/issues/tasks/OPTS-099-model-cfg-mesh-base-rule.md) | high | in-progress | 3 | Settle the base folder of `[mesh]` in model.cfg |
| [OPTS-100](../../../planning/issues/tasks/OPTS-100-texture-fallback-chain.md) | high | in-progress | 4 | Settle the texture fallback chain against the spec and the code |
| [OPTS-102](../../../planning/issues/tasks/OPTS-102-prt-hole-dsc-mp3-reader-trace.md) | high | in-progress | 3 | Trace the readers of .prt, .hole, .dsc and .mp3 |
| [OPTS-126](../../../planning/issues/epics/OPTS-126-epic-decouple-ground-height-and-state-crates.md) | high | in-progress | 4 | Epic: decouple the five crates from Bevy through the opts-bevy facade |
| [OPTS-127](../../../planning/issues/epics/OPTS-127-epic-direct-bevy-dependencies.md) | high | in-progress | 4 | Epic: direct Bevy dependencies outside the exempt crates (rule 4) |
| [OPTS-136](../../../planning/issues/bugs/OPTS-136-glass-brightens-with-ao.md) | high | in-progress | 2 | Window glass brightens and speckles with screen-space ambient occlusion on |
| [OPTS-141](../../../planning/issues/tasks/OPTS-141-glass-visual-traffic.md) | high | in-progress | 3 | Visual check: AI traffic vehicles with and without AO |
| [OPTS-159](../../../planning/issues/tasks/OPTS-159-perf-static-merging.md) | high | backlog | 2 | Static merging (instancing layer c) is researched but not productised |
| [OPTS-235](../../../planning/issues/tasks/OPTS-235-gate-commit-tier.md) | high | in-progress | 2 | Gate: commit tier without tests, run before each commit |
| [OPTS-240](../../../planning/issues/tasks/OPTS-240-owner-decision-unsafe-counting-allocator.md) | high | backlog | 1 | owner decision: how allocation counts are taken in benches and tests |
| [OPTS-242](../../../planning/issues/tasks/OPTS-242-perf-spawn-batch-measurement.md) | high | backlog | 2 | measure the apply cost of tile spawns before any spawn batch |
| [OPTS-276](../../../planning/issues/bugs/OPTS-276-ahlheim-v5-eichenhoehe-bf-curbs-below-the-ground-one-slab-over-the-roa.md) | high | backlog | 2 | Ahlheim V5 Eichenhöhe Bf: curbs below the ground; one slab over the road |
| [OPTS-279](../../../planning/issues/bugs/OPTS-279-bus-stop-sign-fonts-are-too-small-any-stop-of-ahlheim-v5.md) | high | backlog | 1 | Bus-stop sign fonts are too small (any stop of Ahlheim V5) |
| [OPTS-280](../../../planning/issues/bugs/OPTS-280-ahlheim-v5-eichenhoehe-bf-platforms-below-the-asphalt-plane.md) | high | backlog | 1 | Ahlheim V5 Eichenhöhe Bf: platforms below the asphalt plane |
| [OPTS-299](../../../planning/issues/bugs/OPTS-299-matl-alpha-0-must-ignore-texture-alpha-f-geom-partial-f-render-empty.md) | high | in-progress | 1 | [matl_alpha] 0 must ignore texture alpha (F-GEOM-PARTIAL, F-RENDER-EMPTY) |
| [OPTS-300](../../../planning/issues/bugs/OPTS-300-f-text-not-shown-408-text-textures-fed-by-named-string-variables.md) | high | backlog | 2 | F-TEXT-NOT-SHOWN (408): text textures fed by named string variables |
| [OPTS-301](../../../planning/issues/bugs/OPTS-301-f-geom-outside-and-f-xform-scale-104-harness-false-verdicts.md) | high | backlog | 1 | F-GEOM-OUTSIDE and F-XFORM-SCALE (104): harness false verdicts |
| [OPTS-142](../../../planning/issues/tasks/OPTS-142-glass-visual-trains.md) | medium | in-progress | 2 | Visual check: train windows from a platform, with and without AO |
| [OPTS-143](../../../planning/issues/tasks/OPTS-143-glass-visual-scenery.md) | medium | backlog | 2 | Visual check: scenery facade with glass windows at street level, with and without AO |
| [OPTS-145](../../../planning/issues/epics/OPTS-145-epic-editor-procedural-builder-and-asset-library.md) | medium | backlog | 5 | Epic: editor builder tool for procedural generation, and an asset library |
| [OPTS-146](../../../planning/issues/bugs/OPTS-146-settings-pane-does-not-scroll.md) | medium | in-progress | 1 | The in-game Settings pane does not scroll |
| [OPTS-148](../../../planning/issues/bugs/OPTS-148-snow-cover-flickers-with-camera-distance.md) | medium | in-progress | 1 | Snow on splines, roads and trees appears and disappears with the camera distance |
| [OPTS-151](../../../planning/issues/bugs/OPTS-151-bus-creeps-in-neutral-and-on-flat-ground.md) | medium | in-progress | 3 | The MAN SD200 creeps from rest in neutral and in drive with the pedal released |
| [OPTS-153](../../../planning/issues/bugs/OPTS-153-rail-trains-on-normal-tracks.md) | medium | in-progress | 3 | Rail vehicles drive on the normal railroads, not on their own track |
| [OPTS-200](../../../planning/issues/epics/OPTS-200-blender-agent-toolkit-epic.md) | medium | in-progress | 2 | Epic: Blender agent toolkit for OPTS content |
| [OPTS-215](../../../planning/issues/epics/OPTS-215-epic-opts-scripting-language-and-built-in-editor.md) | medium | in-progress | 2 | Epic: OPTS scripting language and built-in editor |
| [OPTS-226](../../../planning/issues/tasks/OPTS-226-editor-mvp-l2-editing-buffer-and-opts-gui-view-with-the-eight-features.md) | medium | in-progress | 3 | Editor MVP: L2 editing buffer and opts-gui view with the eight features of strategy section 3 |
| [OPTS-238](../../../planning/issues/tasks/OPTS-238-perf-lane-sample-cache-and-obstacle-pass.md) | medium | backlog | 2 | cache lane sample lists and measure the obstacle pass |
| [OPTS-239](../../../planning/issues/tasks/OPTS-239-perf-collision-grid-csr-bench.md) | medium | backlog | 2 | CSR collision grid bench against the HashMap grid |
| [OPTS-241](../../../planning/issues/tasks/OPTS-241-perf-tile-scan-allocation-count.md) | medium | backlog | 2 | allocation count and timing of the OMSI tile scanner |
| [OPTS-251](../../../planning/issues/tasks/OPTS-251-board-cards-without-issue-file.md) | medium | in-progress | 2 | Board cards without an issue file, and when BOARD.md becomes generated |
| [OPTS-253](../../../planning/issues/tasks/OPTS-253-research-one-definition-of-the-language.md) | medium | backlog | 3 | Research: one definition of the content language for both compilers |
| [OPTS-255](../../../planning/issues/tasks/OPTS-255-anima-specification-part-1-types-and-objects.md) | medium | in-progress | 3 | Anima specification, part 1: types and objects |
| [OPTS-256](../../../planning/issues/tasks/OPTS-256-anima-specification-part-2-instances.md) | medium | in-progress | 2 | Anima specification, part 2: instances |
| [OPTS-257](../../../planning/issues/tasks/OPTS-257-anima-specification-part-3-world.md) | medium | in-progress | 3 | Anima specification, part 3: world |
| [OPTS-258](../../../planning/issues/tasks/OPTS-258-anima-specification-part-4-time-and-rules.md) | medium | in-progress | 3 | Anima specification, part 4: time and rules |
| [OPTS-273](../../../planning/issues/bugs/OPTS-273-doors-3-and-4-do-not-open-with-shift-or-shift.md) | medium | in-progress | 2 | Doors 3 and 4 do not open with Shift+/ or Shift+* |
| [OPTS-274](../../../planning/issues/bugs/OPTS-274-wipers-cannot-be-switched-on-except-with-the-w-key.md) | medium | in-progress | 2 | Wipers cannot be switched on except with the W key |
| [OPTS-275](../../../planning/issues/bugs/OPTS-275-vehicle-list-long-names-are-cut-off.md) | medium | in-progress | 1 | Vehicle list: long names are cut off |
| [OPTS-277](../../../planning/issues/tasks/OPTS-277-audio-spec-volcurve-script-variables-and-omsi-s-3d-fall-off.md) | medium | in-progress | 2 | Audio spec: [volcurve] script variables and OMSI's [3d] fall-off |
| [OPTS-282](../../../planning/issues/bugs/OPTS-282-koeln-and-ahlheim-ground-decals-hatch-island-10-cm-above-the-asphalt.md) | medium | backlog | 1 | Köln and Ahlheim ground decals: hatch island 10 cm above the asphalt |
| [OPTS-283](../../../planning/issues/bugs/OPTS-283-bremen-borchsholt-street-texture.md) | medium | backlog | 1 | Bremen Borchsholt: street texture |
| [OPTS-284](../../../planning/issues/bugs/OPTS-284-berlin-westerwaldstrasse-floating-cars.md) | medium | backlog | 1 | Berlin Westerwaldstraße: floating cars |
| [OPTS-304](../../../planning/issues/bugs/OPTS-304-man-nlc-21-engine-sound-is-silent-inside-the-trailer.md) | medium | backlog | 2 | MAN NLC 21: engine sound is silent inside the trailer |
| [OPTS-305](../../../planning/issues/bugs/OPTS-305-ai-vehicle-sounds-are-all-the-same-and-too-loud-especially-inside-the.md) | medium | backlog | 2 | AI vehicle sounds are all the same and too loud, especially inside the bus |
| [OPTS-311](../../../planning/issues/bugs/OPTS-311-vehicle-assets-are-not-released-on-despawn.md) | medium | backlog | 1 | Vehicle assets are not released on despawn |
| [OPTS-027](../../../planning/issues/tasks/OPTS-027-m0124-evidence.md) | low | in-progress | 2 | M-0124 marked complete with an open item |
| [OPTS-049](../../../planning/issues/tasks/OPTS-049-gamepad-wheel-and-desk-input.md) | low | in-progress | 4 | Gamepad, wheel and driver's desk input |
| [OPTS-051](../../../planning/issues/tasks/OPTS-051-community-content-sharing.md) | low | backlog | 4 | Sharing and distribution of community content |
| [OPTS-053](../../../planning/issues/tasks/OPTS-053-stop-dependent-fares.md) | low | in-progress | 4 | Fare computation and stop-dependent prices |
| [OPTS-054](../../../planning/issues/tasks/OPTS-054-roaming-emergency-services.md) | low | backlog | 3 | Roaming emergency and service vehicles depend on the map's global.cfg |
| [OPTS-055](../../../planning/issues/bugs/OPTS-055-menu-alignment.md) | low | in-progress | 1 | Key chips of different width push the Help table's descriptions out of line |
| [OPTS-056](../../../planning/issues/bugs/OPTS-056-reset-label-contrast.md) | low | in-progress | 2 | The Reset label is nearly invisible on the light theme |
| [OPTS-058](../../../planning/issues/bugs/OPTS-058-man-en92-roof-transparent.md) | low | in-progress | 1 | MAN EN92 bus roof is partially transparent |
| [OPTS-070](../../../planning/issues/tasks/OPTS-070-tile-streaming-async-jobs.md) | low | in-progress | 3 | Tile streaming has no async chunk jobs and no opts-bevy module |
| [OPTS-072](../../../planning/issues/tasks/OPTS-072-ai-traffic-control-and-calibration.md) | low | in-progress | 4 | AI traffic control methods, splines, legacy AI lists and calibration |
| [OPTS-076](../../../planning/issues/tasks/OPTS-076-pedestrians-crossings-holidays-lod.md) | low | in-progress | 4 | Pedestrians: crossings and signals, holidays, separation and LOD |
| [OPTS-077](../../../planning/issues/tasks/OPTS-077-cash-desk-and-boarding-gaps.md) | low | in-progress | 3 | Passengers: the cash desk and open boarding items |
| [OPTS-078](../../../planning/issues/tasks/OPTS-078-ai-scripts-near-the-player.md) | low | in-progress | 3 | AI scripts near the player: unscheduled AI, the pedal path, and the kinematic model |
| [OPTS-090](../../../planning/issues/epics/OPTS-090-epic-split-opts-light-quality.md) | low | in-progress | 3 | Epic: split opts-light-quality into smaller crates |
| [OPTS-092](../../../planning/issues/epics/OPTS-092-epic-split-opts-spatial-zones.md) | low | in-progress | 2 | Epic: split opts-spatial-zones into smaller crates |
| [OPTS-096](../../../planning/issues/epics/OPTS-096-epic-opts-debugger-toolkit.md) | low | in-progress | 3 | Epic: opts-debugger, a development toolkit crate |
| [OPTS-101](../../../planning/issues/tasks/OPTS-101-dangling-bump-map-and-scenery-texture-references.md) | low | in-progress | 3 | Explain the dangling bump-map and scenery texture references |
| [OPTS-103](../../../planning/issues/tasks/OPTS-103-spec-metadata-opts-core-drift.md) | low | in-progress | 3 | Correct the parser metadata of the format specs |
| [OPTS-104](../../../planning/issues/tasks/OPTS-104-spec-only-file-types-decision.md) | low | in-progress | 3 | Decide the status of the spec-only file types (.rdy, .rra, .ocu, .amf, .oop, .olf) |
| [OPTS-105](../../../planning/issues/tasks/OPTS-105-map-tile-existence-recount.md) | low | in-progress | 2 | Re-count the map tiles that exist and fix the spec figure |
| [OPTS-107](../../../planning/issues/tasks/OPTS-107-inventory-count-reconciliation.md) | low | in-progress | 3 | Reconcile the install counts used by the specs |
| [OPTS-108](../../../planning/issues/tasks/OPTS-108-knowledge-hub-validation-check.md) | low | in-progress | 3 | Build the knowledge hub validation check and make the counts re-runnable |
| [OPTS-109](../../../planning/issues/epics/OPTS-109-epic-omsi-reader-foundation.md) | low | in-progress | 3 | Epic: an OMSI reader foundation (file lookup and reading, text and binary branches) |
| [OPTS-110](../../../planning/issues/tasks/OPTS-110-reader-rdy.md) | low | in-progress | 3 | Reader for `.rdy` files |
| [OPTS-111](../../../planning/issues/tasks/OPTS-111-reader-rra.md) | low | in-progress | 2 | Reader for `.rra` files |
| [OPTS-112](../../../planning/issues/tasks/OPTS-112-reader-ocu.md) | low | in-progress | 2 | Reader for `.ocu` files |
| [OPTS-113](../../../planning/issues/tasks/OPTS-113-reader-amf.md) | low | in-progress | 2 | Reader for `.amf` files |
| [OPTS-114](../../../planning/issues/tasks/OPTS-114-reader-oop.md) | low | in-progress | 2 | Reader for `.oop` files |
| [OPTS-115](../../../planning/issues/tasks/OPTS-115-reader-olf.md) | low | in-progress | 2 | Reader for `.olf` files |
| [OPTS-116](../../../planning/issues/tasks/OPTS-116-reader-html.md) | low | in-progress | 2 | Reader for `.html` files |
| [OPTS-117](../../../planning/issues/tasks/OPTS-117-reader-kyb.md) | low | in-progress | 2 | Reader for `.kyb` files |
| [OPTS-118](../../../planning/issues/tasks/OPTS-118-reader-off.md) | low | in-progress | 1 | Reader for `.off` files |
| [OPTS-119](../../../planning/issues/tasks/OPTS-119-reader-xsli.md) | low | in-progress | 2 | Reader for `.xsli` files |
| [OPTS-120](../../../planning/issues/tasks/OPTS-120-reader-itx.md) | low | in-progress | 2 | Reader for `.itx` files |
| [OPTS-121](../../../planning/issues/tasks/OPTS-121-reader-ipr.md) | low | in-progress | 1 | Reader for `.ipr` files |
| [OPTS-122](../../../planning/issues/tasks/OPTS-122-reader-kennz.md) | low | in-progress | 2 | Reader for `.kennz` files |
| [OPTS-123](../../../planning/issues/tasks/OPTS-123-reader-sichtbar.md) | low | in-progress | 1 | Reader for `.sichtbar` files |
| [OPTS-124](../../../planning/issues/tasks/OPTS-124-reader-dat.md) | low | in-progress | 2 | Reader for `.dat` files |
| [OPTS-130](../../../planning/issues/bugs/OPTS-130-texchange-masters-not-resolved.md) | low | in-progress | 2 | Texchange masters (`[newtexchangemaster]`) were not resolved, so their swaps fell back to the material colour |
| [OPTS-132](../../../planning/issues/tasks/OPTS-132-glass-ao-extension.md) | low | in-progress | 2 | Glass material extension and routing |
| [OPTS-133](../../../planning/issues/tasks/OPTS-133-glass-ao-classification.md) | low | backlog | 1 | Pure mapping and classification of the AO override |
| [OPTS-134](../../../planning/issues/tasks/OPTS-134-glass-ao-interplay.md) | low | backlog | 1 | Interplay with the ambient occlusion setting |
| [OPTS-135](../../../planning/issues/tasks/OPTS-135-glass-ao-visual-check.md) | low | in-progress | 2 | Visual check of glass with ambient occlusion |
| [OPTS-137](../../../planning/issues/tasks/OPTS-137-glass-copy-pool.md) | low | in-progress | 2 | Pool the glass copies per base material |
| [OPTS-138](../../../planning/issues/tasks/OPTS-138-glass-coverage-traffic.md) | low | in-progress | 2 | Glass copies on traffic vehicles |
| [OPTS-140](../../../planning/issues/tasks/OPTS-140-glass-coverage-scenery.md) | low | in-progress | 2 | Glass copies on scenery and tile vehicle models, and the visual checks |
| [OPTS-144](../../../planning/issues/tasks/OPTS-144-scenery-light-map-glass.md) | low | in-progress | 2 | Scenery light maps on glass parts: check the exclusion |
| [OPTS-149](../../../planning/issues/bugs/OPTS-149-weather-rain-and-snow-flakes-in-the-cab.md) | low | in-progress | 3 | Rain shows inside the bus, the snow setting seems to do nothing, and falling snow reads as rain |
| [OPTS-150](../../../planning/issues/bugs/OPTS-150-exhaust-puffs-are-plain-spheres.md) | low | in-progress | 4 | Exhaust puffs are plain grey spheres, not smoke |
| [OPTS-271](../../../planning/issues/tasks/OPTS-271-rights-on-pictures-designs-and-names.md) | low | backlog | 2 | Research: rights on pictures, designs and names |
| [OPTS-272](../../../planning/issues/tasks/OPTS-272-rebuilding-vehicles-from-pictures-and-the-first-slice.md) | low | backlog | 2 | Strategy: rebuilding vehicles from pictures, and the first slice |
| [OPTS-306](../../../planning/issues/bugs/OPTS-306-default-bus-camera-is-too-close-the-trailer-is-not-fully-visible.md) | low | backlog | 1 | Default bus camera is too close: the trailer is not fully visible |
| [OPTS-312](../../../planning/issues/bugs/OPTS-312-w-cannot-be-bound-in-the-tram-layout-although-the-page-says-it-is-free.md) | low | backlog | 1 | W cannot be bound in the tram layout, although the page says it is free |

## 7. Inconsistencies

Checks, run by `cmp.py`:

1. **PRIORITY-LIST.md vs frontmatter.** 221 rows, 221 open tickets, no missing or extra IDs, no duplicates. Status, priority and type match on every row. The table order matches the rule in section 3 (checked).
2. **Blocker mismatch, OPTS-223.** The table column `Blocked by` shows `-`, but [OPTS-223](../../../planning/issues/tasks/OPTS-223-engine-boundary-read-snapshot-manifest-command-buffer-applied-after-th.md) has `blocked_by: [OPTS-222]`, and OPTS-222 is `done`. Either the frontmatter is stale or the generator drops a done blocker. Fix one of them.
3. **Severity vocabulary.** `severity: null` (187 files) appears as `-` in the table. Not a defect, but the two files use different empty markers.
4. **BOARD.md coverage.** 37 open tickets have no `ISS-` reference anywhere in [BOARD.md](../../../planning/BOARD.md). The board references 270 distinct tickets in total. Tickets missing from the board:

   OPTS-058, OPTS-060, OPTS-061, OPTS-062, OPTS-063, OPTS-064, OPTS-065, OPTS-066, OPTS-067, OPTS-068, OPTS-073, OPTS-076, OPTS-077, OPTS-078, OPTS-081, OPTS-083, OPTS-085, OPTS-090, OPTS-092, OPTS-094, OPTS-096, OPTS-104, OPTS-141, OPTS-142, OPTS-144, OPTS-165, OPTS-168, OPTS-171, OPTS-179, OPTS-181, OPTS-185, OPTS-209, OPTS-211, OPTS-212, OPTS-213, OPTS-227, OPTS-312.

5. **BOARD checkboxes vs frontmatter (heuristic).** The script takes the first `ISS-` on each `- [ ]`, `- [~]` or `- [x]` line and compares the box with the status. 17 lines disagree. Some are false positives, because the first ID on the line is not the item the line describes. Check by hand:
   - OPTS-196: box `[x]`, frontmatter `in-progress`. Line starts: `- [x] 🟡 **M-0159 Passenger greetings and voices** (GAP-16) — started 2026-12-01 …`
   - OPTS-016: box `[~]`, frontmatter `done`. Line starts: `- [~] 🟡 **Wetness and snow on vehicles and scenery: texture flags, wetness ramp,…`
   - OPTS-014: box `[~]`, frontmatter `done`. Line starts: `- [~] 🟡 **Fuel and battery state: model, setting, save section, RPC, HUD gauge, …`
   - OPTS-052: box `[ ]`, frontmatter `done`. Line starts: `- [ ] 🟠 **Vehicle overrides and visual editor (Phase 14)** (M-0135 design, M-013…`
   - OPTS-018: box `[~]`, frontmatter `done`. Line starts: `- [~] 🟡 **Overlay, indicators, bloom and CLI: tests and docs** (OPTS-018…`
   - OPTS-226: box `[ ]`, frontmatter `in-progress`. Line starts: `- [ ] 🟠 **`opts-visual_script_editor` — visual editor for vehicle script sets** …`
   - OPTS-049: box `[ ]`, frontmatter `in-progress`. Line starts: `- [ ] 🟡 **Gamepad and wheel rebinding** (M-0035, code) — keyboard rebinding exis…`
   - OPTS-071: box `[ ]`, frontmatter `in-progress`. Line starts: `- [ ] 🟡 **Reproduce and fix floating crossing/object on Rheinhausen** (M-0025, c…`
   - OPTS-188: box `[~]`, frontmatter `done`. Line starts: `- [~] 🟠 **Determinism rules for order and float paths (M-0184)** — phase 20, pro…`
   - OPTS-183: box `[~]`, frontmatter `done`. Line starts: `- [~] 🟡 **Static merging and instancing (M-0189)** — phase 20; the setting `grap…`
   - OPTS-241: box `[~]`, frontmatter `backlog`. Line starts: `- [~] 🟡 **Index sidecar for zero-parse record views of OMSI text files (research…`
   - OPTS-242: box `[~]`, frontmatter `backlog`. Line starts: `- [~] 🟡 **Spawn batches for tile objects (research) (M-0189)** — phase 20, propo…`
   - OPTS-239: box `[~]`, frontmatter `backlog`. Line starts: `- [~] 🟡 **Static CSR collision grid and per-class traffic grids (research) (M-01…`
   - OPTS-167: box `[x]`, frontmatter `backlog`. Line starts: `- [x] 🟡 **Follow-up of OPTS-167…`
   - OPTS-048: box `[ ]`, frontmatter `in-progress`. Line starts: `- [ ] 🟢 **RG-07 Scenarios, challenges and scoring** — minor · owner decision 202…`
   - OPTS-197: box `[x]`, frontmatter `in-progress`. Line starts: `- [x] 🔴 **Mesh fidelity: parked cars, BRT Citaro, buildings (flipped/misaligned)…`

Files read: `docs/planning/PRIORITY-LIST.md`, `docs/planning/BOARD.md`, `docs/planning/issues/**/*.md` (305 files). Scratch scripts and output are under `/home/user/opts-scratch-logs/report/`. No code was changed and nothing was built.
