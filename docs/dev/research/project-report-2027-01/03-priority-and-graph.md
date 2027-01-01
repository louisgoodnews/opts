# Priority list and ticket graph

Status report, part 3 (topic: priority list and ticket graph). Snapshot: `origin/master` at `df9593de`, 2027-01-01 (UTC).
Source of truth: the frontmatter of the 305 files under [docs/planning/issues/](../../../planning/issues/). The generated [PRIORITY-LIST.md](../../../planning/PRIORITY-LIST.md) and [BOARD.md](../../../planning/BOARD.md) are checked against it in section 7.

## 1. Summary

- 305 issue files; 221 are open (status not `done` or `dropped`): 121 `in-progress`, 99 `backlog`, 1 `blocked`. 82 are done, 2 dropped.
- Open by priority: 11 critical, 63 high, 64 medium, 83 low. The 11 critical tickets are the frame-budget and mirror work (ISS-157 to ISS-186), ISS-290 (water textures) and the content epic ISS-291.
- The blocker graph is thin: 23 open-to-open edges touching 19 blocked tickets, no cycles, longest chain 4 tickets (ISS-260 → ISS-261 → ISS-262 → ISS-321).
- 202 of 221 open tickets have no open blocker. The graph therefore does not explain the backlog; the limit is the owner-decision gate below.
- 122 open tickets carry a decision brief with at least one owner question (281 questions in total); most have 2 or 3. These are the real gate for the high and critical items.
- The split epics (ISS-061 to ISS-068, ISS-084, ISS-085, ISS-126, ISS-127) are high and in progress, and each has 1 to 4 owner questions.
- The priority table matches the frontmatter for all 221 open tickets (status, priority, type). One blocker differs (ISS-223).
- 37 open tickets have no reference anywhere in BOARD.md, against the rule that each open ticket has a board line.
- 17 board checkboxes need a hand check; the script reads the first ID on each line, which is not always the item the line is about.
- Ready-now is computed from blockers only, so 121 in-progress tickets count as ready. That means unblocked, not unclaimed.

## 2. Counts

Method: `graph.py` (run with `python3 -I`) parses the frontmatter of every `*.md` under `docs/planning/issues/` (text between the first two `---` lines, one `key: value` per line; `blocked_by` read as a list of `ISS-nnn` tokens). Open = status not `done` or `dropped`. Tallies are `collections.Counter` over all files and over the open subset.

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
| 1 | [ISS-157](../../../planning/issues/tasks/ISS-157-perf-tile-spawn-spikes.md) | Tile subtree spawn causes 40 to 80 ms frames: spread spawning with an entity budget | in-progress | - |
| 2 | [ISS-158](../../../planning/issues/tasks/ISS-158-perf-mirror-cost.md) | Two mirror cameras cost about 9 ms of a 17 ms frame on Spandau | in-progress | - |
| 3 | [ISS-160](../../../planning/issues/tasks/ISS-160-perf-tile-coordinator-quadratic.md) | Tile-parse coordinator: `is_known` scans the queue on every request; in-flight limit is fixed at 2 | in-progress | - |
| 4 | [ISS-165](../../../planning/issues/tasks/ISS-165-perf-n1-frame-work-budget-ledger.md) | N1: frame work-budget ledger across systems | backlog | - |
| 5 | [ISS-177](../../../planning/issues/tasks/ISS-177-perf-c4-opts-frame-ledger.md) | C4: new crate `opts-frame-ledger` (L2) or extension of `opts-stream-budget` | backlog | - |
| 6 | [ISS-180](../../../planning/issues/tasks/ISS-180-perf-q1-mirror-ladder.md) | Owner decision Q1: approve a mirror-refresh change on the ladder? | in-progress | - |
| 7 | [ISS-181](../../../planning/issues/tasks/ISS-181-perf-q2-frame-ledger-delay.md) | Owner decision Q2: generalise the streaming budget into a frame ledger, and accept a visible spawn delay? | backlog | - |
| 8 | [ISS-185](../../../planning/issues/tasks/ISS-185-perf-q6-frame-target.md) | Owner decision Q6: frame target for 60 fps versus 30 fps on the lower settings | backlog | - |
| 9 | [ISS-186](../../../planning/issues/tasks/ISS-186-perf-q7-cold-maps.md) | Owner decision Q7: measure the two other reference maps cold before any load-time decision? | backlog | - |
| 10 | [ISS-290](../../../planning/issues/tasks/ISS-290-water-per-map-water-textures-and-the-water-marker-rule.md) | Water: per-map water textures and the [water] marker rule | in-progress | - |
| 11 | [ISS-291](../../../planning/issues/epics/ISS-291-content-fidelity-pass-pedestrians-parked-and-driving-cars-hamburg-wupp.md) | Content fidelity pass: pedestrians, parked and driving cars, Hamburg, Wuppertal stations and T-crossings | in-progress | - |
| 12 | [ISS-012](../../../planning/issues/bugs/ISS-012-tunnel-zones-empty-splines.md) | Tunnel and spatial-zone detection never runs in play | in-progress | - |
| 13 | [ISS-036](../../../planning/issues/bugs/ISS-036-free-drive-boarding.md) | Free drive boards no passenger | in-progress | - |
| 14 | [ISS-047](../../../planning/issues/gaps/ISS-047-career-and-progression.md) | Career and progression are promised but not planned | backlog | - |
| 15 | [ISS-060](../../../planning/issues/bugs/ISS-060-falkensee-barriers-orientation.md) | Barriers at Falkensee Bahnhof are turned wrongly | in-progress | - |
| 16 | [ISS-061](../../../planning/issues/tasks/ISS-061-split-opts-bevy.md) | Split opts-bevy to make room under its line budget | in-progress | - |
| 17 | [ISS-062](../../../planning/issues/tasks/ISS-062-split-opts-game.md) | Split opts-game to make room under its line budget | in-progress | - |
| 18 | [ISS-063](../../../planning/issues/tasks/ISS-063-bevy-dependency-rule.md) | The crate-graph rule that only three crates may depend on Bevy | in-progress | - |
| 19 | [ISS-064](../../../planning/issues/epics/ISS-064-epic-split-opts-game.md) | Epic: split opts-game into smaller crates | in-progress | - |
| 20 | [ISS-065](../../../planning/issues/epics/ISS-065-epic-split-opts-bevy.md) | Epic: split opts-bevy into smaller crates | in-progress | - |
| 21 | [ISS-066](../../../planning/issues/epics/ISS-066-epic-split-opts-sim.md) | Epic: split opts-sim into smaller crates | in-progress | - |
| 22 | [ISS-067](../../../planning/issues/epics/ISS-067-epic-split-omsi-world.md) | Epic: split opts-game's omsi_world into smaller crates | in-progress | - |
| 23 | [ISS-068](../../../planning/issues/epics/ISS-068-epic-split-shell-and-pause.md) | Epic: split opts-game's shell and pause functions into smaller crates | in-progress | - |
| 24 | [ISS-071](../../../planning/issues/bugs/ISS-071-terrain-height-service-and-water.md) | One height service, normal stitching, water waves and the Rheinhausen floating object | in-progress | - |
| 25 | [ISS-074](../../../planning/issues/bugs/ISS-074-vehicle-controls-and-dashboard-open-items.md) | Vehicle controls, start procedures and dashboard displays: open items | in-progress | - |

