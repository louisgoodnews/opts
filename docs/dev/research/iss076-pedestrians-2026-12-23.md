# OPTS-076: Pedestrians: crossings and signals, holidays, separation and LOD

| Field | Value |
| :--- | :--- |
| Issue(s) | [OPTS-076](../../planning/issues/tasks/OPTS-076-pedestrians-crossings-holidays-lod.md); milestone [M-0050](../../src/roadmap/phase-4/M-0050.md); related [M-0049](../../src/roadmap/phase-4/M-0049.md), [M-0113](../../src/roadmap/phase-11/M-0113.md); design [Pedestrians](../../src/simulation/pedestrians.md); decision [0015](../../decisions/0015-holidays-deferred-in-day-rule.md) |
| Date | 2026-12-23 |
| Base commit | `99709fa0` |
| Scope | Desk research: repository and public sources. No build, no game run, no OMSI installation. |
| Status | Research; proposals need the owner's decision |

Tags: [K] code fact (file and line opened at this commit), 🌐 public literature, 📚 community fact, ❓ unverified.
Sources are listed at the end with how each was read.

## 1. Summary

| Question | Answer | Confidence | Evidence section |
| :--- | :--- | :--- | :--- |
| (1) What is built? | Most of the issue's list is built since 2026-11-27. Not built: a game-run check, yielding of AI traffic to walkers, a crossing rule for spline-attached crossings, and any LOD measurement. The design page and the M-0050 card are stale on separation and holidays. | High (code read); the game-run gap is certain because no run exists here | §2 |
| (2) Signal link to walkers | The link exists for crossings that are `[path]` records of a scenery object with `[use_traffic_light]`: the object's light program is found by `(id_code, index)`. It is missing for spline-attached crossings (`[splinehelper]`) and for AI vehicles yielding to walkers. A rule is proposed in §3. | High for the code path, medium for the OMSI semantics | §3 |
| (3) Literature | RiLSA 1.2 m/s and MUTCD 3.5 ft/s (≈1.07 m/s) are confirmed only from secondary snippets; the primary texts were unreachable. OPTS uses 1.25–1.55 m/s for adults, faster than both design values. Gap-acceptance values not found. StVO §26 read from snippets. | Medium / low | §4 |
| (4) Separation | Built as a one-dimensional speed-follow rule on the same lane and direction. Social force and ORCA are not needed for lane-bound walkers. The present check is O(n²) per frame. | High (code); medium (literature) | §5 |
| (5) Holidays | Decision 0015 concerns the timetable day rule (M-0155), not walkers. For walkers, holidays are read and passed through, but they change nothing, because the map's passenger curve has no day field. | High | §6 |
| (6) LOD | Bevy 0.20.0. Walkers beyond 60 m skip the gait only; their transforms and skinned meshes still update and draw. No measurement exists. Procedure proposed in §7. | High (code); no numbers | §7 |

## 2. What is built at this commit

Commit dates are from `git log`. All listed commits are ancestors of `99709fa0`.

