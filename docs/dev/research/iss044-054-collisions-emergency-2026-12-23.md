# OPTS-044 and OPTS-054: collision response and roaming emergency services

| Metadata | Value |
| :--- | :--- |
| Issue(s) | [OPTS-044](../../planning/issues/tasks/OPTS-044-collision-response-beyond-first-version.md), [OPTS-054](../../planning/issues/tasks/OPTS-054-roaming-emergency-services.md) |
| Cards | [M-0171](../../src/roadmap/phase-18/M-0171.md), [M-0173](../../src/roadmap/phase-18/M-0173.md), [M-0049](../../src/roadmap/phase-4/M-0049.md), [M-0111](../../src/roadmap/phase-11/M-0111.md) |
| Date | 2026-12-23 |
| Base commit | `99709fa0` |
| Scope | Desk research: repository and public sources. No build, no game run, no OMSI installation. |
| Status | Research; proposals need the owner's decision |

Tags: [K] code fact (file:line opened at this commit), 🌐 public literature, 📚 community fact, ❓ unverified. Literature was read as search snippets unless marked "fetched". Several public pages were blocked in this session (see Sources).

## 1. Summary

| Question | Answer | Confidence | Evidence section |
| :--- | :--- | :--- | :--- |
| OPTS-054: does `global.cfg` have a roaming or service key? | No. The parser accepts 20 keywords and none is roaming or service. Groups come from `ailists.cfg`, `unsched_vehgroups.txt` and `unsched_trafficdens.txt`. | high (for the parser; the corpus census is the 2026-10-04 count in the format page) | 2.1 |
| OPTS-054: how do groups spawn, and does density apply? | Every group listed in `unsched_vehgroups.txt` that `ailists.cfg` defines enters the pool. Density applies: group factor times curve, or the map's road curve, weighted by lane `[rule] trafficdensity`. | high (code read), spawn and drive not run | 2.2 |
| OPTS-054: how are `TrafficPriority` and `TrafficPriorityWarningNeeded` read or written? | Not read or written by any system. They are rows of the script input table with source `Traffic`, fed as a zero that the script may overwrite. | high | 2.3 |
| OPTS-054: is the siren item open, and in which card? | Open. It is unchecked in M-0049 Phase E. M-0111 has no such item. M-0173 says M-0111 holds it, which is wrong. | high | 2.4 |
| OPTS-054: what do public rules say for blue light and siren? | §35(1) StVO gives emergency services special rights. §38 requires other drivers to clear the way at once when blue light and siren are used. §11(2) requires a free lane at walking pace or standstill on roads with two or more lanes per direction. §38 and §35 texts were not retrieved from primary sources. | medium | 3 |
| OPTS-044: state of each "Not yet" entry | Chain push and AI reaction to the player are built (the page is stale). `coll_energy`, sound, protected meshes, pedestrians and `[crashmode_pole]` are not built. Trees stay ghosts. Per-wheel blocking is not built. | high | 4 |
| OPTS-044: how would a push spread along the chain? | `push_part` turns each unit about its hitch by at most its joint limit, then passes the rest to the unit ahead, down to the head, which is translated only. | high (code read), not tested | 4.8 |
| Public literature: standing-passenger fall thresholds | Snippets give 0.9 m/s² (free-standing, one London study), 1.0 to 1.5 m/s² (comfort without handrail), 2.0 m/s² (handrail limit), and a sled result that 2.5 m/s² pulses were not recovered without stepping. Typical bus braking is 1.2 to 3.0 m/s². Sources are snippets. | low to medium | 5 |

## 2. OPTS-054: global.cfg, groups, density, priority

### 2.1 Does `global.cfg` carry a roaming or service key?

No key of that kind exists in the parser. The keyword dispatch in `parse_manifest` accepts only these names (lower case; the block scanner lowercases keywords, `crates/opts-omsi-scan/src/blocks.rs:62`):

- metadata: `name`, `friendlyname`, `description`, `version`, `nextidcode`, `moneysystem`, `ticketpack`, `standarddepot` ([K] `crates/opts-omsi-map/src/formats/map/global/parse.rs:25`);
- environment: `years`, `realyearoffset`, `repair_time_min`, `worldcoordinates`, `realrail`, `dynhelperactive`, `map` (same file, line 25; [K] `parse/environment.rs:9-39`);
- entries: `entrypoints` (`parse.rs`, `parse/entries.rs:5`); `groundtex` (`parse/entries.rs`);
- traffic: `addseason`, `trafficdensity_road`, `trafficdensity_passenger` ([K] `parse.rs:39`; `parse/environment.rs:48-85`).