## 4. Blocker chains

Edges are the `blocked_by` entries whose blocker is also open. Done and dropped blockers are not edges.

- Open-to-open edges: 23. Blocked tickets: 19. Cycles: none.
- Longest chain: 4 tickets, ISS-260 → ISS-261 → ISS-262 → ISS-321 (ISS-321 also waits on ISS-323).
- Roots with several dependents: ISS-318 (→ ISS-314, 315, 316, 317), ISS-326 (→ ISS-327, 329, 330), ISS-331 (→ ISS-328, 330), ISS-223 (→ ISS-224, 227), ISS-240 (→ ISS-169, 241).
- ISS-210 is `blocked` and waits on ISS-208 (in progress). ISS-169 (N5 index sidecar, high) waits on ISS-240, an owner decision on how allocations are counted.

| Blocker | Blocked ticket | Status (blocker → blocked) |
|---|---|---|
| ISS-208 | ISS-210 | in-progress → blocked |
| ISS-223 | ISS-224 | backlog → backlog |
| ISS-223 | ISS-227 | backlog → backlog |
| ISS-226 | ISS-227 | in-progress → backlog |
| ISS-240 | ISS-169 | backlog → backlog |
| ISS-240 | ISS-241 | backlog → backlog |
| ISS-260 | ISS-261 | in-progress → backlog |
| ISS-260 | ISS-320 | in-progress → backlog |
| ISS-261 | ISS-262 | backlog → backlog |
| ISS-262 | ISS-263 | backlog → backlog |
| ISS-262 | ISS-321 | backlog → backlog |
| ISS-270 | ISS-272 | backlog → backlog |
| ISS-271 | ISS-272 | backlog → backlog |
| ISS-318 | ISS-314 | backlog → backlog |
| ISS-318 | ISS-315 | backlog → backlog |
| ISS-318 | ISS-316 | backlog → backlog |
| ISS-318 | ISS-317 | backlog → backlog |
| ISS-323 | ISS-321 | backlog → backlog |
| ISS-326 | ISS-327 | backlog → backlog |
| ISS-326 | ISS-329 | backlog → backlog |
| ISS-326 | ISS-330 | backlog → backlog |
| ISS-331 | ISS-328 | backlog → backlog |
| ISS-331 | ISS-330 | backlog → backlog |

Blockers that are done or dropped, so not edges: ISS-222.

## 5. Ready now

Ready = open and no open blocker: **202 of 221** (in-progress 121, backlog 81). ISS-210 is not ready (blocked by ISS-208). Ready does not mean free to start: in-progress tickets are already claimed.

Backlog tickets with no open blocker, in priority order:

ISS-165 (critical), ISS-177 (critical), ISS-181 (critical), ISS-185 (critical), ISS-186 (critical), ISS-047 (high), ISS-159 (high), ISS-161 (high), ISS-168 (high), ISS-170 (high), ISS-171 (high), ISS-174 (high), ISS-176 (high), ISS-178 (high), ISS-184 (high), ISS-240 (high), ISS-242 (high), ISS-276 (high), ISS-279 (high), ISS-280 (high), ISS-281 (high), ISS-288 (high), ISS-292 (high), ISS-294 (high), ISS-300 (high), ISS-301 (high), ISS-302 (high), ISS-303 (high), ISS-322 (high), ISS-326 (high), ISS-143 (medium), ISS-145 (medium), ISS-163 (medium), ISS-167 (medium), ISS-172 (medium), ISS-173 (medium), ISS-175 (medium), ISS-179 (medium), ISS-223 (medium), ISS-238 (medium), ISS-239 (medium), ISS-253 (medium), ISS-282 (medium), ISS-283 (medium), ISS-284 (medium), ISS-287 (medium), ISS-289 (medium), ISS-295 (medium), ISS-304 (medium), ISS-305 (medium), ISS-311 (medium), ISS-318 (medium), ISS-323 (medium), ISS-331 (medium), ISS-043 (low), ISS-046 (low), ISS-050 (low), ISS-051 (low), ISS-054 (low), ISS-081 (low), ISS-133 (low), ISS-134 (low), ISS-211 (low), ISS-212 (low), ISS-213 (low), ISS-214 (low), ISS-264 (low), ISS-265 (low), ISS-266 (low), ISS-267 (low), ISS-268 (low), ISS-269 (low), ISS-270 (low), ISS-271 (low), ISS-286 (low), ISS-306 (low), ISS-307 (low), ISS-308 (low), ISS-309 (low), ISS-310 (low), ISS-312 (low)

In-progress tickets with no open blocker, in priority order:

ISS-157, ISS-158, ISS-160, ISS-180, ISS-290, ISS-291, ISS-012, ISS-036, ISS-060, ISS-061, ISS-062, ISS-063, ISS-064, ISS-065, ISS-066, ISS-067, ISS-068, ISS-071, ISS-074, ISS-075, ISS-083, ISS-084, ISS-085, ISS-094, ISS-095, ISS-098, ISS-099, ISS-100, ISS-102, ISS-126, ISS-127, ISS-136, ISS-141, ISS-162, ISS-164, ISS-189, ISS-191, ISS-232, ISS-235, ISS-293, ISS-299, ISS-313, ISS-128, ISS-142, ISS-146, ISS-148, ISS-151, ISS-153, ISS-197, ISS-200, ISS-215, ISS-226, ISS-251, ISS-252, ISS-255, ISS-256, ISS-257, ISS-258, ISS-260, ISS-273, ISS-274, ISS-275, ISS-277, ISS-278, ISS-285, ISS-296, ISS-297, ISS-298, ISS-027, ISS-042, ISS-048, ISS-049, ISS-053, ISS-055, ISS-056, ISS-058, ISS-070, ISS-072, ISS-073, ISS-076, ISS-077, ISS-078, ISS-082, ISS-090, ISS-092, ISS-096, ISS-101, ISS-103, ISS-104, ISS-105, ISS-107, ISS-108, ISS-109, ISS-110, ISS-111, ISS-112, ISS-113, ISS-114, ISS-115, ISS-116, ISS-117, ISS-118, ISS-119, ISS-120, ISS-121, ISS-122, ISS-123, ISS-124, ISS-130, ISS-132, ISS-135, ISS-137, ISS-138, ISS-140, ISS-144, ISS-149, ISS-150, ISS-195, ISS-196, ISS-208, ISS-209

## 6. Owner-decision list

A ticket is listed when its file has a `## Decision brief` section with at least one question. The count is the number on the line `Number of open questions: N.`; when that line is missing, the number of `### Q<n>` headings is used.

- 221 open tickets: 122 with a brief and at least one question (281 questions), 84 with a brief and zero questions, 15 with no brief.
- All 206 decision briefs in the repository are on open tickets. None sits on a done or dropped ticket.
- Questions per listed ticket: 1 question(s): 24, 2 question(s): 51, 3 question(s): 35, 4 question(s): 10, 5 question(s): 2.

