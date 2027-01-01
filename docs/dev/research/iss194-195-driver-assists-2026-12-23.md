# OPTS-194 and OPTS-195: Tempomat (speed hold) and Spurhalteassistent (lane keeping)

| Item | Value |
| :--- | :--- |
| Issue(s) | [OPTS-194](../../planning/issues/tasks/OPTS-194-tempomat-hold-speed.md), [OPTS-195](../../planning/issues/tasks/OPTS-195-spurhalteassistent-lane-keeping.md) |
| Date | 2026-12-23 |
| Base commit | `99709fa0` |
| Scope | Desk research: repository and public sources. No build, no game run, no OMSI installation. |
| Status | Research; proposals need the owner's decision |

Tags: **[K]** code fact at the commit above (file and line opened). **[D]** a claim from a repository doc, not checked against an OMSI install (none is available here). 🌐 public literature, fetched. 📚 community fact. ❓ unverified or from general knowledge.

## 1. Summary

### OPTS-194 (Tempomat)

| Question | Answer | Confidence | Evidence section |
| :--- | :--- | :---: | :---: |
| Is `t` free? | **No.** `T` is the default of the rebindable action `ticket` (`ticket_give`), on buses and on rail. Plain `T` is not in `OPTS_RESERVED_KEYS`, so OMSI's ticket trigger still fires on it. | high | 2.1 |
| Speed range (owner Q1) | Not answered by any public source retrieved. Proposed: engage from 20 km/h up to the vehicle's limit. | low | 3.1 |
| Cancel conditions (Q2) | Not answered by a fetched source. Proposed: service brake and a second `t` cancel; throttle overrides but does not cancel. | low | 3.2 |
| Downhill (Q3) | Public snippets describe a "Bremsomat" that uses engine brake, then retarder, then service brake, to hold a set speed downhill. Proposed: retarder first, service brake only after it. | medium on the behaviour, low on the bus detail | 3.3 |
| HUD and saving (Q4) | No HUD or save code for a hold exists. Proposed: a small lamp; state not saved, off at each start. | medium | 3.4 |
| Where a hold would act | `crates/opts-bevy/src/vehicle_sim/input.rs:85-108` writes the pedal values that both the scripted and the built-in drive read. Mouse, pad and remote writers run after it and would overwrite a hold. | high | 4 |

### OPTS-195 (Spurhalteassistent)

| Question | Answer | Confidence | Evidence section |
| :--- | :--- | :---: | :---: |
| Which lane width does OPTS know (1a)? | **The premise is wrong.** A `[path]` record has a width field (4th value in `.sli`, 10th value in `.sco` path records). It is parsed and copied into the lane graph, but nothing in `opts-traffic-lanes` reads it. | high | 2.2 |
| Standard lane widths | German rule sets give 2.75 m to 3.75 m per lane (Wikipedia, citing the rule sets). The RASt 06 value itself was not retrieved. | medium | 5.1 |
| Bus body width | Legal maximum width 2.55 m (2.60 m in special cases), StVZO § 32. MAN GN92 body 2.55 m in OPTS docs. | medium (StVZO via secondary source) | 5.2 |
| Lane centre (Q1) | The spline centre line offset by `offset_x` is the lane centre in OPTS (`crates/opts-traffic/src/source/segments.rs:40`). | high | 2.3 |
| Activation speed and override (Q2, Q3) | Public texts not retrieved. UNECE R130 (LDWS) does not oblige heavy vehicles below 60 km/h (secondary). R79 driver override: one search snippet. | low | 5.3 |
| How AI measures lateral offset | It does not measure it. AI agents sit on the centre line; `lateral` is non-zero only during a lane change. | high | 6.1 |
| Junctions with several candidates | The player-side matcher scores candidates within 15 m by lateral distance, heading, course and successor bonuses. It is used only by the minimap, not by any steering code. | high | 6.2 |

## 2. Repository facts that both issues depend on

### 2.1 The `t` key (OPTS-194 Q5)