| Item | State | File:line | Note |
| :--- | :--- | :--- | :--- |
| Footpath lanes from `.sli` and `.sco` type-1 paths | Built | `crates/opts-sim-pedestrian/src/pedestrian/lane/spline.rs`, `lane/object.rs` | Design page §1; M-0050 card |
| Walkers, network, routing, spawn ring | Built | `crates/opts-sim-pedestrian/src/pedestrian/net/walker.rs`, `net/routing.rs`, `net/spawn.rs` | Walker speed field `walker.rs:24` |
| Gait | Built | `crates/opts-sim-pedestrian/src/pedestrian/gait.rs` | Modelling values ❓ per design page |
| Crossing registration per tile (object paths with `traffic_light_index`) | Built, 2026-11-27 (`73f4ff2b`) | `crates/opts-world-load/src/pedestrians/lanes.rs:34-39`, `:61-63` [K] | Only object paths are read. Spline arms are not (`lanes.rs:26-33` produces no crossings) |
| Crossing gates: stop lines and holds | Built, 2026-11-27 (`42a2f7b1`) | `crates/opts-pedestrian-rules/src/crossing.rs:46`, `:65`, `:77-92`, `:95-99` [K] | `holds` only looks at the step onto the next lane |
| Light aspect per frame into the gates | Built | `crates/opts-world-load/src/pedestrians/crossings.rs:66-76` [K] | Unknown program = `Off` = open (`:65`) |
| Walker holds: speed set to 0, gait stops | Built | `crates/opts-world-load/src/pedestrians/systems/walker.rs:91-93` [K] | |
| Test: red light closes a crossing until its tile leaves | Built, 2026-11-30 (`7b936683`) | test named in M-0050 card line 13 ❓ not re-run | No game run |
| Walker follows the walker ahead in its band | Built, 2026-11-27 (`c4a8d89f`) | `crates/opts-pedestrian-rules/src/separation.rs:12-14`, `:19-37`, `:40-55` [K]; applied at `walker.rs:84` | 1-D speed rule, see §5 |
| Lateral offset per walker (opposite walkers pass on different sides) | Built, 2026-10-29 (per design page) | `crates/opts-sim-pedestrian/src/pedestrian/net/walker.rs:30`, `:68`, `:127` [K] | `Walker::pose` at `:127`; I did not re-read its body |
| Distance detail: gait skipped beyond 60 m | Built, 2026-11-27 (`6041443a`) | `crates/opts-pedestrian-rules/src/lod.rs:9`, `:23-28` [K]; `walker.rs:6`, `:118` [K] | See §7 |
| Holiday calendar parse and day kind | Built, 2026-11-27 (`0f9d67f9`, `c2e49332`) | `crates/opts-holidays/src/calendar.rs:62-74` [K] | Public holiday → `Sunday` kind |
| Holiday day kind passed to walkers' density | Built, but no effect (see §6) | `crates/opts-world-load/src/pedestrians/systems/spawn.rs:107-118` [K] | |
| Passenger curve scales walker target | Built | `spawn.rs:13-18` (`passenger_factor`), `:107-118` [K] | The M-0050 card cites `crates/opts-game/src/in_game/omsi_world/pedestrians.rs`, which does not exist |
| Walking speed 1.25–1.55 m/s adults; children 1.0–1.3; over 70 0.9–1.2 | Built | `spawn.rs:71-78` [K] (`walking_speed`) | Same numbers as the design page §1 |
| Crossings attached to splines (`[splinehelper]`) get a light | Not built | `lanes.rs:26-33` [K] | Design page §4 says this too |
| AI road traffic yields to walkers on a crossing | Not built | no pedestrian use in `crates/opts-traffic/src/` except lane kinds (`source/segments.rs`) [K] | Needs a conflict model, §3.4 |
| Pedestrians in a game run seeing a red light | Not verified | none | Owner game run needed |
| LOD measurement | Not measured | none | §7 |

Test files exist in `crates/opts-pedestrian-rules/tests/` (`crossing.rs`, `crossing_registry.rs`, `separation.rs`, `separation_bounds.rs`, `lod.rs`) and `crates/opts-holidays/tests/`. I did not run them (no build in this task).

## 3. Signals to walkers: what link exists

### 3.1 How programs reach road agents (existing, [K])

1. A `.sco` junction object declares `[traffic_lights_group]` and `[traffic_light]` with `[phase] <state> <sec>` lines (`docs/src/formats/text/sco.md:331-335`).
2. A `[use_traffic_light] <index>` line governs the **next** `[path]` only (`sco.md:334`; parser `crates/opts-omsi-scenery/src/formats/scenery/sco/parse.rs:13-16`; read in `sco/traffic.rs:56-59`). Q-SCO-009 records this as answered (`sco.md:601`).
3. `PathRecord.traffic_light_index` holds the index (`crates/opts-omsi-scenery/src/formats/scenery/sco/data.rs:90-91`).
4. Programs are keyed by `(object id_code, index)`: `crates/opts-signals/src/lib.rs:11-12` (`SignalKey`). `signals_from_tile` builds them from the tile's objects (`crates/opts-traffic/src/source.rs:55-80`), called from `crates/opts-world-load/src/traffic/graph/source.rs:85`.
5. Road lanes take the key in `crates/opts-traffic/src/source/segments.rs:122` (`signal: p.traffic_light_index.map(|i| (o.id_code, i))`).
6. The aspect for a key is read from the traffic state: `crates/opts-world-load/src/traffic/state.rs:134-136`. The mapping from state numbers is `crates/opts-signals/src/lib.rs:33-35` (0–5 Stop, 6–8 Go, 9–11 Yellow, else Off), from OMSI's own signal-head script as the file says (`lib.rs:4-6`).