| ID | Priority | Status | Questions | Title |
|---|---|---|---:|---|
| [ISS-157](../../../planning/issues/tasks/ISS-157-perf-tile-spawn-spikes.md) | critical | in-progress | 2 | Tile subtree spawn causes 40 to 80 ms frames: spread spawning with an entity budget |
| [ISS-158](../../../planning/issues/tasks/ISS-158-perf-mirror-cost.md) | critical | in-progress | 2 | Two mirror cameras cost about 9 ms of a 17 ms frame on Spandau |
| [ISS-160](../../../planning/issues/tasks/ISS-160-perf-tile-coordinator-quadratic.md) | critical | in-progress | 2 | Tile-parse coordinator: `is_known` scans the queue on every request; in-flight limit is fixed at 2 |
| [ISS-012](../../../planning/issues/bugs/ISS-012-tunnel-zones-empty-splines.md) | high | in-progress | 3 | Tunnel and spatial-zone detection never runs in play |
| [ISS-036](../../../planning/issues/bugs/ISS-036-free-drive-boarding.md) | high | in-progress | 1 | Free drive boards no passenger |
| [ISS-060](../../../planning/issues/bugs/ISS-060-falkensee-barriers-orientation.md) | high | in-progress | 1 | Barriers at Falkensee Bahnhof are turned wrongly |
| [ISS-061](../../../planning/issues/tasks/ISS-061-split-opts-bevy.md) | high | in-progress | 3 | Split opts-bevy to make room under its line budget |
| [ISS-062](../../../planning/issues/tasks/ISS-062-split-opts-game.md) | high | in-progress | 3 | Split opts-game to make room under its line budget |
| [ISS-063](../../../planning/issues/tasks/ISS-063-bevy-dependency-rule.md) | high | in-progress | 3 | The crate-graph rule that only three crates may depend on Bevy |
| [ISS-064](../../../planning/issues/epics/ISS-064-epic-split-opts-game.md) | high | in-progress | 3 | Epic: split opts-game into smaller crates |
| [ISS-065](../../../planning/issues/epics/ISS-065-epic-split-opts-bevy.md) | high | in-progress | 3 | Epic: split opts-bevy into smaller crates |
| [ISS-066](../../../planning/issues/epics/ISS-066-epic-split-opts-sim.md) | high | in-progress | 2 | Epic: split opts-sim into smaller crates |
| [ISS-067](../../../planning/issues/epics/ISS-067-epic-split-omsi-world.md) | high | in-progress | 2 | Epic: split opts-game's omsi_world into smaller crates |
| [ISS-068](../../../planning/issues/epics/ISS-068-epic-split-shell-and-pause.md) | high | in-progress | 1 | Epic: split opts-game's shell and pause functions into smaller crates |
| [ISS-071](../../../planning/issues/bugs/ISS-071-terrain-height-service-and-water.md) | high | in-progress | 3 | One height service, normal stitching, water waves and the Rheinhausen floating object |
| [ISS-074](../../../planning/issues/bugs/ISS-074-vehicle-controls-and-dashboard-open-items.md) | high | in-progress | 2 | Vehicle controls, start procedures and dashboard displays: open items |
| [ISS-075](../../../planning/issues/bugs/ISS-075-trailer-front-seam-and-couple-front.md) | high | in-progress | 3 | Trailer-front seam (pitch and roll) and the trailers the data does not yet support |
| [ISS-083](../../../planning/issues/tasks/ISS-083-audit-against-coding-rules.md) | high | in-progress | 4 | Audit the codebase against the coding rules |
| [ISS-084](../../../planning/issues/epics/ISS-084-epic-split-opts-game-state.md) | high | in-progress | 3 | Epic: split opts-game-state into smaller crates |
| [ISS-085](../../../planning/issues/epics/ISS-085-epic-split-opts-traffic.md) | high | in-progress | 3 | Epic: split opts-traffic into smaller crates |
| [ISS-094](../../../planning/issues/tasks/ISS-094-move-in-source-tests-to-tests-dirs.md) | high | in-progress | 3 | Move the tests out of src/ into their own tests/ directories |
| [ISS-095](../../../planning/issues/tasks/ISS-095-opts-bevy-dependency-cycle.md) | high | in-progress | 2 | The opts-bevy dependency cycle blocks Bevy routing for crate splits |
| [ISS-098](../../../planning/issues/tasks/ISS-098-evidence-legend-and-mutation-test-statements.md) | high | in-progress | 5 | Reconcile the evidence legend and the \"no mutation tests\" statements |
| [ISS-099](../../../planning/issues/tasks/ISS-099-model-cfg-mesh-base-rule.md) | high | in-progress | 3 | Settle the base folder of `[mesh]` in model.cfg |
| [ISS-100](../../../planning/issues/tasks/ISS-100-texture-fallback-chain.md) | high | in-progress | 4 | Settle the texture fallback chain against the spec and the code |
| [ISS-102](../../../planning/issues/tasks/ISS-102-prt-hole-dsc-mp3-reader-trace.md) | high | in-progress | 3 | Trace the readers of .prt, .hole, .dsc and .mp3 |
| [ISS-126](../../../planning/issues/epics/ISS-126-epic-decouple-ground-height-and-state-crates.md) | high | in-progress | 4 | Epic: decouple the five crates from Bevy through the opts-bevy facade |
| [ISS-127](../../../planning/issues/epics/ISS-127-epic-direct-bevy-dependencies.md) | high | in-progress | 4 | Epic: direct Bevy dependencies outside the exempt crates (rule 4) |
| [ISS-136](../../../planning/issues/bugs/ISS-136-glass-brightens-with-ao.md) | high | in-progress | 2 | Window glass brightens and speckles with screen-space ambient occlusion on |
| [ISS-141](../../../planning/issues/tasks/ISS-141-glass-visual-traffic.md) | high | in-progress | 3 | Visual check: AI traffic vehicles with and without AO |
| [ISS-159](../../../planning/issues/tasks/ISS-159-perf-static-merging.md) | high | backlog | 2 | Static merging (instancing layer c) is researched but not productised |
| [ISS-235](../../../planning/issues/tasks/ISS-235-gate-commit-tier.md) | high | in-progress | 2 | Gate: commit tier without tests, run before each commit |
| [ISS-240](../../../planning/issues/tasks/ISS-240-owner-decision-unsafe-counting-allocator.md) | high | backlog | 1 | owner decision: how allocation counts are taken in benches and tests |
| [ISS-242](../../../planning/issues/tasks/ISS-242-perf-spawn-batch-measurement.md) | high | backlog | 2 | measure the apply cost of tile spawns before any spawn batch |
| [ISS-276](../../../planning/issues/bugs/ISS-276-ahlheim-v5-eichenhoehe-bf-curbs-below-the-ground-one-slab-over-the-roa.md) | high | backlog | 2 | Ahlheim V5 Eichenhöhe Bf: curbs below the ground; one slab over the road |
| [ISS-279](../../../planning/issues/bugs/ISS-279-bus-stop-sign-fonts-are-too-small-any-stop-of-ahlheim-v5.md) | high | backlog | 1 | Bus-stop sign fonts are too small (any stop of Ahlheim V5) |
| [ISS-280](../../../planning/issues/bugs/ISS-280-ahlheim-v5-eichenhoehe-bf-platforms-below-the-asphalt-plane.md) | high | backlog | 1 | Ahlheim V5 Eichenhöhe Bf: platforms below the asphalt plane |
| [ISS-299](../../../planning/issues/bugs/ISS-299-matl-alpha-0-must-ignore-texture-alpha-f-geom-partial-f-render-empty.md) | high | in-progress | 1 | [matl_alpha] 0 must ignore texture alpha (F-GEOM-PARTIAL, F-RENDER-EMPTY) |
| [ISS-300](../../../planning/issues/bugs/ISS-300-f-text-not-shown-408-text-textures-fed-by-named-string-variables.md) | high | backlog | 2 | F-TEXT-NOT-SHOWN (408): text textures fed by named string variables |
| [ISS-301](../../../planning/issues/bugs/ISS-301-f-geom-outside-and-f-xform-scale-104-harness-false-verdicts.md) | high | backlog | 1 | F-GEOM-OUTSIDE and F-XFORM-SCALE (104): harness false verdicts |
| [ISS-142](../../../planning/issues/tasks/ISS-142-glass-visual-trains.md) | medium | in-progress | 2 | Visual check: train windows from a platform, with and without AO |
| [ISS-143](../../../planning/issues/tasks/ISS-143-glass-visual-scenery.md) | medium | backlog | 2 | Visual check: scenery facade with glass windows at street level, with and without AO |
| [ISS-145](../../../planning/issues/epics/ISS-145-epic-editor-procedural-builder-and-asset-library.md) | medium | backlog | 5 | Epic: editor builder tool for procedural generation, and an asset library |
| [ISS-146](../../../planning/issues/bugs/ISS-146-settings-pane-does-not-scroll.md) | medium | in-progress | 1 | The in-game Settings pane does not scroll |
| [ISS-148](../../../planning/issues/bugs/ISS-148-snow-cover-flickers-with-camera-distance.md) | medium | in-progress | 1 | Snow on splines, roads and trees appears and disappears with the camera distance |
| [ISS-151](../../../planning/issues/bugs/ISS-151-bus-creeps-in-neutral-and-on-flat-ground.md) | medium | in-progress | 3 | The MAN SD200 creeps from rest in neutral and in drive with the pedal released |
| [ISS-153](../../../planning/issues/bugs/ISS-153-rail-trains-on-normal-tracks.md) | medium | in-progress | 3 | Rail vehicles drive on the normal railroads, not on their own track |
| [ISS-200](../../../planning/issues/epics/ISS-200-blender-agent-toolkit-epic.md) | medium | in-progress | 2 | Epic: Blender agent toolkit for OPTS content |
| [ISS-215](../../../planning/issues/epics/ISS-215-epic-opts-scripting-language-and-built-in-editor.md) | medium | in-progress | 2 | Epic: OPTS scripting language and built-in editor |
| [ISS-226](../../../planning/issues/tasks/ISS-226-editor-mvp-l2-editing-buffer-and-opts-gui-view-with-the-eight-features.md) | medium | in-progress | 3 | Editor MVP: L2 editing buffer and opts-gui view with the eight features of strategy section 3 |
| [ISS-238](../../../planning/issues/tasks/ISS-238-perf-lane-sample-cache-and-obstacle-pass.md) | medium | backlog | 2 | cache lane sample lists and measure the obstacle pass |
| [ISS-239](../../../planning/issues/tasks/ISS-239-perf-collision-grid-csr-bench.md) | medium | backlog | 2 | CSR collision grid bench against the HashMap grid |
| [ISS-241](../../../planning/issues/tasks/ISS-241-perf-tile-scan-allocation-count.md) | medium | backlog | 2 | allocation count and timing of the OMSI tile scanner |
| [ISS-251](../../../planning/issues/tasks/ISS-251-board-cards-without-issue-file.md) | medium | in-progress | 2 | Board cards without an issue file, and when BOARD.md becomes generated |
| [ISS-253](../../../planning/issues/tasks/ISS-253-research-one-definition-of-the-language.md) | medium | backlog | 3 | Research: one definition of the content language for both compilers |
| [ISS-255](../../../planning/issues/tasks/ISS-255-anima-specification-part-1-types-and-objects.md) | medium | in-progress | 3 | Anima specification, part 1: types and objects |
| [ISS-256](../../../planning/issues/tasks/ISS-256-anima-specification-part-2-instances.md) | medium | in-progress | 2 | Anima specification, part 2: instances |
| [ISS-257](../../../planning/issues/tasks/ISS-257-anima-specification-part-3-world.md) | medium | in-progress | 3 | Anima specification, part 3: world |
| [ISS-258](../../../planning/issues/tasks/ISS-258-anima-specification-part-4-time-and-rules.md) | medium | in-progress | 3 | Anima specification, part 4: time and rules |
| [ISS-273](../../../planning/issues/bugs/ISS-273-doors-3-and-4-do-not-open-with-shift-or-shift.md) | medium | in-progress | 2 | Doors 3 and 4 do not open with Shift+/ or Shift+* |
| [ISS-274](../../../planning/issues/bugs/ISS-274-wipers-cannot-be-switched-on-except-with-the-w-key.md) | medium | in-progress | 2 | Wipers cannot be switched on except with the W key |
| [ISS-275](../../../planning/issues/bugs/ISS-275-vehicle-list-long-names-are-cut-off.md) | medium | in-progress | 1 | Vehicle list: long names are cut off |
| [ISS-277](../../../planning/issues/tasks/ISS-277-audio-spec-volcurve-script-variables-and-omsi-s-3d-fall-off.md) | medium | in-progress | 2 | Audio spec: [volcurve] script variables and OMSI's [3d] fall-off |
| [ISS-282](../../../planning/issues/bugs/ISS-282-koeln-and-ahlheim-ground-decals-hatch-island-10-cm-above-the-asphalt.md) | medium | backlog | 1 | Köln and Ahlheim ground decals: hatch island 10 cm above the asphalt |
| [ISS-283](../../../planning/issues/bugs/ISS-283-bremen-borchsholt-street-texture.md) | medium | backlog | 1 | Bremen Borchsholt: street texture |
| [ISS-284](../../../planning/issues/bugs/ISS-284-berlin-westerwaldstrasse-floating-cars.md) | medium | backlog | 1 | Berlin Westerwaldstraße: floating cars |
| [ISS-304](../../../planning/issues/bugs/ISS-304-man-nlc-21-engine-sound-is-silent-inside-the-trailer.md) | medium | backlog | 2 | MAN NLC 21: engine sound is silent inside the trailer |
| [ISS-305](../../../planning/issues/bugs/ISS-305-ai-vehicle-sounds-are-all-the-same-and-too-loud-especially-inside-the.md) | medium | backlog | 2 | AI vehicle sounds are all the same and too loud, especially inside the bus |
| [ISS-311](../../../planning/issues/bugs/ISS-311-vehicle-assets-are-not-released-on-despawn.md) | medium | backlog | 1 | Vehicle assets are not released on despawn |
| [ISS-027](../../../planning/issues/tasks/ISS-027-m0124-evidence.md) | low | in-progress | 2 | M-0124 marked complete with an open item |
| [ISS-049](../../../planning/issues/tasks/ISS-049-gamepad-wheel-and-desk-input.md) | low | in-progress | 4 | Gamepad, wheel and driver's desk input |
| [ISS-051](../../../planning/issues/tasks/ISS-051-community-content-sharing.md) | low | backlog | 4 | Sharing and distribution of community content |
| [ISS-053](../../../planning/issues/tasks/ISS-053-stop-dependent-fares.md) | low | in-progress | 4 | Fare computation and stop-dependent prices |
| [ISS-054](../../../planning/issues/tasks/ISS-054-roaming-emergency-services.md) | low | backlog | 3 | Roaming emergency and service vehicles depend on the map's global.cfg |
| [ISS-055](../../../planning/issues/bugs/ISS-055-menu-alignment.md) | low | in-progress | 1 | Key chips of different width push the Help table's descriptions out of line |
| [ISS-056](../../../planning/issues/bugs/ISS-056-reset-label-contrast.md) | low | in-progress | 2 | The Reset label is nearly invisible on the light theme |
| [ISS-058](../../../planning/issues/bugs/ISS-058-man-en92-roof-transparent.md) | low | in-progress | 1 | MAN EN92 bus roof is partially transparent |
| [ISS-070](../../../planning/issues/tasks/ISS-070-tile-streaming-async-jobs.md) | low | in-progress | 3 | Tile streaming has no async chunk jobs and no opts-bevy module |
| [ISS-072](../../../planning/issues/tasks/ISS-072-ai-traffic-control-and-calibration.md) | low | in-progress | 4 | AI traffic control methods, splines, legacy AI lists and calibration |
| [ISS-076](../../../planning/issues/tasks/ISS-076-pedestrians-crossings-holidays-lod.md) | low | in-progress | 4 | Pedestrians: crossings and signals, holidays, separation and LOD |
| [ISS-077](../../../planning/issues/tasks/ISS-077-cash-desk-and-boarding-gaps.md) | low | in-progress | 3 | Passengers: the cash desk and open boarding items |
| [ISS-078](../../../planning/issues/tasks/ISS-078-ai-scripts-near-the-player.md) | low | in-progress | 3 | AI scripts near the player: unscheduled AI, the pedal path, and the kinematic model |
| [ISS-090](../../../planning/issues/epics/ISS-090-epic-split-opts-light-quality.md) | low | in-progress | 3 | Epic: split opts-light-quality into smaller crates |
| [ISS-092](../../../planning/issues/epics/ISS-092-epic-split-opts-spatial-zones.md) | low | in-progress | 2 | Epic: split opts-spatial-zones into smaller crates |
| [ISS-096](../../../planning/issues/epics/ISS-096-epic-opts-debugger-toolkit.md) | low | in-progress | 3 | Epic: opts-debugger, a development toolkit crate |
| [ISS-101](../../../planning/issues/tasks/ISS-101-dangling-bump-map-and-scenery-texture-references.md) | low | in-progress | 3 | Explain the dangling bump-map and scenery texture references |
| [ISS-103](../../../planning/issues/tasks/ISS-103-spec-metadata-opts-core-drift.md) | low | in-progress | 3 | Correct the parser metadata of the format specs |
| [ISS-104](../../../planning/issues/tasks/ISS-104-spec-only-file-types-decision.md) | low | in-progress | 3 | Decide the status of the spec-only file types (.rdy, .rra, .ocu, .amf, .oop, .olf) |
| [ISS-105](../../../planning/issues/tasks/ISS-105-map-tile-existence-recount.md) | low | in-progress | 2 | Re-count the map tiles that exist and fix the spec figure |
| [ISS-107](../../../planning/issues/tasks/ISS-107-inventory-count-reconciliation.md) | low | in-progress | 3 | Reconcile the install counts used by the specs |
| [ISS-108](../../../planning/issues/tasks/ISS-108-knowledge-hub-validation-check.md) | low | in-progress | 3 | Build the knowledge hub validation check and make the counts re-runnable |
| [ISS-109](../../../planning/issues/epics/ISS-109-epic-omsi-reader-foundation.md) | low | in-progress | 3 | Epic: an OMSI reader foundation (file lookup and reading, text and binary branches) |
| [ISS-110](../../../planning/issues/tasks/ISS-110-reader-rdy.md) | low | in-progress | 3 | Reader for `.rdy` files |
| [ISS-111](../../../planning/issues/tasks/ISS-111-reader-rra.md) | low | in-progress | 2 | Reader for `.rra` files |
| [ISS-112](../../../planning/issues/tasks/ISS-112-reader-ocu.md) | low | in-progress | 2 | Reader for `.ocu` files |
| [ISS-113](../../../planning/issues/tasks/ISS-113-reader-amf.md) | low | in-progress | 2 | Reader for `.amf` files |
| [ISS-114](../../../planning/issues/tasks/ISS-114-reader-oop.md) | low | in-progress | 2 | Reader for `.oop` files |
| [ISS-115](../../../planning/issues/tasks/ISS-115-reader-olf.md) | low | in-progress | 2 | Reader for `.olf` files |
| [ISS-116](../../../planning/issues/tasks/ISS-116-reader-html.md) | low | in-progress | 2 | Reader for `.html` files |
| [ISS-117](../../../planning/issues/tasks/ISS-117-reader-kyb.md) | low | in-progress | 2 | Reader for `.kyb` files |
| [ISS-118](../../../planning/issues/tasks/ISS-118-reader-off.md) | low | in-progress | 1 | Reader for `.off` files |
| [ISS-119](../../../planning/issues/tasks/ISS-119-reader-xsli.md) | low | in-progress | 2 | Reader for `.xsli` files |
| [ISS-120](../../../planning/issues/tasks/ISS-120-reader-itx.md) | low | in-progress | 2 | Reader for `.itx` files |
| [ISS-121](../../../planning/issues/tasks/ISS-121-reader-ipr.md) | low | in-progress | 1 | Reader for `.ipr` files |
| [ISS-122](../../../planning/issues/tasks/ISS-122-reader-kennz.md) | low | in-progress | 2 | Reader for `.kennz` files |
| [ISS-123](../../../planning/issues/tasks/ISS-123-reader-sichtbar.md) | low | in-progress | 1 | Reader for `.sichtbar` files |
| [ISS-124](../../../planning/issues/tasks/ISS-124-reader-dat.md) | low | in-progress | 2 | Reader for `.dat` files |
| [ISS-130](../../../planning/issues/bugs/ISS-130-texchange-masters-not-resolved.md) | low | in-progress | 2 | Texchange masters (`[newtexchangemaster]`) were not resolved, so their swaps fell back to the material colour |
| [ISS-132](../../../planning/issues/tasks/ISS-132-glass-ao-extension.md) | low | in-progress | 2 | Glass material extension and routing |
| [ISS-133](../../../planning/issues/tasks/ISS-133-glass-ao-classification.md) | low | backlog | 1 | Pure mapping and classification of the AO override |
| [ISS-134](../../../planning/issues/tasks/ISS-134-glass-ao-interplay.md) | low | backlog | 1 | Interplay with the ambient occlusion setting |
| [ISS-135](../../../planning/issues/tasks/ISS-135-glass-ao-visual-check.md) | low | in-progress | 2 | Visual check of glass with ambient occlusion |
| [ISS-137](../../../planning/issues/tasks/ISS-137-glass-copy-pool.md) | low | in-progress | 2 | Pool the glass copies per base material |
| [ISS-138](../../../planning/issues/tasks/ISS-138-glass-coverage-traffic.md) | low | in-progress | 2 | Glass copies on traffic vehicles |
| [ISS-140](../../../planning/issues/tasks/ISS-140-glass-coverage-scenery.md) | low | in-progress | 2 | Glass copies on scenery and tile vehicle models, and the visual checks |
| [ISS-144](../../../planning/issues/tasks/ISS-144-scenery-light-map-glass.md) | low | in-progress | 2 | Scenery light maps on glass parts: check the exclusion |
| [ISS-149](../../../planning/issues/bugs/ISS-149-weather-rain-and-snow-flakes-in-the-cab.md) | low | in-progress | 3 | Rain shows inside the bus, the snow setting seems to do nothing, and falling snow reads as rain |
| [ISS-150](../../../planning/issues/bugs/ISS-150-exhaust-puffs-are-plain-spheres.md) | low | in-progress | 4 | Exhaust puffs are plain grey spheres, not smoke |
| [ISS-271](../../../planning/issues/tasks/ISS-271-rights-on-pictures-designs-and-names.md) | low | backlog | 2 | Research: rights on pictures, designs and names |
| [ISS-272](../../../planning/issues/tasks/ISS-272-rebuilding-vehicles-from-pictures-and-the-first-slice.md) | low | backlog | 2 | Strategy: rebuilding vehicles from pictures, and the first slice |
| [ISS-306](../../../planning/issues/bugs/ISS-306-default-bus-camera-is-too-close-the-trailer-is-not-fully-visible.md) | low | backlog | 1 | Default bus camera is too close: the trailer is not fully visible |
| [ISS-312](../../../planning/issues/bugs/ISS-312-w-cannot-be-bound-in-the-tram-layout-although-the-page-says-it-is-free.md) | low | backlog | 1 | W cannot be bound in the tram layout, although the page says it is free |