- The key itself is a valid name: `KeyCode::KeyT` is in the letter table of the control protocol key registry (`crates/opts-bevy/src/control/keys/tables.rs:25`, [K]). The DirectInput scan row also lists it (`crates/opts-bevy/src/vehicle_triggers/bindings/rows.rs:11`, [K]); that table maps scan codes, it binds nothing.
- The vehicle key action table binds it: `action!("ticket", "ticket_give", "T", false)` (`crates/opts-game/src/vehicle_keys/table.rs:118`, [K]). The default is OMSI's (`docs/src/simulation/vehicle-keys.md:59`, [D]; `docs/src/formats/text/engine-config.md:31`, [D], which ties `ticket_give` to `T` with modifier 0).
- The same key is the rail default: `controls.rail.ticket` = `T` (`docs/src/reference/settings.md:169`, [D]). The rail action catalogue has no `T` (`crates/opts-bevy/src/action_keys/catalog.rs:67-84`, [K]).
- Conflicts: a new binding to `T` is refused, because `conflict()` rejects a chord another action of the same scope uses (`crates/opts-game/src/vehicle_keys/conflict.rs:24-41`, [K]).
- OMSI triggers: only reserved keys are dropped from OMSI's `[vehicles]` bindings (`crates/opts-bevy/src/vehicle_triggers/keys.rs:53-60`, [K]). `KeyT` is not in `OPTS_RESERVED_KEYS` (`crates/opts-bevy/src/vehicle_triggers/bindings.rs:12-47`, [K]). So on a bus, pressing `T` still raises `ticket_give`.
- Free letters in OPTS (not in the reserved list, not a default of a vehicle action, not in the action catalogue): A, C, I, J, K, O, U, V, Y. Checked against `crates/opts-bevy/src/action_keys/catalog.rs:67-127`, `crates/opts-game/src/vehicle_keys/table.rs:30-120` and `bindings.rs:9-11`. **Not checked:** OMSI's own `keyboard.cfg` bindings in an installation, which the repo does not contain. `vehicle_keys.rs:8-9` says the other `keyboard.cfg` vehicle bindings "stay as the installation has them", so a key free in OPTS may still be bound by OMSI.

### 2.2 The width field of a path (OPTS-195 Q1a)

The issue says no width was found. That is wrong: the field exists.

| Where | What it says | Ref |
| :--- | :--- | :--- |
| `.sli` `[path]`, parameter 4 | "Lane width (lets traffic and pedestrians evade)." | `docs/src/formats/text/sli.md:195` [D] |
| `.sco` `[path]`, parameter 10 | "Lane width in metres (the corpus favours `2.5`)." | `docs/src/formats/text/sco.md:439` [D] |
| Parser, `.sli` | `parse_f32(&block.parameters[3], "path width", …)` | `crates/opts-omsi-scenery/src/formats/scenery/sli/parse/profile.rs:57` [K] |
| Struct, `.sli` | `pub width: f32` with the doc "Evading lane width in meters." | `crates/opts-omsi-scenery/src/formats/scenery/sli.rs:68-69` [K] |
| Parser, `.sco` | `parse_f32(&params[9], "path width", …)` into `width_m` | `crates/opts-omsi-scenery/src/formats/scenery/sco/traffic/geometry.rs:22,34` [K] |
| Lane graph input | `width: f64::from(p.width)` | `crates/opts-traffic/src/source/segments.rs:45` [K] |
| Lane struct | `pub width: f64` "Lane width in metres." | `crates/opts-traffic-lanes/src/graph/lane.rs:16-17` [K] |
| Copy | `width: s.width` | `crates/opts-traffic-lanes/src/graph/build.rs:31` [K] |
| World load copy | `width: segment.width` | `crates/opts-world-load/src/traffic/state.rs:159` [K] |