### 3.2 The footpath link (existing, [K])

The walker side uses the same record. A type-1 `[path]` of a scenery object that carries `traffic_light_index` becomes a crossing lane keyed by the same `(id_code, index)` (`crates/opts-world-load/src/pedestrians/lanes.rs:61-63`). Both ends of the lane are stop lines (`crossing.rs:46-50`). Each frame the aspect of that key sets the gate (`crossings.rs:66-76`). A walker holds only when its next step enters a crossing that is at `Stop` (`crossing.rs:77-92`).

So the link exists for: a crossing that is a `[path]` of a scenery object, with `[use_traffic_light]` before it, whose light program is in the same object's groups.

### 3.3 What is missing (gaps, [K] and ❓)

| Gap | Evidence | Consequence |
| :--- | :--- | :--- |
| Spline-attached crossings get no program | `lanes.rs:26-33` builds crossings only from objects; design page §4 says the same | Gate stays open; walkers cross on red there |
| Light lookup covers `tile.objects`, but walker crossings also come from attached objects (`lanes.rs:34-39`) | `source.rs:85` gets the tile's objects; whether attached objects are in that list I did not verify ❓ | If not, attached crossings have no program. Check before any change |
| Which end of a crossing path is the stop line | OMSI: a vehicle stops at the **start** of the governed path (`crates/opts-signals/src/lib.rs:7`). Walkers register both ends (`crossing.rs:46-50`) | Walkers may be held at the far kerb. Direction of the crossing path is not used. ❓ how OMSI's crossing path direction is meant |
| Yellow opens the crossing for walkers | `crossing.rs:4-7`, `:65-71`; the code comment marks the choice ❓ | A walker may start on yellow |
| Gap between the lane end and the stop line | `holds` checks only whether the step reaches the lane end within `dt` (`crossing.rs:81-88`) | Fine for walkers at normal speed; no clearance-time check |
| No vehicle yielding | nothing in `crates/opts-traffic/src/` reads pedestrian lanes for conflicts | Cars drive through walkers on crossings |

### 3.4 Proposed rule for walkers (proposed, owner decides)

Signalled crossing (path with a light):
1. A walker may step onto the crossing only when the light aspect is `Go` or `Off`. Proposed: treat `Yellow` as `Stop` for walkers who have not started. This changes the present code, where `Yellow` opens (`crossing.rs:65-71`). Reason: German pedestrian signal practice starts walkers on green only (❓ from general knowledge; not verified against the StVO text, which was unreachable).
2. A walker already on the crossing finishes. The hold runs only before entry (`crossing.rs:77-88`), which is already the behaviour.
3. The stop line is the entry end of the crossing in the walker's direction. Proposed only after the OMSI direction semantics are read (§8, Still open). Until then, keep both ends.
4. Fallback when the light is unknown (no program, or attached crossing with no program): open, as now, and log it once per crossing.

Unsignalled crossing (no light on the path):
5. Walkers do not hold. Vehicles should yield (see StVO §26 in §4). This is an AI-traffic change, not a walker change. It needs a conflict model: a walker on a crossing lane makes it occupied; a vehicle that would enter a crossing lane with walkers within its stopping distance waits. Cost: one more conflict zone type in `opts_traffic`. Not part of OPTS-076's close.

Acceptance test proposal: a walker arrives at a crossing governed by a program that is `Stop` for 10 s, then `Go`. Expected: it waits until `Go`, then enters. Test already exists for the closed case (`7b936683`); add the yellow case and the attached-crossing case.

## 4. Literature: clearance speed, observed walking speed, gap acceptance, StVO §26

### 4.1 Design walking speed at signals