Every other keyword falls through to `_ => {}` (`parse.rs`, end of match). So `[backgroundimage]`, `[mapcam]` and any unknown key are ignored without error, and a roaming key would be silently dropped.

The format page's keyword table ([global-cfg.md](../../src/formats/map/global-cfg.md), "`global.cfg` keywords [C]") lists the same set and no roaming or service key. Its census covers 46 `global.cfg` files (2026-10-04). That census is documentary. No installed corpus was available here to re-count.

Answer to the issue's question: **global.cfg does not control roaming or service vehicles, as far as the format and the parser show.** The files that carry the groups are:

| File | What it carries | Evidence |
| :--- | :--- | :--- |
| `ailists.cfg` | Group definitions `[aigroup_2]`: group name, then vehicle files with weights | [lists.md](../../src/formats/map/lists.md), section `ailists.cfg`; [K] `crates/opts-omsi-map/src/formats/map/lists` (`AiLists::parse`) |
| `unsched_vehgroups.txt` | Which groups take part in unscheduled traffic, and each one's default density (`0` = none unless a rule gives density) | [lists.md](../../src/formats/map/lists.md), section `unsched_vehgroups.txt`; [K] `crates/opts-world-load/src/traffic_variant/groups.rs:89` (`read_groups`) |
| `unsched_trafficdens.txt` | Per-group factor and day curve | [K] `groups.rs:89-100` |
| tile `[rule] trafficdensity` | Density per lane for each group (flag = group index) | [K] `crates/opts-omsi-map/src/formats/map/tile/rules.rs:25`; [K] `crates/opts-traffic-lanes/src/graph/lane_rules.rs:12` |

The 2026-10-26 change ([ai-traffic.md](../../src/architecture/ai-traffic.md), line 217) lists `Polizei`, `RTW` and `Feuerwehr` as groups that now drive. The corpus-level census in [ai-vehicle-config](../../src/meta/ai-vehicle-config-2026-10-14.md), line 135, is superseded, as OPTS-054 says.

### 2.2 How groups spawn, and whether density applies

- **Pool membership.** `participating()` (`crates/opts-world-load/src/traffic_variant/groups.rs:54`) takes every group that `unsched_vehgroups.txt` lists and `ailists.cfg` defines. Its doc comment says this holds "whatever its default density" (`groups.rs:51-53`). A group with default `0` is in the pool but gets no weight unless a rule gives it density. Fallback to `NormalCars` only if nothing is usable (`groups.rs:66-75`).
- **Stale line.** [ai-traffic.md](../../src/architecture/ai-traffic.md), line 235, says the pool "takes every group that `unsched_vehgroups.txt` gives a default density of 1 or more". The code does not filter by default density. See "Follow-ups".
- **Density.** Each group's time factor is its `unsched_trafficdens.txt` factor times its curve for the hour and day, or the map's `[trafficdensity_road]` curve if it has no entry (`crates/opts-world-load/src/traffic/variants/lanes.rs:9-16`, `time_factor`). The road curve is fed from `job.manifest.traffic_density_road` (`crates/opts-world-load/src/traffic/variants.rs:42`).
- **Lane weight.** Lane metres inside the spawn disc are weighted by the group's density on each lane (`lanes.rs:19-47`, `group_lane_metres`, using `lane.rules.density.for_group`, line 46).
- **Choice.** `density_plan` (`crates/opts-world-load/src/traffic/spawn/density.rs:27`) sets per-group deficits. `pick_slot` (`crates/opts-world-load/src/traffic/variants/slot.rs:8-15`) picks a group below target, weighted by its deficit, then a vehicle by its weight.

So emergency groups use the same path as `NormalCars`. No per-group exclusion was found. This is code reading (❓ until run): spawning and driving on a map were not observed. The check in OPTS-054 step 2 is still open.

### 2.3 How `TrafficPriority` and `TrafficPriorityWarningNeeded` are read and written