## 7. Inconsistencies

Checks, run by `cmp.py`:

1. **PRIORITY-LIST.md vs frontmatter.** 221 rows, 221 open tickets, no missing or extra IDs, no duplicates. Status, priority and type match on every row. The table order matches the rule in section 3 (checked).
2. **Blocker mismatch, ISS-223.** The table column `Blocked by` shows `-`, but [ISS-223](../../../planning/issues/tasks/ISS-223-engine-boundary-read-snapshot-manifest-command-buffer-applied-after-th.md) has `blocked_by: [ISS-222]`, and ISS-222 is `done`. Either the frontmatter is stale or the generator drops a done blocker. Fix one of them.
3. **Severity vocabulary.** `severity: null` (187 files) appears as `-` in the table. Not a defect, but the two files use different empty markers.
4. **BOARD.md coverage.** 37 open tickets have no `ISS-` reference anywhere in [BOARD.md](../../../planning/BOARD.md). The board references 270 distinct tickets in total. Tickets missing from the board:

   ISS-058, ISS-060, ISS-061, ISS-062, ISS-063, ISS-064, ISS-065, ISS-066, ISS-067, ISS-068, ISS-073, ISS-076, ISS-077, ISS-078, ISS-081, ISS-083, ISS-085, ISS-090, ISS-092, ISS-094, ISS-096, ISS-104, ISS-141, ISS-142, ISS-144, ISS-165, ISS-168, ISS-171, ISS-179, ISS-181, ISS-185, ISS-209, ISS-211, ISS-212, ISS-213, ISS-227, ISS-312.

