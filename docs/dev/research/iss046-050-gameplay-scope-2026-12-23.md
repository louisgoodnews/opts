# OPTS-046, OPTS-047, OPTS-048, OPTS-050: gameplay scope (multiplayer, career, challenges, VR)

| Metadata | Value |
| :--- | :--- |
| **Issue(s)** | [OPTS-046](../../planning/issues/gaps/OPTS-046-multiplayer-co-op-dispatch.md) · [OPTS-047](../../planning/issues/gaps/OPTS-047-career-and-progression.md) · [OPTS-048](../../planning/issues/gaps/OPTS-048-challenges-and-scoring.md) · [OPTS-050](../../planning/issues/gaps/OPTS-050-virtual-reality.md) |
| **Cards** | [M-0167](../../src/roadmap/phase-18/M-0167.md) (career), [M-0172](../../src/roadmap/phase-18/M-0172.md) (challenges), [phase 18](../../src/roadmap/phase-18/README.md) |
| **Date** | 2026-12-23 |
| **Base commit** | `99709fa0` |
| **Scope** | Desk research: repository and public sources. No build, no game run, no OMSI installation. |
| **Status** | Research; proposals need the owner's decision |

Tags: [K] code fact (file:line opened at this commit) · 🌐 public literature · 📚 community fact · ❓ unverified or general knowledge · "proposed" marks a recommendation for the owner.

---

## 1. Summary