- **Declared.** Two rows of the cab table: `trafficpriority` (unit `code`, source `Traffic`, shared, not live) at `crates/opts-sim/src/script/inputs/table/cab.rs:49-55`, and `trafficprioritywarningneeded` (`0/1`, source `Traffic`, not live) at `cab.rs:57-63`.
- **Source.** `Source::Traffic` is documented as "Traffic rules (priority)" (`crates/opts-sim/src/script/inputs/schema.rs:26-27`). No variant of any system produces it. `grep` for `TrafficPriority` and `trafficpriority` over `crates`, `docs/src` and `docs/dev` finds only the two table rows, the variable reference, the M-0049 checkbox, M-0173 and the issue.
- **Host.** The host feed (`crates/opts-sim/src/script/inputs/host.rs:44-`) has an arm for `coll_energy` but none for either priority name.
- **Plan.** Rows that no script owns and that are not live are "zero-fed": `plan.zero_fed()` (`crates/opts-sim/src/script/inputs/plan/query.rs:29-33`). So the script reads an accepted `0`. A script may write its own value (`shared`).
- **Tests.** `crates/opts-sim/src/script/inputs/tests.rs:41` asserts that `coll_energy` is zero-fed. No test covers the priority rows.
- **Docs.** [bus-script-integration](../../src/meta/bus-script-integration-2026-10-14.md), line 46, lists `TrafficPriority*` as "Not fed". [ai-traffic.md](../../src/architecture/ai-traffic.md), line 56, says the engine provides the two variables for siren logic. That is a statement about the variable table ([predefined-variables.md](../../src/formats/text/vehicles/predefined-variables.md), lines 177 and 181, with counts over the corpus), not about OPTS code. Treat line 56 as unverified for OPTS.

Answer: **neither variable is read or written by OPTS code. The siren logic is not implemented.**

### 2.4 Is the siren item open, and in which card?

- [M-0049](../../src/roadmap/phase-4/M-0049.md), line 67, Phase E: `- [ ] TrafficPriority for emergency vehicles.` Unchecked. **Open, in M-0049.**
- [M-0111](../../src/roadmap/phase-11/M-0111.md) has no siren or priority item. Its open items are the lateral leader search, overtaking, barriers, red running, and the before and after measurements.
- [M-0173](../../src/roadmap/phase-18/M-0173.md), line 10, says M-0111 is "the `TrafficPriority` item of M-0049". Line 24 asks whether the item belongs in M-0173 or M-0111. The first statement does not match M-0111. **Follow-up for M-0173 and the issue text.**

Proposal (for the owner): keep the item in M-0049 Phase E, since it is the traffic planner that must set the flag. Name the flag's producer and its source group in M-0173. Reason: M-0049 is the milestone that already owns the AI emergency groups and the Phase E script work. This is a recommendation, not a decision.

## 3. OPTS-054: public rules for blue light and siren

Sources: German Wikipedia articles, fetched through `curl` (cached HTML under `target/research-scratch/iss044-054/`). The gesetze-im-internet.de host did not resolve in this session, so the StVO text itself was not read. Every rule below is marked by how it was read.

| Rule | What it says (paraphrase) | How read |
| :--- | :--- | :--- |
| §11(2) StVO (Rettungsgasse) | Since 2016, on motorways and rural roads with at least two lanes per direction, vehicles at walking pace or standing must form a free lane between the leftmost lane and the one beside it, for police and emergency vehicles. Walking pace is taken as up to about 7 km/h, per the Bundesrat's 2017 explanation as quoted there. | fetched (de.wikipedia "Rettungsgasse", section "Regelung seit 2016" and "Verordnungsbegründung") |
| Multi-lane Kraftfahrstraßen (dual carriageways) | No duty to form a Rettungsgasse there. | fetched (same article, "Geltungsbereich") |
| §38 StVO (blue light and siren) | A vehicle with priority rights that uses blue light and siren tells others to clear the way at once ("sofort freie Bahn zu schaffen"). | fetched as a summary in the Rettungsgasse article. The §38 text was not retrieved. |
| §35(1) StVO (special rights) | Police, fire, civil defence and similar services may use special rights. The article lists them and says rescue service vehicles are included. | fetched ("Straßenverkehrs-Ordnung" article, §35 passage) |
| Use of special rights | The VwV to §35 says that where rules cannot be kept, blue flashing light with the siren should be shown. Special rights such as speeding or leaving the lane can also be used without them. | fetched (de.wikipedia "Einsatzhorn", note citing the VwV, and the sentence on special rights) |
| Sanctions | Fines for not clearing the way, and for not forming a Rettungsgasse, were raised with effect from 28 April 2020. | fetched ("Rettungsgasse", section "Sanktionierungen") |
| Liability case | An OLG Frankfurt judgment of 2016 (1 U 248/13) is quoted on the Rettungsgasse article: a car that changes lanes into a police car with blue light on the hard shoulder bears the sole liability. | fetched (as quoted there; not read in the judgment) |