5. **BOARD checkboxes vs frontmatter (heuristic).** The script takes the first `ISS-` on each `- [ ]`, `- [~]` or `- [x]` line and compares the box with the status. 17 lines disagree. Some are false positives, because the first ID on the line is not the item the line describes. Check by hand:
   - ISS-196: box `[x]`, frontmatter `in-progress`. Line starts: `- [x] 🟡 **M-0159 Passenger greetings and voices** (GAP-16) — started 2026-12-01 …`
   - ISS-016: box `[~]`, frontmatter `done`. Line starts: `- [~] 🟡 **Wetness and snow on vehicles and scenery: texture flags, wetness ramp,…`
   - ISS-014: box `[~]`, frontmatter `done`. Line starts: `- [~] 🟡 **Fuel and battery state: model, setting, save section, RPC, HUD gauge, …`
   - ISS-052: box `[ ]`, frontmatter `done`. Line starts: `- [ ] 🟠 **Vehicle overrides and visual editor (Phase 14)** (M-0135 design, M-013…`
   - ISS-018: box `[~]`, frontmatter `done`. Line starts: `- [~] 🟡 **Overlay, indicators, bloom and CLI: tests and docs** (ISS-018…`
   - ISS-226: box `[ ]`, frontmatter `in-progress`. Line starts: `- [ ] 🟠 **`opts-visual_script_editor` — visual editor for vehicle script sets** …`
   - ISS-049: box `[ ]`, frontmatter `in-progress`. Line starts: `- [ ] 🟡 **Gamepad and wheel rebinding** (M-0035, code) — keyboard rebinding exis…`
   - ISS-071: box `[ ]`, frontmatter `in-progress`. Line starts: `- [ ] 🟡 **Reproduce and fix floating crossing/object on Rheinhausen** (M-0025, c…`
   - ISS-188: box `[~]`, frontmatter `done`. Line starts: `- [~] 🟠 **Determinism rules for order and float paths (M-0184)** — phase 20, pro…`
   - ISS-183: box `[~]`, frontmatter `done`. Line starts: `- [~] 🟡 **Static merging and instancing (M-0189)** — phase 20; the setting `grap…`
   - ISS-241: box `[~]`, frontmatter `backlog`. Line starts: `- [~] 🟡 **Index sidecar for zero-parse record views of OMSI text files (research…`
   - ISS-242: box `[~]`, frontmatter `backlog`. Line starts: `- [~] 🟡 **Spawn batches for tile objects (research) (M-0189)** — phase 20, propo…`
   - ISS-239: box `[~]`, frontmatter `backlog`. Line starts: `- [~] 🟡 **Static CSR collision grid and per-class traffic grids (research) (M-01…`
   - ISS-167: box `[x]`, frontmatter `backlog`. Line starts: `- [x] 🟡 **Follow-up of ISS-167…`
   - ISS-048: box `[ ]`, frontmatter `in-progress`. Line starts: `- [ ] 🟢 **RG-07 Scenarios, challenges and scoring** — minor · owner decision 202…`
   - ISS-197: box `[x]`, frontmatter `in-progress`. Line starts: `- [x] 🔴 **Mesh fidelity: parked cars, BRT Citaro, buildings (flipped/misaligned)…`

Files read: `docs/planning/PRIORITY-LIST.md`, `docs/planning/BOARD.md`, `docs/planning/issues/**/*.md` (305 files). Scratch scripts and output are under `/home/user/opts-scratch-logs/report/`. No code was changed and nothing was built.