| Claim | Status | Source and how read |
| :--- | :--- | :--- |
| RiLSA (FGSV) uses 1.2 m/s for clearance (Räumgeschwindigkeit) | Partly verified: secondary. The City of Munich page says the national guidelines give 1.2 to 1.5 m/s and that Munich's crossings are computed at 1.2 m/s, the more favourable value for pedestrians. The Berlin Senate answer says it follows the RiLSA 1.2 m/s, with 1.0 m/s near care homes and schools. The OWL bachelor's abstract says 1.2 m/s is high for many seniors. | Snippet: [Munich](https://stadt.muenchen.de/infos/fussgaengerampeln.html); [Berlin Senate answer S19-12023](https://pardok.parlament-berlin.de/starweb/adis/citat/VT/19/SchrAnfr/S19-12023.pdf); [AFANASYEV 2017 abstract](https://www.th-owl.de/files/webs/bauingenieurwesen/stephan_rainer/Bachelorarbeiten/AFANASYEV-2017_LSA-Gehgeschwindigkeiten_abstract.pdf). The RiLSA text itself was not reached. |
| MUTCD clearance at 3.5 ft/s to the far edge; slower speed where slower walkers routinely cross | Partly verified: a state reproduction of §4E.06 and a secondary quote. Earlier editions used 4.0 ft/s (2003-era analysis). Federal page not reachable (`mutcd.fhwa.dot.gov` did not resolve). | Snippet: [Delaware reproduction of §4E.06](https://regulations.justia.com/states/delaware/title-2/2000/2400/2402/part-4/chapter-4e/section-4e-06); [NYSAMPO fact sheet](https://www.nymtc.org/portals/0/pdf/Transportation%20Safety/NYSAMPO%20TrafficSignalTimingFactSheet_2012.pdf); [Wisconsin 2006 study](https://files.topslab.wisc.edu/publications/2006/noyce_2006_1826.pdf) |
| 3.5 ft/s in metres | Arithmetic: 3.5 × 0.3048 = 1.07 m/s. 4.0 ft/s = 1.22 m/s. | — |

### 4.2 Observed walking speed

| Source | Value | Status |
| :--- | :--- | :--- |
| Weidmann (1993), literature review, as quoted in a secondary paper | mean 1.34 m/s, range 0.97–1.65 m/s | Snippet of a secondary paper; original not read. [Free Speed Distributions for Pedestrian Traffic](https://www.pedbikeinfo.org/cms/downloads/Free%20Speed%20Distributions%20for%20Pedestrian%20Traffic.pdf) |
| Knoblauch et al. (1996), TRR 1538, as summarised | 15th percentile 1.25 m/s (ages 14–64); 0.97 m/s (65+); data from 1993 | Snippet of a secondary source; original not read |
| FHWA 1998 crosswalk study (FHWA-HRT-98-107) | recommends 1.2 m/s for most crosswalk timing; 1.0 m/s where many older people cross; the HCM uses 1.4 m/s design speed | Snippet from search; the FHWA page did not resolve. [FHWA pedbike 98107](https://www.fhwa.dot.gov/publications/research/safety/pedbike/98107/section2.cfm) (not fetched) |

### 4.3 OPTS walking speed compared

| Item | Value | File |
| :--- | :--- | :--- |
| Adult walker | 1.25 + up to 0.3 m/s (1.25–1.55; mean ≈ 1.4) | `crates/opts-world-load/src/pedestrians/systems/spawn.rs:71-78` [K] |
| Child under 14 | 1.0–1.3 | same |
| Over 70 | 0.9–1.2 | same |

Comparison (inference): the adult mean of OPTS (about 1.4 m/s) is above the RiLSA design value (1.2 m/s), above the MUTCD clearance value (1.07 m/s), and close to the 1.34 m/s observed mean. OPTS does not compute clearance time, so it does not use either design value; the walking speed only moves walkers in the simulation. If a clearance check is added, use the design value (1.0–1.2 m/s) and keep the walkers' own speeds for motion. Do not use the design value as the walking speed.

### 4.4 Gap acceptance at unsignalled crossings

| Finding | Status | Source |
| :--- | :--- | :--- |
| Models exist (gap choice, critical gap varies by person) | Snippet | [NC State STRIDE final report](https://www.eng.ufl.edu/stride/wp-content/uploads/sites/153/2017/03/Schroeder-STRIDE-2012-016S-Final-Report.pdf); [gap choice models, arXiv 2404.09574](https://arxiv.org/html/2404.09574v1) |
| Crossing time near 50 % of the critical gap (one field study, Tunja) | Snippet | [Redalyc](https://www.redalyc.org/journal/430/43075471003/43075471003.pdf) |
| Numeric critical gap for pedestrians | Not found in the snippets. The STRIDE report is the likely source; not opened. | — |

### 4.5 StVO §26 (zebra crossings), German law

| Paragraph | Content, in my words | Status |
| :--- | :--- | :--- |
| §26(1) | Vehicles must let pedestrians cross at a zebra crossing, and people in wheelchairs and invalid carriages, when they use the crossing visibly. Trams are excluded. | Snippet, from the official site's search result. The page was not fetched (`www.gesetze-im-internet.de` did not resolve). [gesetze-im-internet §26](https://www.gesetze-im-internet.de/stvo_2013/__26.html) |
| §26(2), (3) | No overtaking at a zebra crossing; no entering the crossing when the traffic ahead would stop you on it. Drive slowly on approach and wait if needed. | Snippet from [gesetze.legal](https://gesetze.legal/bund/stvo/26). Full text not read |
| §26(4) | The rules apply to a marking that crosses a cycle path or other part of the road. | Snippet from [buzer](https://www.buzer.de/26_StVO.htm) |

Note: the search snippets could be an older text version; the owner should check the current wording before any design doc quotes it.

## 5. Separation between walkers

### 5.1 The three options

| Option | Fit for lane-bound walkers | Cost in this code | Source |
| :--- | :--- | :--- | :--- |
| Simple 1-D following rule on a lane (built) | High: walkers have one lane, one direction, and a few metres of visible leader | O(n²) per frame in the present loop (`separation.rs:29-33`, called once per frame from `walker.rs:84`), plus a pose per walker | [K] |
| Social force model (Helbing and Molnár 1995) | Low-to-medium: it models free 2-D crowds with forces. Lane walkers do not need lateral forces; it needs many parameters that OMSI does not give, and it still needs neighbour search | Per pair force; same O(n²) unless a grid is added; per-walker parameters are modelling values (❓) | Citation: [Phys. Rev. E 51, 4282 (1995)](https://doi.org/10.1103/PhysRevE.51.4282) (DOI from search snippet, page not fetched). arXiv cond-mat/9805244 (snippet). Model content: from general knowledge ❓ |
| ORCA / RVO2 | Medium: it gives collision-free velocities for holonomic agents in 2-D, which is more than lane walkers need. Useful later for walkers crossing a plaza, not for footpath lanes | Needs a small linear programme per agent per step over its neighbours; the neighbour search again needs a grid for large n | [RVO2 LICENSE](https://github.com/snape/RVO2/blob/main/LICENSE) fetched: Apache License, Version 2.0 (copyright line is a template). Project page (snippet): licence change to Apache 2.0 in v2.0.2, 4 May 2016. van den Berg et al. 2011, Robotics Research vol. 70, pp. 3–19 (snippet). The Rust crates, if any, were not checked |

### 5.2 Proposal (proposed)

Keep the 1-D follow rule and lateral offsets. They match the data OPTS has: lanes, directions, and an offset per walker. Add no social force or ORCA now.

Cost fix, if the walker count grows: build the neighbour list per lane (lanes are short, so a `HashMap<LaneId, Vec<usize>>` built once per frame gives O(n) for the common case). That is a change to `separated_speeds` only; the rule stays the same. Test: the existing `separation_bounds.rs` and `separation.rs` cases must give identical speeds before and after.

Walkers that overlap when they share a band and offset (design page §4) are still not solved by a speed rule; a walker in front that stops does not push the one behind. Say so in the design page. Nothing measured this.

## 6. Holidays

### 6.1 What decision 0015 fixes

| Item | Content | Source |
| :--- | :--- | :--- |
| Scope | M-0155: the timetable day rule `tour_runs_on` and `line_runs_on`, and `opts-holidays` | [0015](../../decisions/0015-holidays-deferred-in-day-rule.md) (Scope row) |
| Decision | Option B: holidays are not applied to the timetable day rule yet; keep the rule and record the open question "does OMSI run Mo–Fr tours on a public holiday, or only Sunday tours?" | same, Decision section |
| Walkers | Not mentioned in the decision | same |

Decision 0015 does not decide anything for walkers. The OPTS-076 card's "holidays open" line predates the code for walkers and does not refer to 0015.

### 6.2 What the code does for walkers ([K])

1. The holiday calendar is read from the map's `Holidays.txt` (`pool.holidays`).
2. Each spawn tick, the date becomes a day kind, and a public holiday becomes `DayKind::Sunday` (`crates/opts-holidays/src/calendar.rs:62-74`).
3. The day kind becomes a day bit (`spawn.rs:107-118`) and is passed to `pedestrian_factor` (`spawn.rs:24-33`).
4. `pedestrian_factor` returns `1.0` when `profile.covers(day_bit)` is false (`spawn.rs:24-33`). `covers` is true when `days == 0` (`crates/opts-omsi-map/src/formats/map/lists/density.rs:56-58`).
5. The map's passenger curve is read as `(hour, factor)` pairs only (`crates/opts-omsi-map/src/formats/map/global/parse/environment.rs:80-85`), and `global-cfg.md:70` lists it with two parameters. So the profile always has `days: 0`, `covers` is always true, and the holiday day kind never changes the walker count.

Conclusion [K]: holidays are read and passed on, and they have no effect on walkers today. The design page (`pedestrians.md:42`) still says holidays are open, which is correct in effect but not in wording.

### 6.3 What remains open

| Question | Who or what settles it |
| :--- | :--- |
| Does OMSI's `[trafficdensity_passenger]` ever carry day bits, or do holidays change walker density in OMSI? | OMSI docs or a map with a day-bit curve; the corpus of `global.cfg` files (owner's installation, not available here) |
| Does a holiday use the Sunday schedule for traffic and walkers? | Same as decision 0015's open question; needs OMSI behaviour |
| Berlin-Spandau holiday file ends in 2015 (decision 0015, Context), so a holiday change would change nothing on that map | Already known from the decision |

## 7. Level of detail for walkers

### 7.1 What exists

| Item | Value | File |
| :--- | :--- | :--- |
| Bevy version | 0.20.0 (`bevy` and `bevy_render` in `Cargo.lock`) | `Cargo.lock` [K] |
| Walker LOD | Full detail ≤ 60 m, else frozen: gait and joint update skipped | `crates/opts-pedestrian-rules/src/lod.rs:9`, `:23-28`; `walker.rs:118-120` [K] |
| What still runs for a frozen walker | Entity transform update (`walker.rs:114`), despawn beyond `DESPAWN_M` (`walker.rs:109`) | [K] |
| Scenery LOD bands, draw distance, shadow cascades, frustum culling | Exists | [LOD and culling](../../src/architecture/lod-culling.md) §1 |
| Bevy 0.20 `VisibilityRange` | Documented in the LOD page from the 0.20 sources (`bevy_camera::visibility::range`). Not used for walkers | [LOD and culling](../../src/architecture/lod-culling.md) §1 [K, doc]; no `VisibilityRange` in `crates/` (grep) [K] |
| Animation throttling | None in the code for walkers (the gait is skipped, not throttled) | [K] |
| Billboards for walkers | None: the design asked for a billboard or frozen pose (`pedestrians.md` §4); the code took the frozen pose because no billboard art exists (`lod.rs:3-6`) | [K] |

The frozen walker still has its skinned meshes drawn, so only CPU joint work is saved, not draw cost. That is an inference from the code: the entity keeps its `Mesh3d`s and is not hidden.

### 7.2 Proposal: measure, then decide

Do not claim a number until the owner runs this. Nothing here was run.

1. Build with the lock wrapper (`cargo-seq.sh`) as CLAUDE.md §4 says; the owner runs the game on a footpath-rich map. Candidate: Bad Hügelsdorf 2020 (design page §3, pedestrians on the plaza paths).
2. Fixed camera poses from `scripts/instancing-bench.sh` (named in the LOD page §2), each run with `--pedestrians N` for N = 0, 40, 120, 200.
3. For each N, record the frame time (median and p95 over 300 frames) and `render.stats` counts. Run once with the frozen-pose rule as built, and once with `FULL_DETAIL_M` set so that no walker freezes (needs a code switch; the constant is compile-time, `lod.rs:9`).
4. Also record `OPTS_RENDER_DIAG=1` GPU times, so that the GPU share is known (LOD page §2).
5. Decide: if the frozen rule saves less than 0.1 ms per frame at the expected crowd size, keep it simple and drop the rule. If it saves more, keep it. A billboard is a separate art task and needs its own decision.

Acceptance: a table with the numbers, the hardware, and the commit hash. The run and its numbers go in the issue, not in this note.

## 8. Still open

| Question | Who or what can settle it | Exact next step |
| :--- | :--- | :--- |
| Does a walker see a red light at a footpath crossing in a game run? (OPTS-076 done-when) | Owner, with a map that has a `[use_traffic_light]` crossing (for example a junction on Berlin-Spandau or Gladbeck) | Start the game with `--pedestrians 40`, find a crossing with a red light on the traffic clock, record a short screen capture or a log line from `set_crossing_aspects` |
| Does OMSI hold pedestrians on a red light, and what does yellow mean for them? | OMSI behaviour in a game run; OMSI docs | Watch a walker at a red crossing in OMSI itself on the owner's install (not available here); record the result in `sco.md` or `pedestrians.md` |
| Which end of a crossing path is the stop line for walkers? | `sco.md` `[path]` parameters (which field gives the direction is not confirmed ❓) and an OMSI observation | Read the `[path]` parameter table (`sco.md`, `[path]` parameters, around line 426–445) for the field that gives a crossing's direction (not confirmed ❓), record it, then pick the entry end |
| Do attached objects' crossings get a program? | Code read | Check whether `tile.objects` (`crates/opts-world-load/src/traffic/graph/source.rs:85`) contains attached objects; add a test with an attached crossing |
| Clearance time at signals in the OPTS model | Owner's decision | Decide whether OPTS computes clearance (design speed 1.0–1.2 m/s) or only holds walkers |
| Critical gap for pedestrians | STRIDE report (NC State) or a German source | Open the report and record the critical-gap values with page numbers |
| RiLSA and MUTCD exact wording | Owner's access to FGSV RiLSA and the federal MUTCD 2009 §4E | Read §4E.06 in the 2009 edition and the RiLSA walking speed section; record the exact sentence |
| StVO §26 current text | `gesetze-im-internet.de` (not reachable from this session) | Fetch §26 and record the paragraphs in the design page |
| Effect of holidays on walkers | OMSI docs or a map with day bits | See §6.3 |
| LOD cost | Owner, with the procedure in §7.2 | Run it and record numbers in the issue |

## Follow-ups for other files

Stale or wrong lines found. I did not edit these files (write scope is the note and OPTS-076 only).

| File:line | Claim | Actual |
| :--- | :--- | :--- |
| `docs/src/simulation/pedestrians.md:29` | "The time-of-day curve `[trafficdensity_passenger]` ... is **not** applied yet." | Applied: `crates/opts-world-load/src/pedestrians/systems/spawn.rs:107-118` |
| `docs/src/simulation/pedestrians.md:41` | "walkers still do not react to each other: nobody slows down or waits" | Followers take the speed of the walker ahead within 2 m and 0.6 m band: `separation.rs:12-14`, `:19-37`; `walker.rs:84`. Walkers still do not wait or stop |
| `docs/src/simulation/pedestrians.md:42` | "Density schedule ... time-of-day, holidays" open | Time-of-day applied (`spawn.rs:107-118`). Holidays read but have no effect (§6.2) |
| `docs/src/simulation/pedestrians.md:44` | "LOD ... a billboard or frozen pose would be cheaper" | Frozen pose built (`lod.rs:23-28`, `walker.rs:118`); no measurement |
| `docs/src/roadmap/phase-4/M-0050.md:7` | "crossings/signals, holidays, separation and LOD open" | Crossings, holds, separation rule and frozen LOD are built (§2) |
| `docs/src/roadmap/phase-4/M-0050.md:18` | Cites `crates/opts-game/src/in_game/omsi_world/pedestrians.rs` | File does not exist; the function is `crates/opts-world-load/src/pedestrians/systems/spawn.rs:13` |
| `docs/dev/issues/OPTS-076-pedestrians-crossings-holidays-lod.md` "Next" 1 | "Specify crossings and signals against the traffic signal programs in M-0049." | Done in code (§2, §3.2) |
| `docs/dev/issues/OPTS-076-…md` "Next" 2 | "Add holidays from the settings the card names" | Holidays read since 2026-11-27 but no effect (§6.2) |
| `docs/src/formats/text/sco.md` Q-SCO-009 | answered, fine | — |
| `crates/opts-pedestrian-rules/src/lod.rs:3-6` | "The design names a billboard or a frozen pose" | Fine; the design page wording differs (see above) |
| `crates/opts-holidays/src/calendar.rs:62-66` | "the density profiles treat holidays as Sundays too (`lists/density.rs`), but the file does not say it" | The density profile has no holiday rule at all (`density.rs:56-58`): the holiday kind only reaches `covers`, which is always true for `days == 0`. Wording overstates |
| `docs/dev/research/` (no file for this issue before) | — | This note is new |

## Sources

| ID | Title | URL | How read | Accessed 2026-12-23 |
| :--- | :--- | :--- | :--- | :--- |
| S1 | RVO2 licence file (GitHub, snape/RVO2 main) | https://github.com/snape/RVO2/blob/main/LICENSE | fetched | 2026-12-23 |
| S2 | RVO2 project page, licence and ORCA note | https://gamma.cs.unc.edu/RVO2/downloads/ | snippet | 2026-12-23 |
| S3 | RVO2 publications (van den Berg et al. 2011, Robotics Research vol. 70) | https://gamma.cs.unc.edu/RVO2/publications/ | snippet | 2026-12-23 |
| S4 | Helbing and Molnár 1995, DOI | https://doi.org/10.1103/PhysRevE.51.4282 | snippet (search); fetch failed (host did not resolve) | 2026-12-23 |
| S5 | Helbing and Molnár, arXiv cond-mat/9805244 | https://arxiv.org/abs/cond-mat/9805244 | snippet; fetch failed (host did not resolve) | 2026-12-23 |
| S6 | City of Munich, pedestrian signals (RiLSA 1.2 m/s, range 1.2–1.5) | https://stadt.muenchen.de/infos/fussgaengerampeln.html | snippet | 2026-12-23 |
| S7 | Berlin Senate answer S19-12023 | https://pardok.parlament-berlin.de/starweb/adis/citat/VT/19/SchrAnfr/S19-12023.pdf | snippet | 2026-12-23 |
| S8 | AFANASYEV 2017, LSA walking speeds (abstract) | https://www.th-owl.de/files/webs/bauingenieurwesen/stephan_rainer/Bachelorarbeiten/AFANASYEV-2017_LSA-Gehgeschwindigkeiten_abstract.pdf | snippet | 2026-12-23 |
| S9 | Delaware reproduction of MUTCD §4E.06 | https://regulations.justia.com/states/delaware/title-2/2000/2400/2402/part-4/chapter-4e/section-4e-06 | snippet | 2026-12-23 |
| S10 | MUTCD 2009 Part 4E (federal) | https://mutcd.fhwa.dot.gov/htm/2009/part4/part4e.htm | fetch failed (host did not resolve) | 2026-12-23 |
| S11 | NYSAMPO traffic signal timing fact sheet (quotes MUTCD §4E-06) | https://www.nymtc.org/portals/0/pdf/Transportation%20Safety/NYSAMPO%20TrafficSignalTimingFactSheet_2012.pdf | snippet | 2026-12-23 |
| S12 | Wisconsin 2006 pedestrian clearance study (Noyce et al.) | https://files.topslab.wisc.edu/publications/2006/noyce_2006_1826.pdf | snippet | 2026-12-23 |
| S13 | Free Speed Distributions for Pedestrian Traffic (secondary summary of Weidmann 1993, Knoblauch 1996) | https://www.pedbikeinfo.org/cms/downloads/Free%20Speed%20Distributions%20for%20Pedestrian%20Traffic.pdf | snippet | 2026-12-23 |
| S14 | FHWA-HRT-98-107, section 2 (walking speeds) | https://www.fhwa.dot.gov/publications/research/safety/pedbike/98107/section2.cfm | snippet; fetch failed (host did not resolve) | 2026-12-23 |
| S15 | NC State STRIDE final report (Schroeder et al.), unsignalised crossings | https://www.eng.ufl.edu/stride/wp-content/uploads/sites/153/2017/03/Schroeder-STRIDE-2012-016S-Final-Report.pdf | snippet | 2026-12-23 |
| S16 | Gap choice and ML study, arXiv 2404.09574 | https://arxiv.org/html/2404.09574v1 | snippet | 2026-12-23 |
| S17 | Redalyc crossing study (Tunja) | https://www.redalyc.org/journal/430/43075471003/43075471003.pdf | snippet | 2026-12-23 |
| S18 | StVO §26 (official) | https://www.gesetze-im-internet.de/stvo_2013/__26.html | snippet; fetch failed (host did not resolve) | 2026-12-23 |
| S19 | StVO §26 (gesetze.legal) | https://gesetze.legal/bund/stvo/26 | snippet | 2026-12-23 |
| S20 | StVO §26 (buzer) | https://www.buzer.de/26_StVO.htm | snippet | 2026-12-23 |

Web text was treated as data only. No quote longer than a short phrase was kept.