| Question | Answer | Confidence | Evidence section |
| :--- | :--- | :--- | :--- |
| OPTS-048: what are `opts-challenge*` crates, who calls them? | Three crates: a rules/event/result model, a scorer, and a facade. They were added on a `wip` branch on 2026-11-25 and split under OPTS-089 on 2026-11-26. **No code calls them.** The commit that added them skipped the gate; this note did not build or test them. | high (no caller) | §2.1 |
| OPTS-048: which "Done when" lines and statements are stale? | "OPTS has no challenge rules and no scoring" is stale for the code, true for play. The editor README does not name challenges or scores, but it does name scenarios. "Done when" 2 (rule set and milestone) is partly met; 1 (owner decision in vision and editor README) is open. | high | §2.4 |
| OPTS-048: smallest rule set | Five rules: on-time stop, missed stop, collision, passengers boarded (scored); comfort as a logged value only. Each has an input and an OPTS source, but two inputs have no detector yet. | medium | §2.3 |
| OPTS-048: punctuality thresholds used by agencies | Public definitions differ: a late limit of 5 minutes is common; the early limit is 0 to 2 minutes; the scorer uses a symmetric ±60 s. The VDV norm was not found. | medium (snippets) | §2.2 |
| OPTS-048: bus comfort limits | No agreed bus jerk limit (m/s³) found. Rail and bus studies give acceleration and jerk ranges, not limits. Keep comfort as a log metric. | medium | §2.3 |
| OPTS-047: state a first slice needs | Money, owned vehicles, shifts done, experience, running shift mark. The code for this is on `master` and runs in the game (`CareerPlugin`, `crates/opts-game/src/plugin.rs:66`), with placeholder values. Session end is a drive exit. | high (code), medium (design) | §3.1 |
| OPTS-047: what the session save already stores | Session, time, weather, vehicles, fuel, active vehicle, camera, counters, passenger load, simulation. Not stored: timetable progress, passengers, money. A `career` section is registered too (`sections.rs:155`), but session-save.md does not list it. | high | §3.2 |
| OPTS-047: relation to M-0156 money | Two money fields exist: the cash desk ledger in cents and `Career.money_cents` (always 0, because the pay per shift is 0). They must become one. Costs are not defined anywhere. | high | §3.3 |
| OPTS-046: what determinism allows (lockstep?) | The rules allow lockstep in principle. They claim bit equality only for the same build on the same machine. Lockstep between machines needs cross-platform bit identity, which is open. | high | §4.1 |
| OPTS-046: public Bevy networking options | bevy_replicon 0.45.11, lightyear 0.31.0, bevy_renet 6.0.0, bevy_quinnet 0.24.0 target Bevy 0.20 (OPTS's version). bevy_matchbox 0.15.0 targets Bevy 0.19. All are MIT OR Apache-2.0. | high (crates.io metadata) | §4.2 |
| OPTS-046: state a dispatcher/driver first version shares | Timetable run state (current stop, delay), the player vehicle's pose and speed, boarding counts. Stop requests do not exist yet. Network model stays open; a server-authoritative model avoids the bit-identity question. | medium | §4.3 |
| OPTS-050: is the owner's answer recorded (vision, parity matrix)? | Vision: yes, [vision.md:92](../../src/vision.md). Parity matrix: **no VR row**; the matrix is dated 2026-11-18, before the decision. | high | §5.1 |
| OPTS-050: OpenXR for Bevy | bevy_mod_openxr 0.6.0 (MIT/Apache-2.0) targets Bevy 0.19, not 0.20. bevy_oxr 0.3.0 is from 2024 and targets Bevy 0.14. Platform support not verified. | high (versions), low (platforms) | §5.2 |
| OPTS-050: VR frame needs vs OPTS-185 target | A 90 Hz headset gives 11.1 ms per frame (snippet). OPTS-185 targets 60 fps (16.7 ms) on high settings and 30 fps on low. The 60 fps target is not enough for a 90 Hz headset. The protocol page is not accepted. | medium | §5.3 |

---

## 2. OPTS-048: challenges and scoring

### 2.1 What the three crates contain and who calls them

| Crate | Contents [K] | Calls it |
| :--- | :--- | :--- |
| `opts-challenge-model` | `ScoringRules` and constants (`rules.rs:7`, `:9`, `:11`–`:27`, all marked `TODO(owner)`); `Challenge`, `PassCriteria`, `punctual_run` (`challenge.rs:43`), `tight_schedule` (`challenge.rs:53`); `ChallengeEvent` (`event.rs:5`–`:26`); `Outcome`, `ChallengeResult`, `ResultSink` trait (`outcome.rs:35`). | `opts-challenge-scorer` and the facade. No other crate. |
| `opts-challenge-scorer` | `Scorer::new`, `apply` (`scorer.rs:41`), `tally` (`scorer.rs:55`–`:86`), `outcome` (`scorer.rs:89`), `finish` (`scorer.rs:107`). Depends on the model and `tracing` (`crates/opts-challenge-scorer/Cargo.toml`). | The facade only. |
| `opts-challenge` | Facade: `pub use opts_challenge_model::*;` and `Scorer` (`crates/opts-challenge/src/lib.rs:4`–`:5`). | Nothing in the workspace. |

Caller search: a grep of `*.rs` and `*.toml` in the worktree, outside the three crates, finds no `opts_challenge` or `opts-challenge` reference. The only workspace references are the members and dependency lines in [root Cargo.toml](../../../Cargo.toml) (lines 37–39 and 287–288). `ResultSink` says it is for "the career system (OPTS-047)"; no code implements it (`crates/opts-game` has no `ResultSink` reference).

Data the model reads: it reads no OPTS type. The host maps its own events to `ChallengeEvent` (`event.rs:1`). That mapping does not exist yet.

### 2.1b History (git log)

| Commit | Date | What |
| :--- | :--- | :--- |
| `bc08cc02` | 2026-11-22 | Milestone M-0172 card and OPTS-048 entry created (docs only). |
| `545bf7a3` | 2026-11-25 | `wip(agent/iss-048-challenges-and-scoring)`: adds the crate and a budget line. Commit body: pre-commit hook skipped, "not built". Ancestor of base. |
| `3cdae859` | 2026-11-25 | Merge of that branch into `integration`, also with the gate skipped. |
| `e34b4f9a` | 2026-11-26 | OPTS-089: split into `opts-challenge-model` and `opts-challenge-scorer`, facade kept. |

So the crates came from M-0172 (through OPTS-048), and were split under OPTS-089. The M-0172 card says nothing is built yet, and the first commit body says the code was not built or tested when it was added (later gates ran on trees that contain it). The `crate-budget.txt` line that OPTS-089 relies on was removed in `6780c232` (2026-11-27).

### 2.2 Public punctuality definitions

Early and late thresholds, as found. Most are snippets, not fetched pages.

| Source | Definition as found | How read | Tag |
| :--- | :--- | :--- | :--- |
| TfL bus routes and borough reports | On time: from two minutes early to five minutes late. Early and late categories are stated with 2.5 minutes and 5 to 15 minutes. The page's own categories overlap. | snippet (fetch failed: host not resolvable) | 🌐 |
| UK national government (bus punctuality) | On time: 60 seconds early to 5 minutes 59 seconds late. | snippet | 🌐 |
| Common US bus practice (TCRP-related, Baltimore 2015 appendix) | On time: no more than 1 minute early and no more than 5 minutes late. A Baltimore MTA variant uses departure from −0:59 to +4:59. TCRP Report 88's own wording was not read. | snippet | 🌐 / ❓ |
| Region Hannover (Germany) | Bus on time if it departs at most 5 minutes after the scheduled time. | snippet | 📚 |
| Swiss federal transport office (BAV) | On time if the deviation is under 3 minutes (all modes). | snippet | 🌐 |
| German rail (general) | A stop counts as on time if the arrival is less than 6 minutes late. Rail only. | snippet | 🌐 |
| VDV (Germany) | No uniform VDV bus definition was found. Search gave no primary source. | search only | ❓ |
| Wikipedia "On-time performance" (en) | Bus example: late only after more than 5 minutes; the article calls it illustrative. Rail thresholds 5 and 10 minutes (Network Rail), 8 minutes (Hong Kong MTR). | fetched (summary by a small model) | 🌐 |

Reading: the late limit of about 5 minutes is common. Early limits range from 0 to 2 minutes, and a few agencies use none. The OPTS scorer is different:

* `PUNCTUAL_WINDOW_S = 60.0` (`crates/opts-challenge-model/src/rules.rs:7`) and the check `gap <= punctual_window_s` on `|actual − scheduled|` (`crates/opts-challenge-scorer/src/scorer.rs:63`–`:64`). The window is symmetric: 60 s early is as good as 60 s late.
* `TIGHT_WINDOW_S = 30.0` (`rules.rs:9`) has no public source found.

**Proposed (owner decides):** on time = from 60 s early to 300 s late, which combines the UK and US definitions. Keep the 30 s tight window out of the first slice, or mark it as an OPTS choice.

### 2.3 Smallest rule set (proposed)

| Rule | Input (`ChallengeEvent`) | OPTS data that exists | Gap |
| :--- | :--- | :--- | :--- |
| R1 On-time stop | `StopServed { scheduled_s, actual_s }` (`event.rs:7`–`:14`) | Scheduled arrival: `tt_arrival_s` (`crates/opts-bevy/src/route/queries.rs:64`–`:68`) and `arrival_s` in the schedule (`timetable.rs:97`). Live delay at the current stop: `delay_s` (`crates/opts-bevy/src/route/state.rs:61`), set in `timetable.rs:93`. | **No stored actual arrival time** was found. The delay is recomputed from the clock. The stop event must record the time when the vehicle stops. |
| R2 Missed stop | `StopMissed { station }` (`event.rs:16`–`:19`) | Schedule stop list. | **No detector** for "passed a scheduled stop" was found. Stop requests are not built (parity matrix GAP-08, `docs/audit/omsi-parity-matrix-2026-11-18.md:214`). |
| R3 Collision | `Collision` (`event.rs:20`–`:21`) | Collisions exist in `crates/opts-collision` (not traced). | Event source not traced in this pass. ❓ |
| R4 Passengers boarded | `PassengersBoarded { count }` (`event.rs:22`–`:26`) | Boarding in `crates/opts-sim-passengers/src/passengers/sim/step/boarding.rs`. | Free drive takes no passengers by default (parity matrix GAP-01, line 207). Scoring counts 0 in that mode. |
| R5 Comfort (log only) | none | `chassis.local_acceleration` (`crates/opts-sim/src/vehicle/chassis.rs:23`), read in `vehicle_script/inputs.rs:79`–`:80`. No jerk value is stored. | No pass or fail limit (see below). Jerk would be the difference between fixed steps (inference). |

Pass criteria (`challenge.rs:9`–`:17`, defaults `rules.rs:23`–`:27`): on-time ratio ≥ 0.8, zero collisions, zero missed stops. These are placeholders marked `TODO(owner)`.

**Comfort limits, public sources.** No agreed bus jerk limit in m/s³ was found.

| Source | What it gives | Tag |
| :--- | :--- | :--- |
| Review of rail longitudinal comfort (Springer) | Acceleration of about 0.1 g as the limit without discomfort, and about 0.12 g as uncomfortable. Rail, not bus. Jerk is said to matter too. | snippet, 🌐 |
| 2021 study of standing bus passengers (Frontiers in Bioengineering) | Test pulses of 1.5 and 3.0 m/s² with jerk of 5.6 and 11.3 m/s³; bus departures reported up to 15.7 m/s³. These are operating ranges, not comfort limits. | snippet, 🌐 |
| Same search | A 2023 automated-vehicle comfort study exists; bus thresholds were not seen. | ❓ |

Recommendation (proposed): no pass or fail on comfort in the first slice. Log the peak acceleration and jerk per run, and let the owner set a limit after a measured baseline. No measurement exists here.

### 2.4 Stale and open lines in OPTS-048

| Line | Status |
| :--- | :--- |
| "OPTS has no challenge rules and no scoring" (Problem) | Stale for the code: the crates exist (§2.1). True for play: nothing calls them. |
| "The editor scope lists … but does not name challenges or scores" | Partly stale. The editor README names "scenarios" ([editor README](../../src/editor/README.md) lines 15 and 55, "Weather, scenarios, tutorials", phase E6), but not challenges or scores. |
| "Done when" 1: owner decision recorded in the vision and the editor README | Open. The vision names "community challenges" (vision.md:90) before the decision; the editor README has no challenge or score line. |
| "Done when" 2: first rule set written and a proposed milestone exists | Milestone exists (M-0172). Rule set exists as code with placeholder values, not as a page. §2.3 is a proposal. |
| Work 3: scoring output (session summary or stored result) | Open. The model has `ResultSink` (`outcome.rs:35`), a hook for storage. A stored result needs the save-format owner (ADR-0011). |

---

## 3. OPTS-047: career and progression

### 3.1 State a first slice needs, and what exists in code

The code is on `master` and active: `CareerPlugin` is added in `crates/opts-game/src/plugin.rs:66`. It came in with commit `aa87f7f6` (2026-11-25), whose body says the gate was skipped at that time. No file under `crates/opts-game/tests` names `career` (grep).

| Field or rule | Where [K] | Value |
| :--- | :--- | :--- |
| `money_cents` | `crates/opts-game/src/career.rs:48`–`:49` | 0 at start; pay per shift is `SHIFT_PAY_CENTS = 0` (`career.rs:30`). |
| `owned_vehicles` | `career.rs:52` | Empty; no purchase flow. |
| `shifts_done`, `xp` | `career.rs:55`, `:58` | Count and experience. |
| `shift: Option<ShiftMark>` | `career.rs:61` | Where the running shift started (simulated seconds and metres). |
| Shift length | `career.rs:21` | 1800 s, placeholder (`TODO(owner)`). |
| XP | `career.rs:24`, `:27` | 50 per shift, plus 10 per whole kilometre. Placeholder. |
| Levels | `career.rs:33` | Thresholds 100, 250, 500, 1000 XP. Placeholder. |
| Shift end | `career.rs:92`–`:117` (`advance`) | Ends when simulated duration passes the length. |
| Clock source | `crates/opts-game/src/pause/stats.rs:12`–`:15` | `SessionStats.duration_s` (paused time excluded) and `distance_m`. |
| Session end | `career.rs:154`–`:156`, `:166` | `OnExit(AppState::InGame)` resets the career to default. A save restores its own (see §3.2). |

Progress = shifts and XP. Money and owned vehicles stay at zero until the owner sets pay and a purchase rule.

### 3.2 What the session save already stores

[ADR-0011](../../src/adr/0011-session-save-format.md) and [session-save.md](../../src/architecture/session-save.md) §4 describe the container. The registrations are in `crates/opts-game/src/save/sections.rs:95`–`:155` and `sections_runtime.rs:122`–`:150`.

| Section | Holds (per session-save.md §4) | Registration [K] |
| :--- | :--- | :--- |
| `session`, `time`, `weather` | map, start, mode, date, clock, weather | `sections.rs:96`, `:106`, `:118` |
| `session_vehicles`, `fuel`, `active_vehicle` | vehicles, fuel, the driven vehicle | `sections.rs:131`–`:147` |
| `camera`, `counters`, `passenger_load`, `simulation` | camera, odometer, duration, distance, top speed, test load, pause | `sections_runtime.rs:123`, `:132`, `:141`, `:150` |
| `career` | money, owned vehicles, shifts, XP, shift mark | `sections.rs:155` (`career::section(base)`), `save/sections/career.rs:19` |

Not saved: timetable progress, passengers, announcements, audio (session-save.md:97). The shift clock comes from the `counters` section, which restores `SessionStats` (`sections_runtime.rs:50`–`:62`), so a restored career continues its shift from the restored counters. The `career.rs` comment says the section applies after counters (`career.rs:2`–`:3`); the order value is `order: 25` (`career.rs:22`) and was not compared with the counters order.

Stale: [session-save.md](../../src/architecture/session-save.md) §4 does not list `career`. The save format is unchanged for this section (version 1, `career.rs:14`).

### 3.3 Relation to the M-0156 money model

| Item | Where [K] | Status |
| :--- | :--- | :--- |
| Cash desk ledger, cents: takings, change, kept, given | `crates/opts-sim-passengers/src/passengers/cash.rs:44`–`:60` | Built; commit `8f548da4` (feat M-0156), ancestor of base. |
| Desk created in the host | `crates/opts-bevy/src/host_callbacks.rs:52` | Built. |
| `givechangecoin` callback | `crates/opts-bevy/src/host_callbacks/services.rs:32` | Built, calls the desk. |
| Company money | `career.rs:48`–`:49` | Separate field, not fed by the desk. |

Two money fields exist. The desk money is per drive and per sale. The career money is per career and is never added to. M-0156 (`docs/src/roadmap/phase-16/M-0156.md`, status line 7) still says `GiveChangeCoin` is logged only; the code above shows otherwise. The parity matrix GAP-06 (`omsi-parity-matrix-2026-11-18.md:212`) says the same and is stale.

What is missing for one money model: costs. Fare, change and the drawer are in scope (decision 0011). Wages, fuel, depot and vehicle costs are not defined anywhere in the repo.

**Proposed one-model rule:** career money is the sum of the desk's takings at the end of a shift, minus costs the owner defines. Only one field stores it. The `money_cents` field in `career.rs` should be fed from the desk ledger. This needs the owner's decision on costs and on fare (M-0156 Risk note, OPTS-053 for stop fares).

### 3.4 Proposed first slice (proposed, not approved)

* **State:** the `Career` fields in §3.1, plus company money from the desk (§3.3).
* **What ends a session:** leaving the drive (`OnExit(InGame)`), and a shift end (1800 s placeholder).
* **What counts as progress:** shifts done and XP. Levels follow from XP.
* **Save:** the existing `career` section (version 1); no new container change (ADR-0011).
* **Out of scope:** purchases, owned vehicles, the Bus Company Simulator economy (OPTS-047 scope limit).
* **Test (M-0167 acceptance 3):** save a drive with a finished shift, reload, check XP and shift count. Not run here.

---

## 4. OPTS-046: multiplayer and co-op dispatch

### 4.1 What the determinism rules allow

| Rule | Source | Effect on networking |
| :--- | :--- | :--- |
| Fixed step, 64 Hz default, clamped 20 to 1000 Hz | [determinism page](../../src/architecture/determinism-replays.md) §1; `crates/opts-game/src/app.rs:88` | Both sides run the same step. |
| Fixed reduction order, same bits for any worker count | page §2 | Needed for lockstep. |
| Seeded random numbers only | page §3 | Needed for lockstep. |
| Bit equality for the same build on the same machine; cross-platform not claimed | page §7; open as Q-ART-10 ([articulation-physics.md:143](../../src/architecture/articulation-physics.md)) | **Lockstep between two machines is not supported by the rules.** |
| Vehicle simulation uses `f32` and has no bit-equality test | page §9; [ADR 0071](../../decisions/0071-replay-format.md) (proposed) | Lockstep over vehicles needs new tests first. |
| All crates that advance simulation state are bound | [ADR 0070](../../decisions/0070-determinism-rules.md), owner decision 2 (line 85) | The rules bind future multiplayer code. |
| Replays: no feature may claim replay support until a format exists | page §8; ADR 0071 proposed, traffic only | Not decided for networking. |

Reading: the rules permit lockstep in principle, since the step is fixed and the random source is seeded. They do not claim the bit identity that lockstep between two different machines needs. A server-authoritative model (one simulation, clients get state) does not need bit identity. This is inference from the page's §7.

Conflict: [docs/crates/architecture.md:21](../../crates/architecture.md) (G5) and [docs/crates/catalog.md:88](../../crates/catalog.md) (`opts-net`, "Multiplayer protocol (lockstep)", 💭) assume lockstep. Neither was decided. Mark as a follow-up.

### 4.2 Public networking options for Bevy (read 2026-12-23)

| Crate | Latest version (crates.io) | Licence | Bevy requirement | Model | Source |
| :--- | :--- | :--- | :--- | :--- | :--- |
| bevy_replicon | 0.45.11 (2026-12-06) | MIT OR Apache-2.0 | `bevy ^0.20` | Server-authoritative state replication; transport-agnostic; "singleplayer, client, dedicated and listen server" | crates.io JSON; [README](https://raw.githubusercontent.com/simgine/bevy_replicon/master/README.md) |
| lightyear | 0.31.0 (2026-10-21) | MIT OR Apache-2.0 | `bevy_app`, `bevy_ecs ^0.20`; Rust 1.97.1 | Server-authoritative; prediction and rollback; "deterministic replication" that replicates inputs only, compatible with lockstep and with rollback (README lines 71–73) | crates.io JSON; [README](https://raw.githubusercontent.com/cBournhonesque/lightyear/main/README.md) |
| bevy_renet | 6.0.0 (2026-10-30) | MIT OR Apache-2.0 | `bevy_app`, `bevy_ecs ^0.20` | Crate description: server and client library with authentication and connection management. Replication layer not checked. | crates.io JSON only |
| bevy_quinnet | 0.24.0 (2026-12-21) | MIT OR Apache-2.0 | `bevy ^0.20` | Crate description: client and server over QUIC. Replication layer not checked. | crates.io JSON only |
| bevy_matchbox | 0.15.0 (2026-10-29) | MIT OR Apache-2.0 | `bevy ^0.19` | WebRTC peer networking | crates.io JSON only; **does not match Bevy 0.20** |

OPTS uses `bevy = "0.20"` (root [Cargo.toml:293](../../../Cargo.toml)). Crates.io dependency requirements were read from `/api/v1/crates/<name>/<version>/dependencies`. Replicon, lightyear, renet and quinnet were not built against OPTS (no build run). Replicon's README lists "bevy_rewind" and "bevy_timewarp" as rollback add-ons (❓ Bevy version not checked).

### 4.3 State a dispatcher/driver first version would share

This is a proposal, and the network model stays open.

| State | Where it lives today [K] | Shared as |
| :--- | :--- | :--- |
| Timetable run: current stop, scheduled arrival, delay | `crates/opts-bevy/src/route/state.rs:61`; `timetable.rs:93` | Driver → dispatcher, read-only |
| Player vehicle pose, speed, gear | session vehicle records, `crates/opts-session-vehicles/src/types.rs:106` | Driver → dispatcher, read-only |
| Boarding counts | `crates/opts-sim-passengers/.../boarding.rs` | Driver → dispatcher |
| Stop requests | not built (GAP-08) | Future |
| Dispatcher instructions (hold, proceed, reroute) | none | Future, out of first version |

Not saved and not synced: timetable progress (session-save.md:97). A first version would need the timetable run state in the network model, which is not a save-format change.

Recommendation (proposed, inference): a first version that is server-authoritative (one host, one simulation, clients receive state) with 2 players (one driver, one dispatcher). This avoids the bit-identity question of §4.1. Owner decision needed: whether lockstep is wanted at all.

---

## 5. OPTS-050: virtual reality

### 5.1 Is the owner's answer recorded?

| Place | Recorded? | Evidence |
| :--- | :--- | :--- |
| Vision | Yes | [vision.md:92](../../src/vision.md): "Virtual reality (long-term; owner decision 2026-11-22: vision item only, no milestone)." |
| Parity matrix | **No row** | `docs/audit/omsi-parity-matrix-2026-11-18.md` contains no VR or "virtual" entry. The matrix predates the decision. |
| Feature report | Yes, as "Not started" | `docs/audit/feature-research-omsi-lotus-2026-11-22.md:106`. This is the report, not the parity matrix. |
| Vision non-goals list | None exists | no matching section in vision.md. |
| `vision-and-system.md` | Ambiguous | [docs/research/vision-and-system.md:40](../../research/vision-and-system.md) says "Out of scope as a vision item", which does not match vision.md:92 ("long-term"). |

Stale in OPTS-050: "The vision does not mention VR" (vision.md:92 does). "Done when": the parity matrix row is missing, so the second half is open.

### 5.2 OpenXR for Bevy

| Crate | Version (crates.io) | Licence | Bevy | Platforms |
| :--- | :--- | :--- | :--- | :--- |
| bevy_mod_openxr | 0.6.0 (2026-06-20) | MIT/Apache-2.0 | `bevy ^0.19` | README: "make sure you have the `openxr` package" on Linux; example `3d_scene`. Other platforms not read. WebXR "in the future". |
| bevy_oxr | 0.3.0 (2024-07-05) | MIT OR Apache-2.0 | `bevy ^0.14.0` | Same repository (awtterpip/bevy_oxr). The name change to `bevy_mod_openxr` is inference from the two versions. |

Source: [crates.io JSON](https://crates.io/api/v1/crates/bevy_mod_openxr) and [README](https://raw.githubusercontent.com/awtterpip/bevy_oxr/main/README.md). No version on crates.io targets Bevy 0.20. A git revision might; not checked. Status: **no compatible release for OPTS's Bevy**. Adding VR means either a Bevy 0.19 build (a downgrade) or a port.

### 5.3 VR frame needs against the OPTS-185 target

| Item | Value | Tag |
| :--- | :--- | :--- |
| Headset frame budget at 72 Hz | 13.9 ms | 🌐 snippet (Meta docs) |
| at 90 Hz | 11.1 ms | 🌐 snippet |
| at 120 Hz | 8.3 ms | 🌐 snippet |
| Default app refresh | 72 Hz | 🌐 snippet |
| OPTS-185 target (owner, 2026-12-11) | 60 fps on high (16.7 ms), 30 fps on low (33.3 ms) | [OPTS-185](../../planning/issues/tasks/OPTS-185-perf-q6-frame-target.md); [performance protocol §6](../../src/architecture/performance-measurement-protocol.md) |
| Protocol status | "Proposed … Not yet accepted" (performance-measurement-protocol.md:5); no pass or fail until accepted (§6, line 71) | [K] |
| Simulation step | 64 Hz fixed (app.rs:88) | [K] |

Reading (inference): a 90 Hz headset needs 11.1 ms per eye-pair frame, so the 60 fps high target (16.7 ms) gives about 5.6 ms too much. The 30 fps low target is far below. A VR target would be 90 Hz or 72 Hz on the headset, with its own settings. No frame time was measured here (no game run). Meta's default of 72 Hz needs 13.9 ms.

Owner decision needed: the VR frame target (and whether VR is a 90 Hz or a 72 Hz target), once VR is in scope at all. The camera and rendering work is needed first (OPTS-050 Work 3).

---

## 6. Still open

| Question | Who or what can settle it | Exact next step |
| :--- | :--- | :--- |
| OPTS-048: are the challenge crates kept, and do they compile? | Owner and a build run | Run `cargo check -p opts-challenge-model -p opts-challenge-scorer` through `cargo-seq.sh` in the test phase; record the result. Not done here. |
| OPTS-048: punctuality window (early and late) | Owner | Choose the window (§2.2 proposal: −60 s to +300 s). Check the TCRP Report 88 wording and the VDV norm. |
| OPTS-048: missed-stop detector and actual arrival record | Owner and code design | Decide where the stop-time record lives (route state). Scope it under M-0172. |
| OPTS-048: comfort limit | Owner and measurement | Log peak acceleration and jerk on a bus run; set a limit after a baseline. Read the 2021 bus-passenger study and the 2023 AV comfort study in full. |
| OPTS-048: scoring output (summary or stored) | Save-format owner (ADR-0011) | Decide whether a result is stored. A session summary needs no save change. |
| OPTS-047: owner confirms M-0167 scope | Owner | Yes or no on the §3.4 slice. |
| OPTS-047: money costs and fare rule | Owner | Define wages, fuel and depot costs; confirm the desk takings feed career money (§3.3). |
| OPTS-047: `career.rs` has no integration test, and its card says nothing has started | Engineering | Add tests for the shift end and for save and reload (M-0167 criterion 3), and correct the M-0167 status. |
| OPTS-046: the owner decided on 2026-11-22 (vision item, no milestone), but the vision line has no date | Docs | Add the decision date to `docs/src/vision.md:91`. |
| OPTS-046: lockstep or server-authoritative | Owner | Decide the network model; lockstep needs cross-platform bit identity (page §7, Q-ART-10). |
| OPTS-046: first-version roles and shared state | Owner | Confirm the one-driver, one-dispatcher, server-authoritative shape and the state in §4.3. |
| OPTS-050: the owner's answer is in the vision (`docs/src/vision.md:92`), not in the parity matrix | Docs | Add a VR row to the parity matrix (the matrix needs a re-run, not a hand edit). |
| OPTS-050: OpenXR compatible with Bevy 0.20 | Engineering | Check git revisions of bevy_mod_openxr for a Bevy 0.20 branch. Not checked. |
| OPTS-050: VR frame target | Owner and measurement | Accept the protocol page (M-0183); set a headset target. |

---

## 7. Follow-ups for other files

| File | Line or claim | Problem |
| :--- | :--- | :--- |
| [OPTS-048](../../planning/issues/gaps/OPTS-048-challenges-and-scoring.md) | Problem: "OPTS has no challenge rules and no scoring" | Stale: three crates exist (§2.1). |
| [OPTS-047](../../planning/issues/gaps/OPTS-047-career-and-progression.md) | Problem: "No milestone or roadmap line plans it" | Stale: M-0167 exists, and a first version of the code runs on `master`. |
| [OPTS-050](../../planning/issues/gaps/OPTS-050-virtual-reality.md) | Problem: "The vision does not mention VR" | Stale: vision.md:92. |
| [OPTS-050](../../planning/issues/gaps/OPTS-050-virtual-reality.md) | "Done when": parity matrix row | No VR row in the matrix; the matrix predates the decision. |
| [OPTS-089](../../planning/issues/epics/OPTS-089-epic-split-opts-challenge.md) | Budget in `docs/dev/crate-budget.txt` | File removed in `6780c232` (2026-11-27). Budget reference stale. |
| [M-0156](../../src/roadmap/phase-16/M-0156.md) | Status line 7: "`GiveChangeCoin` is logged only" | Stale: desk built, commit `8f548da4`. |
| [parity matrix](../../../docs/audit/omsi-parity-matrix-2026-11-18.md) | GAP-06 (line 212): "MISSING" | Stale for the desk (§3.3); also no VR row. |
| [session-save.md](../../src/architecture/session-save.md) §4 | Section table | Omits `career` (registered at `sections.rs:155`). |
| [ADR 0070](../../decisions/0070-determinism-rules.md) and [determinism page](../../src/architecture/determinism-replays.md) | Binding scope | Consistent. No change needed. |
| [docs/crates/architecture.md:21](../../crates/architecture.md), [catalog.md:88](../../crates/catalog.md) | Lockstep multiplayer | Assumes lockstep, which is undecided (§4.1). |
| [vision-and-system.md:40](../../research/vision-and-system.md) | VR "Out of scope as a vision item" | Conflicts with vision.md:92 ("long-term"). |
| [editor README](../../src/editor/README.md) | Scope list | Names scenarios; no challenges or scores (OPTS-048 "Done when" 1). |

No change was made to these files; they are listed for the owner or the owning agent.

---

## Sources

| ID | Title | URL | How read | Accessed 2026-12-23 |
| :--- | :--- | :--- | :--- | :--- |
| S1 | crates.io API: bevy_replicon 0.45.11 | https://crates.io/api/v1/crates/bevy_replicon | fetched (JSON, curl) | 2026-12-23 |
| S2 | crates.io API: lightyear 0.31.0 | https://crates.io/api/v1/crates/lightyear | fetched (JSON, curl) | 2026-12-23 |
| S3 | crates.io API: bevy_mod_openxr 0.6.0 | https://crates.io/api/v1/crates/bevy_mod_openxr | fetched (JSON, curl) | 2026-12-23 |
| S4 | crates.io API: bevy_oxr 0.3.0 | https://crates.io/api/v1/crates/bevy_oxr | fetched (JSON, curl) | 2026-12-23 |
| S5 | crates.io API: bevy_renet 6.0.0 | https://crates.io/api/v1/crates/bevy_renet | fetched (JSON, curl) | 2026-12-23 |
| S6 | crates.io API: bevy_matchbox 0.15.0 | https://crates.io/api/v1/crates/bevy_matchbox | fetched (JSON, curl) | 2026-12-23 |
| S7 | crates.io API: bevy_quinnet 0.24.0 | https://crates.io/api/v1/crates/bevy_quinnet | fetched (JSON, curl) | 2026-12-23 |
| S8 | bevy_replicon README | https://raw.githubusercontent.com/simgine/bevy_replicon/master/README.md | fetched (curl) | 2026-12-23 |
| S9 | lightyear README | https://raw.githubusercontent.com/cBournhonesque/lightyear/main/README.md | fetched (curl) | 2026-12-23 |
| S10 | bevy_oxr (bevy_mod_openxr) README | https://raw.githubusercontent.com/awtterpip/bevy_oxr/main/README.md | fetched (curl) | 2026-12-23 |
| S11 | Wikipedia: On-time performance | https://en.wikipedia.org/wiki/On-time_performance | fetched (WebFetch; answer summarised by a small model) | 2026-12-23 |
| S12 | TfL: bus routes and borough reports | https://www.tfl.gov.uk/forms/14144.aspx | snippet (search); fetch failed, host not resolvable | 2026-12-23 |
| S13 | TransitCenter: "Your bus is on time" | https://transitcenter.org/bus-time-even-mean/ | snippet (search); fetch failed, host not resolvable | 2026-12-23 |
| S14 | Baltimore regional transit needs assessment, App. I | https://www.baltometro.org/sites/default/files/bmc_documents/general/transportation/transit-needs-assessment/2015_RegionalTransitNeedsAssessment_AppI_TransitPerformance.pdf | snippet (search) | 2026-12-23 |
| S15 | TCRP Report 88 (NAP chapter) | https://www.nap.edu/read/25727/chapter/3 | snippet (search); fetch failed, host not resolvable | 2026-12-23 |
| S16 | Litra: delays and key figures (CH) | https://www.litra.ch/media/article_images/2019/02/190119_Viergutz_Litra_Versp%C3%A4tungen_Kennzahlen.pdf | snippet (search) | 2026-12-23 |
| S17 | Region Hannover: punctuality | https://www.hannover.de/Leben-in-der-Region-Hannover/Mobilit%C3%A4t/Bus-Bahn/Qualit%C3%A4t/P%C3%BCnktlichkeit | snippet (search) | 2026-12-23 |
| S18 | Meta developers: mobile display refresh rate | https://developers.meta.com/vr/documentation/native/android/mobile-display-refresh-rate/ | snippet (search); fetch failed, host not resolvable | 2026-12-23 |
| S19 | Frontiers in Bioengineering 2021, standing bus passengers (doi 10.3389/fbioe.2021.680883) | https://www.frontiersin.org/articles/10.3389/fbioe.2021.680883 | snippet (search) | 2026-12-23 |
| S20 | Springer review of rail longitudinal comfort (doi 10.1007/s40864-015-0012-y) | https://link.springer.com/10.1007/s40864-015-0012-y | snippet (search) | 2026-12-23 |
| S21 | VDV bus punctuality definition | (none) | search gave no primary source | 2026-12-23 |