- Nothing in `crates/opts-traffic-lanes` reads `width` after the copy (grep of `.width` in that crate finds only `build.rs:31`, and the struct's own default at `segment.rs:45` is a test helper). The traffic code reads the width only for obstacle footprints of other objects, not for lanes (`crates/opts-traffic/src/obstacles.rs:22,67`, [K]).
- The docs and the code disagree on the meaning: the `.sli` doc says "lane width", the code comment says "evading lane width". Whether the value is the full width of a drive lane is **not verified** here. Evidence for full width: the docs' counts (`docs/src/simulation/lane-kinds.md:27`, [D]) show `1.0` for a bus-only guideway (`ÖPNV_BOT.sli`) and `3.0` and `3.5` as common values, which fit full widths. These counts are from the repo's corpus census, not re-run here.

### 2.3 The lane centre (OPTS-195 Q1)

- A spline's lanes are the spline centre line offset sideways by `offset_x`, mirrored for mirrored splines: `let geometry = centre.offset(mirror * f64::from(p.offset_x));` (`crates/opts-traffic/src/source/segments.rs:40`, [K]).
- The lane's direction is given by the path's direction value (`segments.rs:46-50`, [K]).
- A `[path]` of direction `2` becomes two directed lanes on the same centre line; opposing lanes are told apart only by offset (`docs/src/architecture/ai-traffic.md:91`, [D]).

## 3. OPTS-194: Tempomat, proposals for the owner's questions

Public sources found: patent snippets (EP1013521, EP0656276, EP1879778, EP0656290), a Kamaz truck manual page (manualslib), a Voith retarder product page, an auto magazine article and a forum thread. All were read as search snippets only; the fetches of Voith, ZF and the magazine failed (host did not resolve). No fetched text covers city buses.

### 3.1 Engagement speed range (Q1)

- Not found. Searches for city-bus and coach cruise control speed limits returned no usable figure.
- **Proposed:** engage from 20 km/h up to the lower of the bus's own limit and the posted limit; below 20 km/h the key does nothing and shows a toast. Reason: holding a speed at walking pace is creep control at a stop approach, and it would fight the driver's stop-and-go. Confidence low; the number needs a public source or the owner's choice.
- ❓ General knowledge: passenger-car cruise systems usually engage from a few tens of km/h. This is not checked for buses.

### 3.2 Cancel conditions (Q2)

- Not found in a fetched source. One forum snippet says cruise control uses engine brake up to a point and service brake on steeper descents; a forum is low reliability (📚 at best).
- **Proposed:** (a) service brake above a small threshold cancels; (b) a second `t` cancels; (c) throttle does not cancel but overrides while held, and the hold resumes at the set speed on release; (d) gear to neutral or reverse, or the parking brake, cancels. The pedal inputs that the hold must read are already separated in code: `crates/opts-bevy/src/vehicle_sim/input.rs:92-108` ([K]).

### 3.3 Downhill (Q3)

- 📚 Patent snippets describe a Bremsomat that engages engine brake, retarder and service brake in sequence to keep a driver-set speed downhill (EP1013521, paragraph cited in the snippet). Another patent snippet says a retarder constant-speed mode can overshoot on steep grades (EP1879778).
- 📚 Kamaz manual snippet: Bremsomat is a downhill speed hold; on a ZF braking step lever it works only in step B. The function depends on the vehicle.
- 📚 Voith snippet: a retarder function ("v-konstant") holds a driver-chosen speed on descents; Voith water retarders are named for Mercedes-Benz and Setra coaches (snippet only).
- **Proposed:** on a descent, first raise the retarder stage, then the service brake only when the retarder is at its top stage and the speed still rises. Retarder stages exist in the model: `VehicleInputs::retarder_stage` (`crates/opts-sim/src/vehicle/inputs.rs:31`, [K]) and 500 N·m per stage (`crates/opts-sim/src/vehicle/drivetrain/step.rs:64`, [K]). **No key sets it today**: the only writers are session restore (`crates/opts-game/src/session_vehicles/state.rs:70`, [K]) and the state read (`session_vehicles/state.rs:36`, [K]). Scripted drive does not use this field either: OMSI's own retarder script drives `M_Wheel` (`docs/src/simulation/vehicle-functions.md:63-67`, [D]).

### 3.4 HUD and saved state (Q4)

- No HUD or settings code for a hold was found. The minimap "cruise radius" is an unrelated zoom term (`docs/src/architecture/minimap.md:29`, [D]).
- **Proposed:** a small lamp on the bus HUD while the hold is active; the state is not saved, and it starts off in each run. Reason: a runtime driver state, and it matches the default-off behaviour in R79 (snippet, see 5.3).

### 3.5 OMSI cruise triggers in the corpus

- The corpus identifier list names OMSI cruise triggers: `cruise_plus`, `cruise_minus`, `cruise_toggle` (`docs/src/formats/text/vehicles/event-identifiers.txt:3234-3239`, [D]), `cp_cruise_plus/minus` (`:1470-1475`), `c2_cp_bt_lenkrad_tempomat` (`:939`) and `tempomat_set_up`, `tempomat_set_down`, `tempomat_memo`, `tempomat_sw` (`:7645-7655`). The list is a name census of 2026-11-24 (`docs/src/formats/text/vehicles/events.md:196`, [D]).
- **Not known:** which vehicles bind these names, and to which key. The repo has no `keyboard.cfg` binding for them. This is the best lead for the owner's "`t` as OMSI's hold" question, and it needs the install (an open check).

## 4. OPTS-194: where a hold would act

Two drive paths read the player's pedal values. I read "scripted drive" as a vehicle whose `.osc` scripts write `M_Wheel`, and "kinematic drive" as the built-in drivetrain with no scripted torque. The AI kinematic model (`crates/opts-kinematic/src/lib.rs:1`, [K]; `crates/opts-scripted-drive/src/lib.rs:11`, [K]) drives AI vehicles, not the player, and is not part of this path.

| Step | Where | What it does |
| :--- | :--- | :--- |
| 1. Keys to pedals | `crates/opts-bevy/src/vehicle_sim/input.rs:85-108` | Writes throttle and service brake with rates; the only keyboard writer of `set_throttle` and `set_service_brake`. |
| 2. Other writers | `vehicle_sim/input.rs:60, 79` (remote), `crates/opts-bevy/src/mouse_driving.rs:152-164`, `crates/opts-bevy/src/gamepad_input/systems.rs:67-69`, `crates/opts-bevy/src/vehicle_sim/plugin.rs:21-44` (order) | Remote, mouse and pad run after the keyboard system and overwrite the pedal values. A hold must run last, or it gets its own override rule. |
| 3. Script feed (scripted drive) | `crates/opts-sim/src/script/inputs/host.rs:20` | The script variable `Throttle` is fed from `inputs.throttle()`. |
| 4. Script torque (scripted drive) | `crates/opts-bevy/src/vehicle_script/drive.rs:20-43`, `crates/opts-bevy/src/vehicle_script/drive/feed.rs:76`, `crates/opts-sim/src/vehicle/step.rs:80-83` | The script's `M_Wheel` is gated by `inputs.throttle() > 0.001` (`step.rs:10`). A hold on throttle therefore reaches the script's torque. |
| 5. Built-in drivetrain | `crates/opts-sim/src/vehicle/drivetrain/step.rs:46-74` | Tractive force from `inputs`; braking from service brake and retarder stage. |
| 6. Physics tick | `crates/opts-bevy/src/vehicle_sim/plugin.rs:20`, `crates/opts-bevy/src/vehicle_sim/sync.rs:9-17` | Fixed-step physics reads the inputs written in the Update system. |

**Proposed hook:** a small hold controller (a function of set speed, actual forward speed and the cancel state) that writes `set_throttle` and `set_service_brake`, placed after step 2 so it wins, or with an explicit override rule. It would live in `crates/opts-bevy/src/vehicle_sim/` (new module), so that `input.rs` stays under 150 code lines. Read the speed from `VehicleController::forward_speed_km_h` (`crates/opts-bevy/src/vehicle_sim/controller.rs:130`, [K]).

## 5. OPTS-195: public standards and regulations

### 5.1 Lane widths (Q1a)

| Value | Source | How read | Tag |
| :--- | :--- | :--- | :--- |
| Lanes vary between 2.75 m and 3.75 m in German rule sets, depending on design speed and space. Narrower in building sites and traffic-calmed areas. | de.wikipedia "Fahrstreifen" | fetched (curl, 2026-12-23) | 📚 secondary |
| RASt 06 bus-lane width | FGSV RASt 06 | not retrieved (a scribd copy appears in search; no text read) | ❓ open |
| Minimum 3.50 m next to entry and median islands (Brandenburg, adopting RASt 06) | Brandenburg administrative regulation | snippet only | 📚 |
| Bus station driving and stopping lanes not below 3.50 m (Austria) | wandernundmehr.at FAQ | snippet only | 📚 (not German) |

- **Proposed default for OPTS:** use the `[path]` width when present. If the owner decides the width is full lane width, the default for a missing width is 3.0 m (within the German range). The current code default is 2.5 m in the test helper only (`segment.rs:45`, [K]) and no runtime default for a missing width was found.

### 5.2 Bus body width

- Legal maximum width of a vehicle: 2.55 m, 2.60 m in special cases (de.wikipedia "Fahrstreifen", fetched). The article cites the European harmonisation.
- StVZO § 32 (gesetze-im-internet) was not fetched: the host did not resolve. A search snippet gives 2.55 m as the general width limit and 18.75 m as the limit for articulated buses (§ 32 para. 3 no. 4). **Snippet only.**
- OPTS data: the MAN GN92 primary `[boundingbox]` width is 2.472 m, and the body is 2.55 m (`docs/src/formats/text/vehicles/bus.md:330`, [D]). The player's collision box is taken from that `[boundingbox]` (`docs/src/simulation/collisions.md:11`, [D]; `crates/opts-world-load/src/collision/obstacles.rs:127`, [K]).
- The `.bus` width is the reliable value for the bus itself. A lateral error check should use the body width from the `.bus`, not the 2.55 m legal figure.

### 5.3 Lane keeping: activation speed and override

- 🌐 UNECE R130 (LDWS), via the en.wikipedia article (fetched): "UNECE regulation 130 does not require LDWS of heavy vehicles to work under 60 km/h or to work in a curve with a radius lower than 250 meters." This is a warning system, not steering, and the statement is secondary: the regulation text was not read.
- 🌐 UNECE R79 (steering), search snippets only (the marklines and globalautoregs pages did not load):
  - Category A (ACSF) operates at no more than 10 km/h (snippet).
  - Category B1 is default off at each engine start (snippet).
  - Driver can override at any time by deliberate action; a 2020 GRVA document cites R79 § 5.1.6 (snippet via a GRVA document list).
  - The B1 centring speed threshold was **not found**.
- ❓ General knowledge, not checked: R79 Category B1 lane centring is limited to a speed band; the exact band is in the regulation.
- **Proposed:** activation not below 60 km/h for coaches (the R130 threshold quoted above, used as a reading, not as a rule), and no speed limit for city buses, which are slower. Reason: a city bus rarely drives 60 km/h, so the owner's use case needs the owner's choice. Override: steering input above a threshold hands control back and disables the assist until re-enabled by the driver; brake cancels.

## 6. OPTS-195: how AI and the player match lanes today

### 6.1 AI traffic: no lateral measure

- An agent is spawned at `lateral: 0.0` (`crates/opts-traffic/src/agent/world/spawn.rs:44`, [K]). The field `lateral` is "non-zero while a lane change is still being driven" (`crates/opts-traffic/src/agent.rs:92-94`, [K]).
- A lane change sets it to the start offset and glides it to zero with a smoothstep (`agent.rs:201-221`, [K]). The pose adds it to the axle (`crates/opts-traffic/src/agent/axles.rs:27`, [K]).
- So AI driving is centre-line by construction. There is no error signal to steer against. A steering assist for the player would need its own cross-track measurement.
- The docs say AI uses lanes for "Reset on road" (`docs/dev/issues/OPTS-195-spurhalteassistent-lane-keeping.md:16`). That is wrong: Reset on road is a player feature that uses `session_vehicles/road_reset.rs` and the nearest road lane within 60 m (`docs/src/architecture/session-vehicles.md:62`, [D]; `docs/src/reference/control-protocol.md:503`, [D]).

### 6.2 Player-side matching and junctions

- `lanes_near` gives, for each lane within a radius, the distance to its nearest sample, sampled every 1 m along the lane (`crates/opts-traffic-lanes/src/graph/locate.rs:26-80`, [K]). The distance is unsigned and not a perpendicular cross-track error.
- `LaneMatcher::update` scores candidates: lateral distance + 3.0 m per radian of heading difference, with bonuses of 3.0 m (course) and 2.0 m (successor); lanes more than 60° off heading are dropped; a challenger must beat the current lane by 1.5 m on two updates (`crates/opts-traffic-lanes/src/graph/locate/matcher.rs:30-37, 100-116`, [K]). The comment says these are the design's first values, not calibrated against OMSI (`matcher.rs:6`, [K]).
- Junctions: the candidates of a junction are the lanes within 15 m. The matcher uses only geometry and course; a junction lane is flagged `junction` and vehicles do not change lanes on it (`crates/opts-traffic-lanes/src/graph/segment.rs:28-30`, [K]). Ties go to the lower lane id (`matcher.rs:119-121`, [K]).
- The matcher is used only by the minimap course display (`crates/opts-game/src/hud/minimap/mod.rs:29, 82`, [K]), not by any steering code. The design is in `docs/src/architecture/minimap-path-recognition.md:75-76` ([D]).
- Open: a lane-keeping target at a junction is the lane the bus will drive next, which depends on the route, not on geometry. No code gives the route-based lane at a junction for the player.

## 7. Draft acceptance criteria (proposed, not owner-confirmed)

### OPTS-194

1. On a level road, `t` at a speed inside the range holds it within 0.5 km/h after 10 s of simulated time (existing draft; the 0.5 km/h figure is the owner's, not sourced).
2. The service brake, a second `t`, and gear to neutral each cancel. Throttle overrides and the hold resumes at the set speed on release.
3. Below the engage speed, `t` does nothing.
4. Headless test: engage, hold, brake cancel, `t` cancel, throttle override. The test runs against both scripted and built-in drive.
5. `t` is refused while `ticket_give` holds it (`conflict()` already does this), unless the owner moves the ticket action first.
6. Structure audit passes (`scripts/structure_audit.py`).

### OPTS-195

1. The lane for the assist is the lane matched by `LaneMatcher`, with a signed cross-track error from the lane centre computed per tick (new code; the existing distance is unsigned).
2. The assist is off by default and at each start; it is active only above the owner's activation speed.
3. Straight road: |cross-track error| stays within a bound set by the owner (proposed 0.25 m p95 after 10 s), with the body width from the `.bus` `[boundingbox]`.
4. Curve of radius above 250 m (proposed test): same bound.
5. Steering input above a threshold hands control back and switches the assist off; the next `t` or toggle re-enables it.
6. With the assist off, steering output is bit-identical to today (regression test).
7. The width used is the `[path]` width; a missing width falls back to 3.0 m (proposal) and is logged.

## Still open

| Question | Who or what can settle it | Exact next step |
| :--- | :--- | :--- |
| Engage speed range for city buses and coaches | Owner, or a public Setra, MAN, Mercedes or ZF operator manual | Fetch a manufacturer manual (host allowed in session) and quote the speed in the note. |
| Cancel conditions and throttle override | Owner (product choice); manual for the reference | Same manual; then decide in the issue. |
| Downhill behaviour of the bus's own Bremsomat or retarder | Bus manual; the bus `.osc` scripts (a retarder script exists, `vehicle-functions.md:63`) | Read the retarder section of the bus script (in the install) as the owner allows; record in own words (ADR-0002). |
| Whether `T` is bound to an OMSI cruise trigger in the installation | OMSI install (`keyboard.cfg`, vehicle `.osc`) | Scan `keyboard.cfg` for `cruise`, `tempomat` and key `T` on the install (count only, no script text). |
| Free key for a hold | OMSI install `keyboard.cfg` | Same scan for A, C, I, J, K, O, U, V, Y. |
| RASt 06 bus-lane and lane widths | FGSV RASt 06 (paid) | Owner buys or a library copies the table; record the value. |
| Meaning of `[path]` width: full or half, and its use | Corpus check with `lane_graph_audit` (no install here) | On the install, compare the width of a known two-way road with its marking. |
| StVZO § 32 text | gesetze-im-internet.de (host blocked here) | Fetch when the host is allowed. |
| R79 B1 speed band and override text; R130 LDWS text | UNECE texts (hosts blocked here) | Fetch the consolidated R79 and R130; quote the clause numbers. |
| Lane-keeping activation speed for city buses | Owner decision | Owner picks the value; the research proposes 60 km/h for coaches only. |
| Route-based lane at junctions for the player | Design work in `minimap-path-recognition.md` | Decide the route source before the assist can pick the next lane. |

## Follow-ups for other files

- `docs/dev/issues/OPTS-194-tempomat-hold-speed.md`, question 5: the answer is "not free". `T` is the default of `ticket` (`crates/opts-game/src/vehicle_keys/table.rs:118`).
- `docs/dev/issues/OPTS-195-spurhalteassistent-lane-keeping.md`, question 1a: the width exists on `[path]` (`docs/src/formats/text/sli.md:195`, `sco.md:439`). The "not established" statement is wrong.
- `docs/dev/issues/OPTS-195-spurhalteassistent-lane-keeping.md`, question 1: "Reset on road" is a player feature, not an AI one (see 6.1).
- `docs/src/formats/text/sli.md:195` says "Lane width"; `crates/opts-omsi-scenery/src/formats/scenery/sli.rs:68` says "Evading lane width". The two should agree on meaning.
- `docs/dev/BOARD.md:197` lists OPTS-194 as "not Ready". No change proposed here.

## Sources

| ID | Title | URL | How read | Accessed 2026-12-23 |
| :--- | :--- | :--- | :--- | :--- |
| S1 | de.wikipedia, "Fahrstreifen" | https://de.wikipedia.org/wiki/Fahrstreifen | fetched (curl text) | 2026-12-23 |
| S2 | en.wikipedia, "Lane departure warning system" | https://en.wikipedia.org/wiki/Lane_departure_warning_system | fetched (curl text) | 2026-12-23 |
| S3 | de.wikipedia "Tempomat" and "Spurhalteassistent" | https://de.wikipedia.org/wiki/Tempomat | not retrieved (HTTP 429) | 2026-12-23 |
| S4 | StVZO § 32 | https://www.gesetze-im-internet.de/stvzo_2012/__32.html | snippet only (host did not resolve on fetch) | 2026-12-23 |
| S5 | UNECE R79 r3 amend. (marklines) | https://www.marklines.com/statics/unece/pdf_201901/R079r3am2e.pdf | snippet only (fetch failed) | 2026-12-23 |
| S6 | GRVA-05-30 (globalautoregs) | https://globalautoregs.com/documents/21982 | snippet only | 2026-12-23 |
| S7 | Patent EP1013521 (Bremsomat) | https://data.epo.org/publication-server/rest/v1.2/patents/EP1013521NWA2/document.pdf | snippet only | 2026-12-23 |
| S8 | Patent EP0656276 (retarder constant speed) | https://data.epo.org/publication-server/rest/v1.2/patents/EP0656276NWA1/document.pdf | snippet only | 2026-12-23 |
| S9 | Patent EP1879778 (Bremsomat and cruise setpoints) | https://patentimages.storage.googleapis.com/62/71/65/1eef8946292816/EP1879778B1.pdf | snippet only | 2026-12-23 |
| S10 | Kamaz 5490 manual, Bremsomat (manualslib) | https://www.manualslib.com/manual/1851154/Kamaz-5490.html?page=299 | snippet only | 2026-12-23 |
| S11 | Voith, retarders for commercial vehicles | https://voith.com/corp-en/braking-systems/retarders-trucks.html | snippet only (fetch failed) | 2026-12-23 |
| S12 | ZF CityBus factsheet | https://www.zf.com/public/org/ZF_CVS_CityBusCMS_FactSheet_DE_84355.pdf | snippet only (fetch failed) | 2026-12-23 |
| S13 | auto motor und sport, engine brake explained | https://www.auto-motor-und-sport.de/tech-zukunft/motorbremse-erklaert-wie-funktioniert-das/ | snippet only (fetch failed) | 2026-12-23 |
| S14 | Forum thread on cruise and engine brake | https://www.motor-talk.de/forum/tempomat-als-motorbremse-nutzen-t3324680.html | snippet only; low reliability | 2026-12-23 |
| S15 | Bustest 2014-05 (Setra predictive cruise) | https://busnetz.de/files/bustest-2014-05.pdf | snippet only | 2026-12-23 |
| S16 | wandernundmehr.at FAQ, bus roads | https://www.wandernundmehr.at/faq/wie-breit-muss-eine-strae-fur-busse-sein | snippet only | 2026-12-23 |
| S17 | FGSV RASt 06 (scribd copy) | https://www.scribd.com/document/690781991/FGSV-200-E-2012-RASt06 | not read (listing only) | 2026-12-23 |