Proposed priority rule for AI traffic (proposal, not decided):

1. **Flag.** A vehicle whose group is an emergency group and whose siren or blue light is on sets `TrafficPriority` to a non-zero code, and `TrafficPriorityWarningNeeded` to 1 while it is within a set distance behind other traffic. The code is for the planner, not the script. Both rows would then be live (`live = true`), which is the change the table needs.
2. **Yield.** AI vehicles within the emergency vehicle's lookahead yield: they leave their lane toward the free side (the existing lane-change logic, with a rule that the lane-change gap check ignores the lane the emergency vehicle is on), or they stop before the next junction. This follows §38 and §11(2) in a simplified form.
3. **Speed and lanes.** The emergency vehicle may exceed the lane limit and use the hard shoulder only while the flag is on. Without the flag it follows normal rules (the §35 special rights need the signals in practice).
4. **Junctions.** Other vehicles do not enter a conflict zone while an emergency vehicle is in it or approaching.
5. **Measurement.** Count yields per emergency pass, and check that no AI vehicle is stopped on the siren path for more than a stated time (for example 15 s; ❓ proposed, no data).

The rule is a design for the owner. It needs a test on one map (OPTS-054 step 2) and a negative control.

## 4. OPTS-044: the collisions page's "Not yet" list

The page's "Not yet" list ([collisions.md](../../src/simulation/collisions.md), line 33 to 35) names "Everything above; pedestrians; `[crashmode_pole]`". "Everything above" is the seven steps of the strategy section. Each is checked below against the code at `99709fa0`.

| # | Item | Built? | Code (file:line) | Proposal |
| :--- | :--- | :--- | :--- | :--- |
| 1 | AI traffic sees the player | Largely built | `publish_traffic_obstacles` (`crates/opts-world-load/src/collision/obstacles.rs:91`) builds one `Obstacle` per player box, head and followers, and calls `set_obstacles_with_parked` (line 131) → `TrafficWorld::set_obstacles` (`crates/opts-traffic/src/obstacles.rs:44`) → phantom agents (`add_phantoms`, line 84; `phantom`, line 143). Documented in [ai-traffic.md](../../src/architecture/ai-traffic.md), section "Vehicles outside the traffic (2026-10-19)". | Mark done in the collisions page. The part not built, "a hit stops the agent for a few seconds", has no code (❓ not found by search). Out of scope for OPTS-044: the phantom model already covers braking and lane change. |
| 2 | Contact events and `coll_energy` | Not built | `coll_energy` row, `crates/opts-sim/src/script/inputs/table/collision_mouse.rs:8-14` (source `Collision`, not live); host returns the field (`host.rs:44`); default `0.0` (`defaults.rs:40`); zero-fed (`tests.rs:41`). No `CollisionEvent` type in `crates`. `player_collisions` (`crates/opts-world-load/src/collision/player.rs:61`) emits no event. | In scope, as the first step: it is small and the prerequisite for items 3 and for any damage. The damage component is out of scope until a malfunction milestone exists. |
| 3 | Sound | Not built | No collision sound or impact code in the audio crates (search of `crates` for impact, crash, collision with audio or sound names: no hit). | Out of scope for OPTS-044. Put it in the audio milestone with item 2 as its input. |
| 4 | Trailers pushed | Built, untested | `player.rs:135` calls `push_part(&mut controller.sim, hit, …)`; `hit` is the part that was hit (`contact.rs:19-20`, `:51`). `push_part` in `crates/opts-world-load/src/collision/player/chain.rs:12-45` spreads the rest to the unit ahead (line 42). No test calls `push_part` (search of `crates` for `push_part` and chain push: only the three source files). | In scope as a test only: the item is done in code and the page and OPTS-044 are stale. See 4.8 for the test. The "pushed pose" prerequisite in the page is not needed, because `chain.rs` already moves the poses. |
| 5 | Protected collision meshes | Not built | `collision_bounds` returns `None` for unreadable or missing meshes (`crates/opts-world-load/src/collision/bounds.rs:19-20`); `register_object` skips them silently (`crates/opts-world-load/src/collision/register.rs:51-53`). No `[boundingbox]` fallback for objects (the only `[boundingbox]` in `collision` is the player's, `body.rs:9`). | In scope, with logging, if the owner wants fewer silent holes. Count first: how many protected objects are in the installed maps is not known here (❓). |
| 6 | Trees | Ghosts, as the page's rule says | `register_object` returns early when there is no collision mesh (`register.rs:44`). | Out of scope. Keep the page's rule ("ghost unless the map marks it solid"). Settling it needs an OMSI check, see "Still open". |
| 7 | Per-wheel kerb climbing and roll and pitch | Partly built | Pitch and roll of each unit come from four ground samples: `sample_consist_ground` (`crates/opts-game/src/in_game/omsi_world/ground_follow/sample.rs:13`, heights at line 35) → `apply_ground`. Blocking is still by footprint: `ground_step` samples 12 outline points against a 0.3 m step (`crates/opts-world-load/src/collision/player/contact.rs:62-92`). | Out of scope for OPTS-044. It is suspension and ground work (M-0124 and M-0025 territory). Do not reopen it here. |
| — | Pedestrians | Not built | No collision code refers to pedestrians (`crates/opts-world-load/src/collision/`); pedestrian spawning is in `crates/opts-world-load/src/pedestrians/`, scaled by `[trafficdensity_passenger]` (`pedestrians/systems/spawn.rs:106-113`). | Out of scope. A separate milestone: a walker model and a contact rule are needed. |
| — | `[crashmode_pole]` | Parsed only | Parsed into `crashmode_pole: Option<(f32, f32)>` (`crates/opts-omsi-scenery/src/formats/scenery/sco/object/properties.rs:76-88`, `record.rs:74`); no runtime reader found in `opts-world-load`, `opts-sim` or `opts-game`. The format page says its parameters are "Open" (`docs/src/formats/text/sco.md`, Q-SCO-008, line 600). | Out of scope, with the reason "parameter semantics not known" (Q-SCO-008). |

Stale claims in the collisions page that the table exposes: line 13 says AI vehicles "do not react yet" (AI reaction to the player is built, item 1); line 28 says the push is on the head only (item 4).

### 4.8 How a push would spread along an articulated chain

Data (from the code, not from a test):

- Each following unit is a `TrailerKinematics` (`crates/opts-sim/src/vehicle/trailer.rs:32`). Its origin is pinned to the hitch of the unit ahead: `hitch` (line 119), `place` (line 128). Its heading is limited to `±max_alpha` (`trailer.rs:92`; the cap is 3 rad).
- The articulation doc says the rear axle rolls without side slip, so the yaw comes from the leader's path (`docs/src/architecture/articulation.md`, item 3).

`push_part` (`chain.rs:12-45`) moves part `k` by a push `p` in four steps:

1. The unit's origin is moved toward `origin + p`. The change of bearing about the hitch is the turn (`chain.rs:26`).
2. The new heading is the leader's heading plus the turn, clamped to `±max_alpha` (`chain.rs:27`). The origin is then re-placed from the hitch.
3. The part of the push the joint did not take (`left = target - origin`, `chain.rs:33`) is passed to unit `k-1` by recursion (`chain.rs:42`). Below part 1 the recursion ends at the head.
4. The head (part 0) takes the push as a translation of `chassis.position` (`chain.rs:17-19`). Its heading is not changed by the push.

What this means:

- A push on a trailer can only turn it about its hitch, by at most its joint limit. The rest is passed forward. So the spread reaches the head through the joints, and the head moves sideways or forward without turning.
- A push that is longitudinal to the trailer turns nothing and goes straight through to the head.
- `SPREAD_MIN_M` (`crates/opts-world-load/src/collision/player.rs:28`, 1e-4 m) stops recursion for tiny pushes.
- Known limit: the head does not yaw from a push on its trailers. A real hit on the side of a trailer would also turn the head. This is a modelling choice to decide, not a bug found by reading.

Test to give the push its own test (OPTS-044 work step 3):

- Setup: a two-unit articulated chain, in the headless harness used by `crates/opts-bevy/tests/articulation/` (not run here).
- Action: a push of 0.3 m sideways on unit 1 through `push_part`.
- Assertions: the unit's origin moves; the head's position moves; `|alpha| <= max_alpha` after the step; the sum of moved distances is the push within 1 cm.
- Negative control: call `push_part` with part 0 only (the old behaviour), and the unit origin must not move. The test must then fail.

## 5. Public literature: standing-passenger fall thresholds

All numbers below come from search snippets. No page was fetched: the PMC and Frontiers hosts and the UCL repository did not resolve in this session. Each snippet names its authors. The 0.9 m/s² and 0.32 g figures come from snippets that did not name their source, so they are unattributed.

| Value | Meaning (as stated in the snippet) | Source named | How read |
| :--- | :--- | :--- | :--- |
| 0.9 m/s² | Free-standing passenger withstands up to this (London bus study) | none named in the snippet | snippet |
| 2.0 m/s² | Passengers holding a handrail are likely to avoid falling below this | London bus study (snippet) | snippet |
| 2.0 m/s² | Limit within which standing passengers can keep balance only when holding a handrail | Karekla and Tyler, citing Dorn (1998) and Vuchic (1981) | snippet (secondary) |
| 1.0 to 1.5 m/s² | Comfortable gait and balance without a handrail on a bus | Karekla and Fang (2021), as cited by Krašna et al. (2021) | snippet (secondary) |
| 1.0 m/s² and 2.5 m/s² | Sled test with standing volunteers (13 men, 11 women, mean age 33.8): 1.0 m/s² pulse recovered without stepping, 2.5 m/s² did not | Krašna et al. (2021), Frontiers in Bioengineering and Biotechnology, doi 10.3389/fbioe.2021.680883 | snippet |
| 1.2 to 3.0 m/s² | Typical normal bus braking | Kühn (2013); Kirchner et al. (2014); Schubert et al. (2017), as cited by Krašna et al. | snippet (secondary) |
| 0.32 g and 0.15 g | City bus maximum deceleration of 0.32 g in driving-recorder data, against a 0.15 g threshold for a passenger holding the handle | Korean fleet study (not named in the snippet) | snippet |

Conversion (inference, g = 9.81 m/s²): 0.15 g is 1.5 m/s² and 0.32 g is 3.1 m/s².

Proposed trigger for "passengers want to leave" in [M-0171](../../src/roadmap/phase-18/M-0171.md) (proposal):

- **Stand-up fall risk.** Standing passengers are at risk when the measured deceleration of the bus exceeds 2.0 m/s² (handrail limit, snippet), and they cannot keep balance above 2.5 m/s² (sled result, snippet). Use the physics value from `Source::Physics`, not the collision energy, which is zero-fed.
- **Want to leave.** After a collision contact (item 2 of OPTS-044, once built), or after a stop with deceleration above 2.0 m/s², passengers who are standing set a "disturbed" state for a fixed time. This is a proposal. The owner should choose the numbers. The thresholds above are from snippets and are not verified against OMSI.
- **Measurement.** The OPTS physics already gives deceleration per step. Count the frames above each threshold in a headless run of a scripted stop, with and without passengers. Not run here.

## Still open

| Question | Who or what can settle it | Exact next step |
| :--- | :--- | :--- |
| Does `global.cfg` control roaming or service vehicles in OMSI? | An OMSI test, or a full corpus re-count that includes all keys | Re-run the keyword census (`scripts/install_counts.py`-style) over the installed `global.cfg` files, and in OMSI open a map and remove or change each candidate key in a copy. Owner or a machine with OMSI. |
| Do the emergency groups spawn and drive on one map? (OPTS-054 step 2) | A run of the game on one map with `--traffic N`, and the F10 panel | Load a map with `Polizei`/`RTW` in `unsched_vehgroups.txt`; record which groups appear in traffic counts over 10 minutes. Needs the game lock and a GPU. |
| Siren priority rule: which card holds it | Owner | Owner decides between M-0049 Phase E and M-0173; M-0173 text to be corrected. |
| §38 StVO text and §35 text | gesetze-im-internet.de, once the session allows the host | Fetch §§ 35, 38 and 11 and replace the paraphrases in section 3. |
| Standing-passenger thresholds | Full texts of Krašna et al. (2021), Karekla and Fang (2021), and the London study | Allow pmc.ncbi.nlm.nih.gov and frontiersin.org; read the threshold sections. |
| Are trees solid in OMSI? | OMSI behaviour test on a tree | Drive a bus into a tree on one map; record. Owner or OMSI machine. |
| Are protected collision meshes common in installed maps? | Corpus count | Count `[collision_mesh]` objects that `collision_bounds` returns `None` for, over installed maps. |
| Does the head yaw from a push on a trailer in the game? | A test on the chain push (section 4.8) | Write the test; run it with `--no-fail-fast` in the worktree. |

## Follow-ups for other files

- [collisions.md](../../src/simulation/collisions.md), line 13: "the AI agent is kinematic and does not react yet" is stale. Phantom agents exist (`crates/opts-traffic/src/obstacles.rs:84`).
- [collisions.md](../../src/simulation/collisions.md), line 28: "`player_collisions` currently pushes the head only" is stale. `push_part` spreads along the chain (`crates/opts-world-load/src/collision/player/chain.rs:12-45`). The test is missing.
- [collisions.md](../../src/simulation/collisions.md), line 26 and the strategy items: item 1 is largely built; item 4 is built.
- [OPTS-044](../../planning/issues/tasks/OPTS-044-collision-response-beyond-first-version.md), line 15: "pushes the head of a bus or trailer only" is stale for the same reason.
- [ai-traffic.md](../../src/architecture/ai-traffic.md), line 235: "takes every group that `unsched_vehgroups.txt` gives a default density of 1 or more" contradicts `groups.rs:51-53`.
- [ai-traffic.md](../../src/architecture/ai-traffic.md), line 56: "Emergency vehicles additionally read engine-provided `TrafficPriority`" is a format statement, not code. Not implemented.
- [M-0173](../../src/roadmap/phase-18/M-0173.md), line 10: "M-0111 (traffic depth, the `TrafficPriority` item of M-0049)" is wrong: M-0111 has no such item.
- [M-0049](../../src/roadmap/phase-4/M-0049.md), line 67: the siren item is open and belongs in Phase E.
- [global-cfg.md](../../src/formats/map/global-cfg.md): the keyword table is correct for the parser; add a sentence that no roaming or service key exists in the parser or the 46-file census.
- [predefined-variables.md](../../src/formats/text/vehicles/predefined-variables.md), lines 177 and 181: counts only; no note that OPTS does not feed them.

## Sources

| ID | Title | URL | How read | Accessed 2026-12-23 |
| :--- | :--- | :--- | :--- | :--- |
| S1 | Rettungsgasse, German Wikipedia | https://de.wikipedia.org/wiki/Rettungsgasse | fetched (curl; cached HTML in `target/research-scratch/iss044-054/`) | 2026-12-23 |
| S2 | Straßenverkehrs-Ordnung, German Wikipedia | https://de.wikipedia.org/wiki/Straßenverkehrs-Ordnung | fetched (curl; only the §35 passage used) | 2026-12-23 |
| S3 | Einsatzhorn, German Wikipedia | https://de.wikipedia.org/wiki/Einsatzhorn | fetched (curl) | 2026-12-23 |
| S4 | Sonderrechte im Straßenverkehr, German Wikipedia | https://de.wikipedia.org/wiki/Sonderrechte_im_Straßenverkehr | fetched (curl; no usable passage) | 2026-12-23 |
| S5 | StVO §§ 11, 35, 38 | https://www.gesetze-im-internet.de/stvo_2013/ | not read: host did not resolve | 2026-12-23 |
| S6 | Krašna et al. (2021), Frontiers in Bioengineering and Biotechnology, doi 10.3389/fbioe.2021.680883 | https://www.frontiersin.org/articles/10.3389/fbioe.2021.680883 | snippet (search result; page host did not resolve) | 2026-12-23 |
| S7 | Standing-passenger balance article (title not read) | https://pmc.ncbi.nlm.nih.gov/articles/PMC8343014 | snippet (search result only; host did not resolve) | 2026-12-23 |
| S8 | Karekla and Tyler, bus passenger balance (UCL repository) | https://discovery.ucl.ac.uk/10059218/ | snippet (search result; host did not resolve) | 2026-12-23 |
| S9 | Korean city bus deceleration study (driving recorder) | not identified | snippet (search result, unnamed) | 2026-12-23 |
