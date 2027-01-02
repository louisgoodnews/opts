# 0099: Owner decisions accepted in advance, 2027-01-02: game, vehicles and content

- **Status:** Accepted
- **Date:** 2027-01-02
- **Decided by:** the decision agent, under the owner's advance authorisation of 2027-01-02
- **Scope:** 161 decisions in 83 tickets; 33 points stay open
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

### OPTS-012: Tunnel and spatial-zone detection never runs in play

[Ticket](../planning/issues/bugs/OPTS-012-tunnel-zones-empty-splines.md)

**Q1. Should the 15 m minimum length be lowered to 10 m?**

- Options: (A) Keep 15 m (the 2026-11-24 owner decision); (B) Lower to 10 m now; (C) Keep 15 m and add a third labelled map with bridges, canopies or station roofs, then decide
- Evidence: brief in the ticket, lines 151 to 163; cites `crates/opts-world-load/src/tile/zones.rs:65`; also cites `crates/opts-game/.../tile/zones.rs`, `crates/opts-bevy/src/spatial_zones/ceiling.rs:16-20` (short or outdated path, not found as written)
- **Decision:** Keep 15 m; label a third map with bridges, canopies or station roofs before any change.
- Reason: Precision at 10 m is unmeasured, and 15 m is the standing rule of 2026-11-24.
- Confidence: high. Would change it: A labelled map that shows 10 m adds no false zones.

**Q2. Which tunnel is the reference label?**

- Options: (A) Accept the Berlin-Spandau S-Bahn covered track (`rail_wood_S49_tunnel.sli`, ceiling 6.00 m, half-width 2.60 m) as the label; (B) Name another tunnel the owner knows (with a tile reference); (C) Drop the labelled-tunnel step and keep the thresholds on the existing labels
- Evidence: brief in the ticket, lines 165 to 173
- **Decision:** The covered S-Bahn track of Berlin-Spandau is the reference label.
- Reason: The census found no U-Bahn tunnel on the map; this profile exists and was measured.
- Confidence: medium. Would change it: The owner names another tunnel with its tile.

**Q3. In-game checks still open**

- Options: see the brief
- Evidence: brief in the ticket, lines 175 to 180
- **Open.** Recommendation: One capture at tile 2405_11277 with `zones.query` output.
- Reason: It needs a game session.

### OPTS-036: Free drive boards no passenger

[Ticket](../planning/issues/bugs/OPTS-036-free-drive-boarding.md)

**Q1. Does the free-drive boarding rule need a game check before the ticket closes?**

- Options: (A) Close on the tests plus the owner decision (2026-11-22); (B) Require one in-game check at a timetabled stop (M-0152 acceptance 3) before closing; (C) Also write the rule as a line in `passengers.md` first (work step 1), if spec and decision differ
- Evidence: brief in the ticket, lines 62 to 75; cites `crates/opts-sim-passengers/src/passengers/destination.rs:91`
- **Decision:** One in-game check at a timetabled stop comes before closing; add the rule to `passengers.md` if it is missing.
- Reason: The tests prove the branch, not the stop logic in play.
- Confidence: medium. Would change it: The owner accepts the tests alone.

### OPTS-042: Electric bus state of charge is not read

[Ticket](../planning/issues/gaps/OPTS-042-electric-state-of-charge.md)

**Q1. Which variable and unit carry an electric vehicle's charge?**

- Options: (A) Keep `electric_battery` as the one source; document both families and their units; add a unit test; (B) Switch to `elec_battery_load`; (C) Read both and prefer the one the vehicle writes
- Evidence: brief in the ticket, lines 63 to 68; cites `docs/src/simulation/fuel-battery.md`, `crates/opts-sim/src/vehicle/fuel/charge.rs`
- **Decision:** `electric_battery` stays the one source; document both families and units, and add a test.
- Reason: It is what the code reads; the other family is known only from the research note.
- Confidence: medium. Would change it: An installation check that shows vehicles writing only the fraction.

**Q2. Does this belong in M-0123 or in a new item?**

- Options: (A) In M-0123, with a decision note on its card; (B) A new item; (C) Out of scope, with the milestone that takes it named
- Evidence: brief in the ticket, lines 70 to 75
- **Decision:** The work belongs to M-0123, with a note on its card.
- Reason: Fuel and charge state stay in one place.
- Confidence: medium.

**Q3. Is the 250 constant plausible?**

- Options: see the brief
- Evidence: brief in the ticket, lines 77 to 79
- **Decision:** Keep 250 and mark its plausibility unverified.
- Reason: The comparison figures are web snippets, and no decision depends on them.
- Confidence: low. Would change it: A cited source for the capacity.

### OPTS-043: ABS and ASR driver aids are not evidenced

[Ticket](../planning/issues/gaps/OPTS-043-abs-asr-driver-aids.md)

**Q1. Is the severity minor or major?**

- Options: (A) Keep minor; fix the documentation and add tests; (B) Raise to major
- Evidence: brief in the ticket, lines 67 to 71
- **Decision:** Severity stays minor; fix the documentation and add tests.
- Reason: No evidence yet shows that stock scripts need per-wheel slip that OPTS lacks.
- Confidence: medium. Would change it: The script reading of Q2.

**Q2. Which script drives ABS and ASR, and does the stock ABS act on OPTS wheel speeds?**

- Options: (A) The owner reads the relevant parts on an OMSI installation and records the answer in prose; (B) Leave open until the test phase
- Evidence: brief in the ticket, lines 73 to 77
- **Open.** Recommendation: The relevant scripts are read on an OMSI installation and the result is recorded in prose.
- Reason: It needs the installation (ADR-0002 rules apply).

**Q3. Approve milestone M-0165?**

- Options: see the brief
- Evidence: brief in the ticket, lines 79 to 79
- **Decision:** M-0165 stays proposed until Q2 is answered.
- Reason: Approving work before the script check could approve a false alarm.
- Confidence: medium. Would change it: The answer to Q2.

**Q4. The ticket says the ABS and ASR logic is on master (`crates/opts-sim/src/vehicle/step/forces.rs`: ASR near line 72, ABS near line 113; `aids.rs` present), off by default, with no test. The decision memo …**

- Options: see the brief
- Evidence: brief in the ticket, lines 81 to 85; cites `crates/opts-sim/src/vehicle/step/forces.rs`, `docs/dev/research/decision-memos-2026-12-27.md`, `crates/opts-sim/src/vehicle/brakes.rs:8`
- **Decision:** Tests for `aids.rs` come before any severity change.
- Reason: The code is on master without a test.
- Confidence: high.

### OPTS-046: Multiplayer and co-op dispatch have no scope note

[Ticket](../planning/issues/gaps/OPTS-046-multiplayer-co-op-dispatch.md)

**Q1. Is multiplayer a vision item, deferred, or dropped?**

- Options: (A) Keep as a deferred vision item; (B) Drop it, with the date; (C) Write a scope note now
- Evidence: brief in the ticket, lines 62 to 67; cites `docs/src/vision.md:91`
- **Open.** Recommendation: Keep multiplayer as a deferred vision item; write the scope note when someone picks it up.
- Reason: This is a vision question, which only the owner decides.

**Q2. lockstep or server-authoritative?**

- Options: (A) Server-authoritative; (B) Lockstep
- Evidence: brief in the ticket, lines 69 to 73
- **Open.** Recommendation: Server-authoritative, if it is ever picked up.
- Reason: It depends on Q1.

**Q3. Network crate. Not a decision now. The research lists crates and Bevy versions (unverified).**

- Options: see the brief
- Evidence: brief in the ticket, lines 75 to 77
- **Open.** Recommendation: No network crate is chosen now.
- Reason: It depends on Q1.

### OPTS-047: Career and progression are promised but not planned

[Ticket](../planning/issues/gaps/OPTS-047-career-and-progression.md)

**Q1. Is career in the scope of M-0167, and when?**

- Options: (A) Yes, money first, independent of M-0156; (B) Yes, money first, only after M-0156; (C) No; amend the vision line
- Evidence: brief in the ticket, lines 67 to 72; cites `docs/src/vision.md:89`, `docs/dev/research/decision-memos-2026-12-27.md`
- **Open.** Recommendation: Confirm decision 0080: career in scope, money first, after M-0156.
- Reason: Scope of a vision promise; 0080 stays in force until the owner says otherwise.

**Q2. What are the costs and the fare?**

- Options: (A) set now in the M-0156 cash-desk model; (B) set after a first play test; (C) keep placeholders with a note
- Evidence: brief in the ticket, lines 74 to 74; cites `crates/opts-game/src/career.rs`
- **Decision:** Costs and fare are set in the M-0156 cash-desk model; the numbers themselves stay open until that model exists.
- Reason: One place for the numbers avoids a second money model (decision 0080).
- Confidence: medium. Would change it: A play test.

**Q3. Which money model is the single one?**

- Options: (A) the M-0156 desk ledger is the source, and career reads it; (B) career keeps its own
- Evidence: brief in the ticket, lines 76 to 80; cites `docs/src/vision.md:89`
- **Decision:** The M-0156 desk ledger is the single source; career reads it.
- Reason: Follows decision 0080, which puts the money part on the cash-desk model.
- Confidence: high.

### OPTS-048: Challenges and scoring have no plan

[Ticket](../planning/issues/gaps/OPTS-048-challenges-and-scoring.md)

**Q1. Are challenges in scope, and where do they live?**

- Options: (A) In scope, as part of the scenario editor (M-0172); (B) In scope for play only; (C) Out of scope; amend the vision line
- Evidence: brief in the ticket, lines 62 to 67; cites `docs/src/vision.md:90`
- **Open.** Recommendation: In scope, as part of the scenario editor (M-0172).
- Reason: Scope and the vision line are for the owner.

**Q2. What is the scoring output?**

- Options: (A) Session summary only; (B) Stored result
- Evidence: brief in the ticket, lines 69 to 73
- **Decision:** The first output is a session summary; nothing is stored.
- Reason: It needs no save-format change. Applies only if Q1 is answered with yes.
- Confidence: medium. Would change it: A wish for history or comparison.

**Q3. Is the on-time window right?**

- Options: (A) the proposed window, labelled as an OPTS rule; (B) the scorer's 60 s window; (C) an owner-chosen window
- Evidence: brief in the ticket, lines 75 to 79; cites `docs/src/vision.md:90`
- **Decision:** On time means -60 s to +300 s, labelled as an OPTS rule, not as a public standard.
- Reason: Public definitions differ, and the ticket proposes this window. Applies only if Q1 is answered with yes.
- Confidence: low. Would change it: The owner prefers another window.

### OPTS-049: Gamepad, wheel and driver's desk input

[Ticket](../planning/issues/tasks/OPTS-049-gamepad-wheel-and-desk-input.md)

**Q1. Does M-0142 or M-0035 own gamepad and wheel rebinding?**

- Options: (A) M-0035 owns it; fix the status line and out-of-scope text of M-0142; (B) Move gamepad and wheel into M-0142
- Evidence: brief in the ticket, lines 68 to 81; cites `docs/src/roadmap/phase-7/M-0142.md:30`, `docs/src/roadmap/phase-7/M-0035.md:20`, `docs/decisions/0081-iss049-gamepad-wheel-in-m0035-desk-after-iss045.md`
- **Decision:** M-0035 owns gamepad and wheel rebinding; correct the text of M-0142.
- Reason: Decision 0081 already says so.
- Confidence: high.

**Q2. Is a driver's desk interface in scope, and does its input go through the registry or the control protocol?**

- Options: (A) Registry: desk input becomes actions like keys; (B) Control protocol: desk is a tooling device; (C) Out of scope: record it and close M-0168
- Evidence: brief in the ticket, lines 83 to 94
- **Decision:** Desk input goes through the action registry, planned together with OPTS-045; M-0168 stays proposed.
- Reason: One path for every input; the control protocol is for tooling (ADR-0006).
- Confidence: medium. Would change it: The registry cannot carry many axes.

**Q3. The hidapi licence.**

- Options: (A) accept hidapi after a licence review by the owner; (B) use a pure-Rust HID path, if one passes `deny.toml`; (C) no desk hardware yet
- Evidence: brief in the ticket, lines 96 to 100; cites `docs/dev/research/iss045-049-input-devices-2026-12-23.md`, `crates/opts-game/src/force_feedback.rs`
- **Open.** Recommendation: Add no `hidapi` dependency until its licence has been read.
- Reason: It is a licence question and no licence read exists. Not adding it changes nothing today.

**Q4. Wheel hardware test.**

- Options: see the brief
- Evidence: brief in the ticket, lines 102 to 104
- **Open.** Recommendation: One wheel is tested on Linux and Windows and its axis values are recorded.
- Reason: It needs hardware.

### OPTS-050: Virtual reality has no decision

[Ticket](../planning/issues/gaps/OPTS-050-virtual-reality.md)

**Q1. Record the VR decision in the parity matrix. The decision is already in the vision: a long-term vision item with no milestone, dated 2026-11-22 (`docs/src/vision.md:92`, verified). The ticket says the parity matrix has no VR row. …**

- Options: (A) Add a row: "not planned; long-term vision item"; (B) Leave without a row
- Evidence: brief in the ticket, lines 62 to 66; cites `docs/src/vision.md:92`
- **Open.** Recommendation: Add a parity row: "not planned; long-term vision item".
- Reason: The wording restates the vision, so the owner confirms it.

**Q2. frame target. A 90 Hz headset needs 11.1 ms per frame, while the 60 fps high target is 16.7 ms (ticket, research section 5.3, not re-read). Options: (A) a separate VR target; (B) reuse the 60 fps target. *Recommendation:* none …**

- Options: (A) a separate VR target; (B) reuse the 60 fps target
- Evidence: brief in the ticket, lines 68 to 72; cites `docs/src/vision.md:92`
- **Open.** Recommendation: No VR frame target now.
- Reason: It depends on a vision item.

### OPTS-051: Sharing and distribution of community content

[Ticket](../planning/issues/tasks/OPTS-051-community-content-sharing.md)

**Q1. Does the first version host anything?**

- Options: (A) No hosting in v1 (decision 0082); (B) mod.io; (C) Steam Workshop
- Evidence: brief in the ticket, lines 60 to 71; cites `docs/decisions/0082-iss051-manual-sharing-with-static-index.md`
- **Decision:** Version 1 hosts nothing: manual sharing and a static index.
- Reason: Decision 0082 already records this.
- Confidence: high.

**Q2. Is there an OMSI 2 Steam Workshop?**

- Options: see the brief
- Evidence: brief in the ticket, lines 73 to 75; cites `docs/dev/research/iss051-100-106-community-facts-2026-12-23.md`
- **Decision:** Do not research the Steam Workshop further now.
- Reason: It matters only if Workshop sharing is considered, and Q1 rules that out for version 1.
- Confidence: medium. Would change it: A later version considers the Workshop.

**Q3. ADR-0002 risk: repackaged OMSI assets.**

- Options: (A) A package validator rejects the OMSI asset extensions and map file names; (B) A written rule only
- Evidence: brief in the ticket, lines 77 to 87
- **Decision:** A package validator rejects OMSI asset extensions and map file names; it goes into the scope of M-0031.
- Reason: It enforces the clean-room rule in code.
- Confidence: medium. Would change it: Too many false positives on users' own files.

**Q4. Where is the M-0031 page?**

- Options: see the brief
- Evidence: brief in the ticket, lines 89 to 91; also cites `docs/src/roadmap/phase-6/M-0031.md` (short or outdated path, not found as written)
- **Decision:** The sharing section waits until M-0031 has a page.
- Reason: The brief found no `phase-6/M-0031.md`.
- Confidence: medium. Would change it: The page turns up elsewhere.

### OPTS-053: Fare computation and stop-dependent prices

[Ticket](../planning/issues/tasks/OPTS-053-stop-dependent-fares.md)

**Q1. Is stop-dependent fare computation inside M-0156's scope?**

- Options: (A) Keep M-0156 as it is. Stop fares stay in M-0170, as decision 0035 records; (B) Extend M-0156 to cover stop fares
- Evidence: brief in the ticket, lines 63 to 73; cites `docs/decisions/0035-m0170-bystops-only.md`, `crates/opts-sim-passengers/src/passengers/fare.rs`
- **Decision:** M-0156 stays as it is; stop fares belong to M-0170.
- Reason: Decision 0035 records this.
- Confidence: high.

**Q2. The zone rule (Citaro ticket printer logic).**

- Options: (A) defer zone fares, and keep the zone case out of the spec; (B) Read the script in prose and write a rule marked ❓
- Evidence: brief in the ticket, lines 75 to 79
- **Decision:** Zone fares are deferred and the zone case stays out of the spec.
- Reason: No zone data exists in the repository.
- Confidence: medium. Would change it: A map that needs zones.

**Q3. The 1986 to 1994 price-rise claim.**

- Options: (A) mark the claim ❓ in the spec; (B) drop it
- Evidence: brief in the ticket, lines 81 to 85
- **Decision:** Mark the price-rise claim ❓ and note that the base manual is missing.
- Reason: No source was found.
- Confidence: high. Would change it: A source that states it.

**Q4. Which ticket pack wins when two active chrono entries name one each?**

- Options: (A) a runtime test with a map that has two overlapping entries; (B) the OMSI rule source, if a prose reading is allowed
- Evidence: brief in the ticket, lines 87 to 91
- **Decision:** A runtime test with two overlapping entries decides; until then the rule is recorded as unknown.
- Reason: No evidence favours either pack.
- Confidence: medium. Would change it: The test result.

### OPTS-054: Roaming emergency and service vehicles depend on the map's global.cfg

[Ticket](../planning/issues/tasks/OPTS-054-roaming-emergency-services.md)

**Q1. Does `global.cfg` control roaming or service vehicles?**

- Options: (A) Treat it as a generic emergency group and let the map's lists decide the vehicles; (B) Give it a named service (police, ambulance or fire) in the docs
- Evidence: brief in the ticket, lines 69 to 77; cites `docs/src/formats/map/global-cfg.md:235-239`
- **Decision:** `Emergency` is a generic group; the map's lists decide the vehicles.
- Reason: `global.cfg` has no such key (decision 0084), and the rest would be a guess.
- Confidence: medium. Would change it: The owner knows which service it means on a map.

**Q2. Where does the siren priority belong: M-0049 Phase E or M-0111?**

- Options: (A) Keep it in M-0049 Phase E, where the item already is; (B) Move it to M-0111, with the reason
- Evidence: brief in the ticket, lines 79 to 89; cites `docs/src/roadmap/phase-4/M-0049.md:67`, `crates/opts-sim/src/script/inputs/table/cab.rs:49`, `docs/src/architecture/ai-traffic.md:56`
- **Decision:** The siren priority stays in M-0049 Phase E.
- Reason: The item is already there.
- Confidence: medium.

**Q3. One-map game check and the density check.**

- Options: see the brief
- Evidence: brief in the ticket, lines 91 to 95; cites `crates/opts-world-load/src/traffic_variant/groups.rs:54`
- **Open.** Recommendation: Check one map in the game, including density.
- Reason: It needs a game run.

### OPTS-055: Key chips of different width push the Help table's descriptions out of line

[Ticket](../planning/issues/bugs/OPTS-055-menu-alignment.md)

**Q1. Should the Settings key rows share the Help key-column rule?**

- Options: (A) Apply the same fixed key-column width to the Settings rows, after a screenshot check; (B) Keep the fix to Help and record why Settings differs (its rows are not key chips); (C) Replace the fixed 240 px width with a measured column (grid track sized to the longest text)
- Evidence: brief in the ticket, lines 66 to 80; cites `docs/dev/research/iss055-2026-12-24.md`
- **Decision:** The Settings rows use the Help key-column width, after a dated 1920x1080 screenshot; if a rebound key is wider than 240 px, use the fallback option C.
- Reason: One rule for both screens.
- Confidence: medium. Would change it: The screenshot shows clipped keys.

### OPTS-056: The Reset label is nearly invisible on the light theme

[Ticket](../planning/issues/bugs/OPTS-056-reset-label-contrast.md)

**Q1. Which colour rule applies to a disabled Reset label?**

- Options: (A) Decision 0018 rule: a measured, lower-emphasis role that reaches the text minimum, or the scrim restored for Reset rows; (B) `OnSurfaceVariant` for disabled text buttons (the rule this ticket's fix section describes); (C) Dim the container, not the label
- Evidence: brief in the ticket, lines 69 to 80; cites `docs/decisions/0018-disabled-reset-cue-restored.md`; also cites `components/button/disabled.rs` (short or outdated path, not found as written)
- **Decision:** The rule of decision 0018 applies to a disabled Reset label: a lower-emphasis role that reaches the text minimum, or the scrim.
- Reason: The owner accepted it on 2026-12-01.
- Confidence: high.

**Q2. The opts-gui crate budget is too small for the change (blocker)**

- Options: (A) Raise the opts-gui budget; (B) Cut about 84 lines from opts-gui elsewhere first; (C) Move the disabled-label code into another crate that has room
- Evidence: brief in the ticket, lines 82 to 92; cites `docs/dev/research/iss056-2026-12-24.md`; also cites `docs/dev/crate-budget.txt` (short or outdated path, not found as written)
- **Decision:** The crate budget no longer blocks this change.
- Reason: `docs/dev/crate-budget.txt` does not exist and `scripts/structure_audit.py` has no crate budget. This differs from the brief, which would raise a budget that is gone. See OPTS-061 Q2.
- Confidence: high. Would change it: The owner wants a crate budget back.

### OPTS-058: MAN EN92 bus roof is partially transparent

[Ticket](../planning/issues/bugs/OPTS-058-man-en92-roof-transparent.md)

**Q1. May the repository read the roof material's alpha from the binary `.o3d` file?**

- Options: (A) Allow a read of the diffuse alpha with the existing `o3d_materials` tool; (B) Reproduce in the game first: record the camera position and the material from the game, no binary read; (C) Close as intended model transparency
- Evidence: brief in the ticket, lines 82 to 96; cites `crates/opts-bevy/src/material.rs:48`
- **Decision:** Reproduce in the game first and record camera position and material; no binary read for now.
- Reason: It may settle the cause without touching the policy question, which stays with OPTS-347.
- Confidence: medium. Would change it: The game run cannot show the cause.

### OPTS-060: Barriers at Falkensee Bahnhof are turned wrongly

[Ticket](../planning/issues/bugs/OPTS-060-falkensee-barriers-orientation.md)

**Q1. Is the 90-degree turn of the Falkensee arms the right orientation?**

- Options: (A) Accept the fix in `89c0025f` after one game check at Falkensee Bahnhof; (B) Compare with the Spandau barriers (OPTS-059, not in this group) first, and use the same rule; (C) Reopen the cause analysis (`origin_from_mesh`, anim rotation; ticket lines 37-41)
- Evidence: brief in the ticket, lines 50 to 61; also cites `tile/tests.rs` (short or outdated path, not found as written)
- **Decision:** Accept the fix in `89c0025f` after one game check at Falkensee Bahnhof, and record the parent-commit test failure.
- Reason: The fix has a test; only the picture is unconfirmed.
- Confidence: medium. Would change it: The arms still look wrong.

### OPTS-070: Tile streaming has no async chunk jobs and no opts-bevy module

[Ticket](../planning/issues/tasks/OPTS-070-tile-streaming-async-jobs.md)

**Q1. Is async tile decoding still needed after M-0089?**

- Options: (A) Close the async item as not needed; (B) Keep the partial async parse and record it as done for the parse step; (C) Build full async tile build
- Evidence: brief in the ticket, lines 69 to 80; cites `crates/opts-world-load/src/tile/streaming.rs:19-34`
- **Decision:** The async parse counts as done for the parse step; async decoding waits for the second-map measurement.
- Reason: No number shows that it is still needed.
- Confidence: medium. Would change it: The measurement.

**Q2. Is one Spandau run enough for the "Done when" measurement?**

- Options: see the brief
- Evidence: brief in the ticket, lines 82 to 84
- **Decision:** One Spandau run is not enough: also a second map, traffic on, and prefetch on and off.
- Reason: The research asks for these settings.
- Confidence: medium.

**Q3. Which test does the card name?**

- Options: (A) change the card to name the existing coordinator test, and add a new streaming test as a separate item; (B) add a streaming test under the same name
- Evidence: brief in the ticket, lines 86 to 92; cites `crates/opts-bevy/tests/map_stream_sync.rs`
- **Decision:** The card names the existing coordinator test; a streaming test is a separate item.
- Reason: The names stay true.
- Confidence: high.

### OPTS-071: One height service, normal stitching, water waves and the Rheinhausen floating object

[Ticket](../planning/issues/bugs/OPTS-071-terrain-height-service-and-water.md)

**Q1. Which height service becomes the single source?**

- Options: (A) `GroundIndex` becomes the service (add `height_at`; it already holds a `GroundElevationQuery`); (B) `GroundElevationQuery` in `opts-bevy` becomes the service and the game moves to it; (C) Keep both and add a parity test that both return the same height
- Evidence: brief in the ticket, lines 75 to 83; cites `crates/opts-bevy/src/terrain_query.rs`, `docs/dev/research/iss070-071-terrain-streaming-2026-12-23.md`
- **Decision:** `GroundIndex` becomes the height service, after a parity test of both paths.
- Reason: It already holds the elevation query.
- Confidence: medium. Would change it: The parity test fails.

**Q2. Water waves: fragment-shader waves, or flat by decision?**

- Options: (A) Fragment-shader waves (research §4.3); (B) Record the water as flat by decision; (C) Vertex waves on a finer grid
- Evidence: brief in the ticket, lines 85 to 92
- **Decision:** Water is flat by decision for now.
- Reason: No screenshot shows it as a defect, and the grid is too coarse for vertex waves.
- Confidence: medium. Would change it: A screenshot that shows a defect.

**Q3. Rheinhausen floating object and the seam screenshot**

- Options: (A) wait for the reproduction (recommended); (B) close as not reproducible after a fixed period
- Evidence: brief in the ticket, lines 94 to 100
- **Decision:** The Rheinhausen item waits for a reproduction.
- Reason: Closing could hide a real defect.
- Confidence: medium.

### OPTS-072: AI traffic control methods, splines, legacy AI lists and calibration

[Ticket](../planning/issues/tasks/OPTS-072-ai-traffic-control-and-calibration.md)

**Q1. Which `traffic.*` control methods are in scope?**

- Options: (A) Add one read-only `traffic.density`; (B) Record the checklist as met with the three existing methods; (C) Build the full list the checklist might name
- Evidence: brief in the ticket, lines 72 to 83; cites `docs/dev/research/iss072-078-ai-traffic-2026-12-23.md`
- **Decision:** Add one read-only `traffic.density`.
- Reason: Smallest addition that meets the need.
- Confidence: medium. Would change it: The M-0049 checklist names another method.

**Q2. `[splinehelper]` arms: an AI-script item or a road item?**

- Options: (A) Move the item out of the AI-script card into the road or junction work, and record the corpus count as a to-do; (B) Implement the arms now
- Evidence: brief in the ticket, lines 85 to 93
- **Decision:** `[splinehelper]` arms are a road item; the milestone stays to be assigned.
- Reason: They are not driven by AI scripts.
- Confidence: medium.

**Q3. Legacy `[ailist]` is read, so the "still skipped" claim is stale.**

- Options: (A) close as read, and fix the M-0049 line; (B) keep open until a corpus scan
- Evidence: brief in the ticket, lines 95 to 99; cites `crates/opts-omsi-map/src/formats/map/lists.rs`, `docs/src/roadmap/phase-4/M-0049.md:42`
- **Decision:** Close the `[ailist]` point as read and fix the M-0049 line.
- Reason: The code reads it.
- Confidence: high.

**Q4. Calibration of `trafficdensity` against OMSI (Q-AI04, `docs/src/roadmap/phase-4/M-0049.md:52`).**

- Options: (A) run the OMSI measurement and record the answer; (B) record Q-AI04 as answered by the code's own baseline, and mark the OMSI calibration as not planned
- Evidence: brief in the ticket, lines 101 to 109; cites `docs/src/roadmap/phase-4/M-0049.md:52`
- **Decision:** Q-AI04 is answered by the code's baseline; OMSI calibration is not planned.
- Reason: No reference run exists.
- Confidence: medium. Would change it: A reference run.

### OPTS-073: Sound events are not wired: announcements, mixer inputs, force feedback, squeal, scenery and AI gaps

[Ticket](../planning/issues/gaps/OPTS-073-sound-events-not-wired.md)

**Q1. Force feedback scope. Description item 3 says it depends on the input work in M-0035. Landed so far: vibration variables (`4f9ed6a7`).**

- Options: (A) Keep the `FF_Vib_*` outputs as read-only values now; defer the wheel output to M-0035; (B) Full force feedback now; (C) Out of scope
- Evidence: brief in the ticket, lines 73 to 78
- **Decision:** `FF_Vib_*` stay read-only values; wheel output waits for M-0035.
- Reason: The device work belongs there.
- Confidence: medium.

**Q2. Brake squeal data field and AI retarder mode 5 (Q-AU06). The ticket rates the squeal data field as low confidence and mode 5 as open.**

- Options: (A) Take a decision in M-0140 first, then code; (B) Code now from the AI configuration; (C) Drop squeal
- Evidence: brief in the ticket, lines 80 to 85
- **Decision:** M-0140 decides the squeal field and retarder mode 5 before any code.
- Reason: The evidence for both is weak.
- Confidence: medium.

**Q3. `[onlyone]`, `[checkloading]` and clip eviction. Parsed but unused, and no eviction code. Options: (A) implement; (B) record as out of scope for M-0102. *Recommendation:* B for now, unless the owner knows a bus content that needs …**

- Options: (A) implement; (B) record as out of scope for M-0102
- Evidence: brief in the ticket, lines 87 to 87
- **Decision:** `[onlyone]`, `[checkloading]` and eviction are out of scope for M-0102.
- Reason: No known content needs them.
- Confidence: medium. Would change it: A bus that needs them.

**Q4. Announcement edge cases (Q-EV-5, Q-EV-6). A missing file and overlapping payloads. The ticket says an OMSI experiment is needed. Options: (A) owner runs the experiment; (B) build a default (skip a missing file with a log line; …**

- Options: (A) owner runs the experiment; (B) build a default (skip a missing file with a log line; let overlaps play together), then test against the experiment later
- Evidence: brief in the ticket, lines 89 to 93; cites `crates/opts-game/src/player_sound.rs:13`, `crates/opts-bevy/src/vehicle_script/system.rs:84`, `crates/opts-world-load/src/traffic/ai_script/frame.rs:98`
- **Decision:** Default: a missing file is skipped with a log line, and overlapping announcements play together.
- Reason: Safe until the OMSI experiment.
- Confidence: medium. Would change it: The experiment.

### OPTS-074: Vehicle controls, start procedures and dashboard displays: open items

[Ticket](../planning/issues/bugs/OPTS-074-vehicle-controls-and-dashboard-open-items.md)

**Q1. Build the per-vehicle key-to-trigger override table?**

- Options: (A) Build the table now; (B) Document the limit and close the item until a vehicle needs it; (C) Defer to M-0141 with a named trigger (the first vehicle that fails)
- Evidence: brief in the ticket, lines 66 to 74; cites `docs/src/roadmap/phase-4/M-0141.md:7`, `docs/dev/research/iss074-2026-12-24.md`
- **Decision:** No per-vehicle key table; it goes to M-0141, triggered by the first vehicle that fails.
- Reason: No vehicle in the evidence needs it.
- Confidence: medium. Would change it: Such a vehicle.

**Q2. Board checks: E2 and E3 argument semantics, the frame budget, and the HH109 text**

- Options: (A) decide them from the OMSI reference (must be a description, not copied content); (B) record them as open
- Evidence: brief in the ticket, lines 76 to 82
- **Decision:** The frame budget is 1 ms; E2 and E3 stay ❓; the HH109 text needs a screenshot.
- Reason: `standards.md:791` already sets 1 ms per UI system. The brief asked the owner for a number.
- Confidence: medium. Would change it: A measured cost above 1 ms.

### OPTS-075: Trailer-front seam (pitch and roll) and the trailers the data does not yet support

[Ticket](../planning/issues/bugs/OPTS-075-trailer-front-seam-and-couple-front.md)

**Q1. What tolerance applies to the pitch and roll seam, and are the numbers recorded?**

- Options: (A) State the tolerance in the articulation spec, run the existing 48-case sweep, and record the pitch and roll numbers on M-0053; (B) Extend the sweep with new pitch and roll cases; (C) Keep the seam open until a game check
- Evidence: brief in the ticket, lines 66 to 75; cites `docs/dev/research/iss075-2026-12-24.md`
- **Decision:** The seam tolerance for pitch and roll is 0.2°, the value V2 uses for yaw; the 48-case sweep is run and recorded on M-0053.
- Reason: `articulation-physics.md:126`. Applying the yaw value to pitch and roll is an inference; the brief gives no number.
- Confidence: low. Would change it: The sweep fails at some speeds without a visible gap.

**Q2. Keep `[couple_front]` and parked trailers closed on evidence?**

- Options: (A) Close them on the recorded evidence (no data path in the installation; decision 2026-10-31) and write the search down; (B) Keep them open until new data appears; (C) Parse and use `[couple_front]` now
- Evidence: brief in the ticket, lines 77 to 85
- **Decision:** Close `[couple_front]` and parked trailers on the recorded evidence, and write the search down.
- Reason: The installation has no data path for them (2026-10-31).
- Confidence: medium. Would change it: Content that uses them.

**Q3. In-game check at two speeds on a trailer bus**

- Options: see the brief
- Evidence: brief in the ticket, lines 87 to 91
- **Open.** Recommendation: Drive one trailer bus at two speeds.
- Reason: It needs a game run.

### OPTS-076: Pedestrians: crossings and signals, holidays, separation and LOD

[Ticket](../planning/issues/tasks/OPTS-076-pedestrians-crossings-holidays-lod.md)

**Q1. What does a walker do at a signal-controlled crossing?**

- Options: (A) Hold on red and yellow before the crossing (the research's rule); (B) Walkers ignore the signal and cross freely; (C) Walkers yield to traffic only
- Evidence: brief in the ticket, lines 66 to 75; cites `docs/dev/research/iss076-pedestrians-2026-12-23.md`, `crates/opts-sim-pedestrian/src/pedestrian/mod.rs`
- **Decision:** Walkers hold on red and yellow before the crossing.
- Reason: It matches the Done-when line.
- Confidence: medium. Would change it: OMSI's path direction contradicts the stop-line end.

**Q2. Holidays: change nothing, or add a holiday curve?**

- Options: (A) Record holidays as a no-op for walkers and close the holiday item; (B) Add a holiday curve key
- Evidence: brief in the ticket, lines 77 to 85; cites `docs/decisions/0015-holidays-deferred-in-day-rule.md`
- **Decision:** Holidays change nothing for walkers; close the item.
- Reason: No data source calls for a curve.
- Confidence: medium.

**Q3. LOD model.**

- Options: (A) accept the frozen-beyond-60 m rule until measured; (B) measure on a dense tile first, then choose
- Evidence: brief in the ticket, lines 87 to 91
- **Decision:** Keep the pose frozen beyond 60 m until a dense tile is measured.
- Reason: It exists, and nothing shows it is wrong.
- Confidence: medium. Would change it: The measurement.

**Q4. Should AI traffic yield to walkers?**

- Options: see the brief
- Evidence: brief in the ticket, lines 93 to 97
- **Decision:** AI traffic yielding to walkers is out of M-0050, with a note.
- Reason: The Done-when does not name it.
- Confidence: medium. Would change it: The owner wants it in the milestone.

### OPTS-077: Passengers: the cash desk and open boarding items

[Ticket](../planning/issues/tasks/OPTS-077-cash-desk-and-boarding-gaps.md)

**Q1. What does the player do at the cash desk, and what do passengers pay?**

- Options: (A) Write the spec for the interaction, then build it on the existing fare code; (B) Close the cash desk as "model only" for now
- Evidence: brief in the ticket, lines 57 to 65; cites `docs/src/simulation/passengers.md`
- **Decision:** The interaction gets a spec first and is then built on the existing fare code, when M-0101 is the next active work.
- Reason: The player's action is not defined anywhere.
- Confidence: medium.

**Q2. The E6 note: write it or withdraw the claim?**

- Options: (A) withdraw the claim from the docs; (B) Run E6 and write the note
- Evidence: brief in the ticket, lines 67 to 71; cites `docs/src/roadmap/phase-4/M-0101.md:36`
- **Decision:** Withdraw the E6 claim from the docs.
- Reason: No such note was found.
- Confidence: high. Would change it: The note turns up.

**Q3. Driver-facing ticket part (`GivenTicket`).**

- Options: see the brief
- Evidence: brief in the ticket, lines 73 to 77
- **Decision:** OPTS-027 owns the `GivenTicket` test; OPTS-077 owns the interaction.
- Reason: It ends the double ownership.
- Confidence: medium.

### OPTS-078: AI scripts near the player: unscheduled AI, the pedal path, and the kinematic model

[Ticket](../planning/issues/tasks/OPTS-078-ai-scripts-near-the-player.md)

**Q1. How is the load-time gate tested?**

- Options: (A) A predicate `!scheduled && is_fallback(path)` in `ai_script/fallback.rs`, unit-tested in the crate; (B) A `test-support` feature that exposes the spawn path; (C) An App-level integration test
- Evidence: brief in the ticket, lines 71 to 80; cites `crates/opts-world-load/src/traffic/spawn/agent/place.rs:92`; also cites `ai_script/fallback.rs` (short or outdated path, not found as written)
- **Decision:** The gate is a unit-tested predicate in `ai_script/fallback.rs`.
- Reason: Small and testable in its crate.
- Confidence: medium. Would change it: The call site changes.

**Q2. Scheduled listed vehicles: keep them out of the drive, or give them the script?**

- Options: (A) keep out; (B) give them the drive
- Evidence: brief in the ticket, lines 82 to 88
- **Decision:** Scheduled listed vehicles stay out of the script drive.
- Reason: One source of acceleration.
- Confidence: medium.

**Q3. In-game check of criteria 1 and 2.**

- Options: see the brief
- Evidence: brief in the ticket, lines 90 to 94
- **Open.** Recommendation: Check criteria 1 and 2 in the game.
- Reason: It needs a game run.

### OPTS-081: In-game screenshot check of script-driven animation (SD200) is not done

[Ticket](../planning/issues/gaps/OPTS-081-script-animation-screenshot-check.md)

**Q1. How is the SD200 screenshot check done?**

- Options: (A) The owner runs the game at the listed positions and compares with owner-supplied reference screenshots; (B) Accept the desk review and close, noting the axis rules as unverified; (C) Drop the check; keep the tests as they are
- Evidence: brief in the ticket, lines 58 to 67; cites `docs/dev/research/decision-memos-2026-12-27.md`, `docs/src/roadmap/phase-4/M-0045.md:7`
- **Decision:** The owner compares the listed positions with their own reference screenshots; an agent prepares the list.
- Reason: References must not be extracted from an installation.
- Confidence: medium.

### OPTS-082: There is no Credits screen

[Ticket](../planning/issues/gaps/OPTS-082-credits-screen-missing.md)

**Q1. Is the Credits tab on the Help page enough?**

- Options: (A) Yes; close the item as done; (B) Add a main-menu Credits screen in the Phase 4 menu work; (C) Add it in a later phase
- Evidence: brief in the ticket, lines 55 to 60; cites `docs/src/roadmap/README.md`
- **Decision:** The Credits tab on the Help page is enough; a separate screen is out of scope.
- Reason: The tab is on master (`c782b47b`, `crates/opts-game/src/help/credits.rs`) and holds the content.
- Confidence: medium. Would change it: The owner wants a screen of its own.

**Q2. Which milestone?**

- Options: see the brief
- Evidence: brief in the ticket, lines 62 to 68; cites `docs/dev/research/iss082-2026-12-24.md`
- **Decision:** No new milestone.
- Reason: Follows Q1.
- Confidence: medium.

### OPTS-128: Feature: AI buses on the mini map and the full-size map

[Ticket](../planning/issues/stories/OPTS-128-feature-ai-buses-on-the-map.md)

**Q1. Is "map menu" the full-size map (F6)?**

- Options: see the brief
- Evidence: brief in the ticket, lines 261 to 261
- **Decision:** Yes, "map menu" is the full-size map (F6).
- Reason: Stages 3 and 4 are built on it.
- Confidence: medium. Would change it: The owner meant another map.

**Q4. Arrow shows heading only, or progress too?**

- Options: (A) heading only; (B) heading plus progress, which needs the next-stop data
- Evidence: brief in the ticket, lines 263 to 263
- **Decision:** Heading only.
- Reason: As built; progress needs next-stop data.
- Confidence: medium.

**Q5. Dot size fixed in pixels, or scaled with the visible radius?**

- Options: (A) fixed; (B) scaled
- Evidence: brief in the ticket, lines 265 to 265
- **Decision:** Fixed pixel size.
- Reason: As built; a look in the game is still due.
- Confidence: medium. Would change it: The dots are hard to read.

**Q6. Bus colour. Built: the existing route green. Options: (A) keep; (B) a new colour. *Recommendation:* A; the owner checks in the game. *If deferred:* A stays.**

- Options: (A) keep; (B) a new colour
- Evidence: brief in the ticket, lines 267 to 267
- **Decision:** Keep the route green.
- Reason: As built.
- Confidence: medium. Would change it: It is hard to tell from the route.

**Q7. Full-map limit. Built: every scheduled bus in view, at most 24 (`MAX_SCHEDULED`). Options: (A) the 24 cap; (B) nearest N, for example 12; (C) no cap. The redraw budget is 3 to 4.4 ms (ticket, …**

- Options: (A) the 24 cap; (B) nearest N, for example 12; (C) no cap
- Evidence: brief in the ticket, lines 269 to 269; cites `docs/src/architecture/minimap.md:120`
- **Decision:** Keep the cap of 24.
- Reason: It equals `MAX_SCHEDULED` and bounds the redraw cost.
- Confidence: medium. Would change it: A measured redraw above its budget.

**Q8. How much of the course does the hover show?**

- Options: (A) whole course; (B) next N stops; (C) scrolling label
- Evidence: brief in the ticket, lines 271 to 271
- **Decision:** Show the whole course; only the next N stops if long courses clip.
- Reason: As built.
- Confidence: medium. Would change it: Clipping in the game.

**Q9. Timetable text untranslated?**

- Options: (A) keep; (B) translate stop names (needs a source)
- Evidence: brief in the ticket, lines 273 to 273
- **Decision:** Timetable text stays as the map file gives it.
- Reason: No source for translations exists.
- Confidence: high.

**Q10. Per-bus delay in the hover?**

- Options: (A) no, for now; (B) yes, with new data plumbing
- Evidence: brief in the ticket, lines 275 to 275
- **Decision:** No delay in the hover for now.
- Reason: The record does not hold it, and it can be added later.
- Confidence: medium.

### OPTS-130: Texchange masters (`[newtexchangemaster]`) were not resolved, so their swaps fell back to the material colour

[Ticket](../planning/issues/bugs/OPTS-130-texchange-masters-not-resolved.md)

**Q1. How should the variable-driven selection of texchange masters work?**

- Options: (A) Keep entry 0 for every master (decision 0046); (B) Implement the variable lookup now with values 1 and up; (C) Verify the mapping first by reading the vehicle script that sets the variable (allowed for unit and logic, reported in own words, …
- Evidence: brief in the ticket, lines 52 to 61; cites `docs/decisions/0046-texchange-default-entry.md`, `docs/src/formats/text/texchange.md`
- **Decision:** Keep entry 0 (decision 0046), and confirm the mapping from the vehicle script before any lookup is built.
- Reason: Values 1 and up are unverified.
- Confidence: medium. Would change it: The script reading.

**Q2. Milestone for the ticket**

- Options: see the brief
- Evidence: brief in the ticket, lines 63 to 69
- **Decision:** M-0120 stays the milestone.
- Reason: The ticket already points there, and a new one adds nothing.
- Confidence: medium.

### OPTS-132: Glass material extension and routing

[Ticket](../planning/issues/tasks/OPTS-132-glass-ao-extension.md)

**Q1. Keep the occlusion-term fix (set `diffuse_occlusion` and `specular_occlusion` to 1), or switch to the normal override that OPTS-136 found to work?**

- Options: (A) Keep the occlusion-term fix as written; (B) Replace the plan with the normal override (OPTS-136), and rewrite Stories 1.1 and 1.2 to match; (C) Drop the extension and keep the current glass copy only
- Evidence: brief in the ticket, lines 59 to 65
- **Decision:** Replace the plan with the normal override of OPTS-136 and rewrite Stories 1.1 and 1.2.
- Reason: The research names it as the working fix.
- Confidence: high.

**Q2. Routing location: the ticket says `glass/sync.rs:18`, the research says the routing is in `glass_copy.rs`. Which one is the fix point?**

- Options: (A) Follow the research: fix the routing in `glass_copy.rs`, and correct the ticket's Story 1.2
- Evidence: brief in the ticket, lines 67 to 71; also cites `glass/sync.rs:18` (short or outdated path, not found as written)
- **Decision:** The fix point is `glass_copy.rs`; correct Story 1.2.
- Reason: The research traced the routing there.
- Confidence: medium.

### OPTS-133: Pure mapping and classification of the AO override

[Ticket](../planning/issues/tasks/OPTS-133-glass-ao-classification.md)

**Q1. Write the pure classification function and its tests now?**

- Options: (A) Yes: add the pure function in `glass/look.rs` and tests for glass, mirror, plain and water; (B) No: leave the rule inside `glass_copy_of` and add only the tests through the function
- Evidence: brief in the ticket, lines 58 to 63; also cites `glass/look.rs` (short or outdated path, not found as written)
- **Decision:** Write the pure classification function and its tests.
- Reason: The exclusions are untested.
- Confidence: medium.

### OPTS-134: Interplay with the ambient occlusion setting

[Ticket](../planning/issues/tasks/OPTS-134-glass-ao-interplay.md)

**Q1. Add the two interplay tests (override with AO off; no change with `msaa4`)?**

- Options: (A) Yes: add both tests; (B) Accept the desk note and skip the tests
- Evidence: brief in the ticket, lines 58 to 63
- **Decision:** Add both interplay tests.
- Reason: The `msaa4` claim has no test.
- Confidence: medium.

### OPTS-135: Visual check of glass with ambient occlusion

[Ticket](../planning/issues/tasks/OPTS-135-glass-ao-visual-check.md)

**Q1. Which sign-off counts: the owner's acceptance of the images on 2026-12-04, or a new look after Story 4.1 is re-run?**

- Options: (A) The 2026-12-04 acceptance counts; close the ticket now; (B) Re-run Story 4.1 (AO on and off, cabin pose, same crop), record the numbers, then the owner looks once more; (C) Close as "no speckle, numbers in OPTS-136", without Story 4.1
- Evidence: brief in the ticket, lines 59 to 65
- **Decision:** Repeat Story 4.1 and record the numbers; then the owner looks once more.
- Reason: M-0175 asks for a sign-off that the ticket does not have.
- Confidence: medium. Would change it: The owner lets the look of 2026-12-04 stand.

**Q2. Bookkeeping: record the result in M-0122 Notes and the board.**

- Options: see the brief
- Evidence: brief in the ticket, lines 67 to 70
- **Decision:** After Q1, one line in M-0122 with the commit; the board is generated from the ticket.
- Reason: Board rule.
- Confidence: high.

### OPTS-136: Window glass brightens and speckles with screen-space ambient occlusion on

[Ticket](../planning/issues/bugs/OPTS-136-glass-brightens-with-ao.md)

**Q1. Which fix for the glass brightening with AO on?**

- Options: (A) Glass shader sets the pane's shading normal to its own world normal (`glass_ao.wesl`); (B) Disable the normal prepass when AO is on; (C) Accept the brightening
- Evidence: brief in the ticket, lines 89 to 97; cites `crates/opts-bevy/src/shaders/glass_ao.wesl`
- **Decision:** The pane's shading normal is its own world normal.
- Reason: Measured and reversible.
- Confidence: high.

**Q2. The acceptance limit is below the measured run-to-run noise**

- Options: (A) Raise the limit to cover the measured noise (for example 1 %, with the reason recorded); (B) Reduce the noise (fixed seed, more repeats, median); (C) Keep 0.5 % and accept that the test may fail for noise
- Evidence: brief in the ticket, lines 99 to 109
- **Decision:** Reduce the noise first (fixed seed, repeats, median); raise the limit only if 0.5 % stays out of reach.
- Reason: The noise of 0.45 to 0.81 % makes the limit unreliable.
- Confidence: medium. Would change it: The noise stays above 0.5 %.

### OPTS-137: Pool the glass copies per base material

[Ticket](../planning/issues/tasks/OPTS-137-glass-copy-pool.md)

**Q1. Fix the pool gap for the `OPTS_INSTANCING`-off path now, or accept it for M-0176?**

- Options: (A) Fix: key the pool so it also reuses copies when the instancing switch is off, and add a loader-path test; (B) Accept and document the gap; close the story
- Evidence: brief in the ticket, lines 53 to 58
- **Decision:** Fix the pool on the path without instancing.
- Reason: The ticket's goal is not met there.
- Confidence: medium.

**Q2. Add a test for the loader path (no test covers it).**

- Options: see the brief
- Evidence: brief in the ticket, lines 60 to 63
- **Decision:** Yes, with the fix.
- Reason: No test covers that path.
- Confidence: medium.

### OPTS-138: Glass copies on traffic vehicles

[Ticket](../planning/issues/tasks/OPTS-138-glass-coverage-traffic.md)

**Q1. Run the visual check of a traffic bus at 20 to 30 m, AO on and off, and who runs it?**

- Options: (A) Agent runs it with the paired method used in OPTS-141 (same traffic, AO on and off); (B) Owner runs it
- Evidence: brief in the ticket, lines 57 to 62
- **Decision:** An agent runs the paired check; the owner looks at the pair.
- Reason: The method of OPTS-141 exists.
- Confidence: medium.

**Q2. Which vehicles on the list of glass-named files are traffic vehicles, and which belong to the player's bus?**

- Options: (A) Agent checks by vehicle folder, read-only
- Evidence: brief in the ticket, lines 64 to 70
- **Decision:** An agent sorts the vehicles by folder, read-only.
- Reason: It is needed to choose the right vehicle.
- Confidence: medium.

### OPTS-140: Glass copies on scenery and tile vehicle models, and the visual checks

[Ticket](../planning/issues/tasks/OPTS-140-glass-coverage-scenery.md)

**Q1. Story 4.1's last box (scenery light maps and the copy): close it, since decision 0072 has settled it?**

- Options: (A) Rewrite Story 4.1 to say: light-mapped scenery glass is driven through its copy (decision 0072); tick the box with the OPTS-144 …; (B) Leave it unticked until the night capture in OPTS-144 is done
- Evidence: brief in the ticket, lines 61 to 68
- **Decision:** Rewrite Story 4.1 to follow decision 0072, and tick it with the OPTS-144 reference.
- Reason: The present text states a wrong rule.
- Confidence: high.

**Q2. Schedule the four visual checks and the owner's look before M-0176 closes.**

- Options: (A) One game session covers the cabin pose, the facade and the night check; traffic and train follow OPTS-141 and OPTS-142
- Evidence: brief in the ticket, lines 70 to 76
- **Decision:** One game session covers cabin, facade and night; traffic and trains follow OPTS-141 and OPTS-142. The owner's look stays open.
- Reason: Fewest sessions.
- Confidence: medium.

### OPTS-141: Visual check: AI traffic vehicles with and without AO

[Ticket](../planning/issues/tasks/OPTS-141-glass-visual-traffic.md)

**Q1. Is the traffic glass check done for now (two passing pairs), or does it need the larger change (option 1)?**

- Options: (A) Close the traffic check on the two pairs; open a new issue for the 38 skipped parts and for the pre-existing sync gap; (B) Do option 1 now (change the gate in `glass_copy.rs:24-27`, scale the copy in `vehicle_alpha_scale_system`, add tests); (C) Keep the ticket open until more vehicles are paired
- Evidence: brief in the ticket, lines 70 to 78
- **Decision:** The two passing pairs are enough; the 38 skipped parts and the sync gap get a ticket.
- Reason: The probe says the larger change would not help this glass.
- Confidence: medium. Would change it: The owner sees a fault in the pairs.

**Q2. Look at the van and Civic pair with the owner before closing (Story 1.2 last box, and "Done when").**

- Options: see the brief
- Evidence: brief in the ticket, lines 80 to 83
- **Open.** Recommendation: Look at the two pairs and confirm.
- Reason: An owner look.

**Q3. The coordinate-mapping note (Story 1.1, last box).**

- Options: see the brief
- Evidence: brief in the ticket, lines 85 to 90
- **Decision:** An agent writes the mapping note in `docs/dev/`.
- Reason: It exists only in the ticket.
- Confidence: high.

### OPTS-142: Visual check: train windows from a platform, with and without AO

[Ticket](../planning/issues/tasks/OPTS-142-glass-visual-trains.md)

**Q1. Is a train window check required for M-0176, or can the desk result stand?**

- Options: (A) Require the capture; agent finds the train in a game session (rail agents in `traffic.dump`, or the rail AI pool); (B) Accept the desk result and the paired method from OPTS-141 as the check for trains, and close the window check as "not in the …
- Evidence: brief in the ticket, lines 54 to 61
- **Decision:** Require the train capture, limited to one session; then the desk result stands, and the ticket says so.
- Reason: It bounds the effort.
- Confidence: medium.

**Q2. Owner's look before closing.**

- Options: see the brief
- Evidence: brief in the ticket, lines 63 to 66
- **Open.** Recommendation: Look at the capture once it exists.
- Reason: An owner look.

### OPTS-143: Visual check: scenery facade with glass windows at street level, with and without AO

[Ticket](../planning/issues/tasks/OPTS-143-glass-visual-scenery.md)

**Q1. Confirm the facade decision (0085, option A: one facade near the route), made under a delegation.**

- Options: (A) Confirm option A; the owner's delegation stands; (B) Ask for two facades (option B); (C) Test image only (option C). Not recommended: the memo says it makes the check useless
- Evidence: brief in the ticket, lines 55 to 61
- **Decision:** Confirm decision 0085: one facade near the route, recorded with its position.
- Reason: A test image would not check real content.
- Confidence: medium.

**Q2. Owner's look at the with-AO and without-AO capture.**

- Options: see the brief
- Evidence: brief in the ticket, lines 63 to 66
- **Open.** Recommendation: Look at the captures once they exist.
- Reason: An owner look.

### OPTS-144: Scenery light maps on glass parts: check the exclusion

[Ticket](../planning/issues/tasks/OPTS-144-scenery-light-map-glass.md)

**Q1. Night capture: which scenery glass part, and who checks it?**

- Options: (A) Agent captures at night on one station pane with AO on and off; records numbers; owner looks; (B) Owner checks only, without numbers
- Evidence: brief in the ticket, lines 71 to 78
- **Decision:** An agent captures one station pane at night with AO on and off and records the numbers. The owner's look stays open.
- Reason: The change is unchecked at night.
- Confidence: medium.

**Q2. Correct OPTS-140's stale wording (its "exclusion" statement).**

- Options: see the brief
- Evidence: brief in the ticket, lines 80 to 83
- **Decision:** Correct the wording in OPTS-140 (its Q1).
- Reason: The two tickets disagree.
- Confidence: high.

### OPTS-146: The in-game Settings pane does not scroll

[Ticket](../planning/issues/bugs/OPTS-146-settings-pane-does-not-scroll.md)

**Q1. How is the real mouse wheel in the game checked?**

- Options: (A) The owner runs one real-mouse wheel check on the Graphics page at 1920x1080; (B) Add a cursor command to the control protocol and test the wheel headless; (C) Close with the headless tests and the key check as evidence
- Evidence: brief in the ticket, lines 83 to 94; cites `crates/opts-game/src/settings_screen/page/systems.rs:117`, `crates/opts-game/src/settings_screen/tests/scroll_keys.rs`
- **Decision:** The owner makes one real-mouse check on the Graphics page at 1920x1080.
- Reason: Cheaper than a synthetic device.
- Confidence: medium.

### OPTS-148: Snow on splines, roads and trees appears and disappears with the camera distance

[Ticket](../planning/issues/bugs/OPTS-148-snow-cover-flickers-with-camera-distance.md)

**Q1. Which mechanism makes the snow appear and disappear with distance?**

- Options: (A) LOD band switch on trees (trace row 23): a band mesh without a `WinterSnow` texture variant; (B) Script-tick delay on a snow-driven `[visible]` rule (rows 25-27): up to 2 s late for far scripted objects; maybe never for …; (C) Fog or puddles (rows 29-30), which are distance rules but not snow cover
- Evidence: brief in the ticket, lines 128 to 139; cites `crates/opts-bevy/src/scenery_runtime/lod.rs`, `docs/dev/research/iss148-2026-12-24.md`
- **Decision:** No fix before the three captures of Story 3.1; they choose between A and B.
- Reason: The mechanism is unknown.
- Confidence: medium. Would change it: The captures.

### OPTS-149: Rain shows inside the bus, the snow setting seems to do nothing, and falling snow reads as rain

[Ticket](../planning/issues/bugs/OPTS-149-weather-rain-and-snow-flakes-in-the-cab.md)

**Q1. How is rain kept out of the cab?**

- Options: (A) Exclude the falling-particle layer when the camera is inside the cab (hide or cull it by camera mode); (B) Keep the particle layer and rely on the window overlays for the windscreen; (C) Accept the behaviour and record it. Contradicts the owner's 2026-12-21 decision; not recommended
- Evidence: brief in the ticket, lines 186 to 195; cites `crates/opts-game/src/in_game/weather/precip/layer.rs:253-264`, `crates/opts-bevy/src/view_scope.rs:56-80`; also cites `precip/system.rs` (short or outdated path, not found as written)
- **Decision:** Hide the falling particles when the camera is in the cab, and check the windscreen with overlay Off and Full.
- Reason: It meets the owner's decision of 2026-12-21.
- Confidence: medium. Would change it: Rain disappears from the view through the windscreen.

**Q2. Do snow flakes need their own material?**

- Options: (A) No. The code already gives snow its own dot material (`precip/assets.rs:89-92`, cited; the trace says snow is not drawn with the …; (B) Give flakes a motion-independent look (a decision file under `docs/decisions/`)
- Evidence: brief in the ticket, lines 197 to 203; also cites `precip/assets.rs:89-92` (short or outdated path, not found as written)
- **Decision:** No new snow material; record a short motion clip first.
- Reason: Snow already has its own; the streak may be motion blur.
- Confidence: medium. Would change it: The clip.

**Q3. Wording of the snow-setting rule for the player**

- Options: (A) accept the wording; (B) show an in-game message when the setting has no effect
- Evidence: brief in the ticket, lines 205 to 212
- **Decision:** Accept the proposed wording, in English and German; no in-game message.
- Reason: It states what the setting does.
- Confidence: medium.

### OPTS-150: Exhaust puffs are plain grey spheres, not smoke

[Ticket](../planning/issues/bugs/OPTS-150-exhaust-puffs-are-plain-spheres.md)

**Q1. Which look target: realistic or stylised?**

- Options: (A) Realistic: grey-white, soft, slow expansion; (B) Stylised: clearly readable puffs at a distance
- Evidence: brief in the ticket, lines 57 to 63
- **Decision:** Realistic: grey-white, soft, slow expansion.
- Reason: The report is about not looking like smoke.
- Confidence: medium. Would change it: The owner prefers a stylised look.

**Q2. Frame-time budget and the texture source**

- Options: (A) keep 0.3 ms per frame at ten vehicles, measured at cap 12 and cap 48 (M-0117 criterion 5, decision 0064 point 4); (B) another target
- Evidence: brief in the ticket, lines 65 to 70
- **Decision:** 0.3 ms per frame at ten vehicles, and a texture generated in code.
- Reason: Decision 0064 point 4 has the figure; a generated file is clean-room.
- Confidence: medium.

**Q3. Custom shader, and who signs off the captures**

- Options: see the brief
- Evidence: brief in the ticket, lines 72 to 76
- **Decision:** Start with `StandardMaterial`; a custom shader only if the captures need it. The owner signs the captures off.
- Reason: Least code.
- Confidence: medium. Would change it: The captures.

**Q4. Should the OMSI `[smoke]` fields drive the look?**

- Options: see the brief
- Evidence: brief in the ticket, lines 78 to 83; cites `docs/src/formats/text/vehicles/model_cfg.md`
- **Decision:** Not now.
- Reason: The meaning of the `[smoke]` fields is open.
- Confidence: high. Would change it: The fields are understood.

### OPTS-151: The MAN SD200 creeps from rest in neutral and in drive with the pedal released

[Ticket](../planning/issues/bugs/OPTS-151-bus-creeps-in-neutral-and-on-flat-ground.md)

**Q1. How is neutral reached for the scripted drive?**

- Options: (A) Keep the OPTS-side cut of scripted torque at zero throttle (current fix); (B) Use a neutral trigger the vehicle has. The ticket says `model_SD77.cfg:845-902` defines no `automatic_N` (cited, unverified …; (C) Both: A now, and read the main script (in own words, under ADR-0002 and CLAUDE.md §8) to confirm how the selector and torque react
- Evidence: brief in the ticket, lines 81 to 88
- **Decision:** Keep the present rule, and confirm it by reading the main script, reported in our own words.
- Reason: It is tested; the reading checks that it hides nothing.
- Confidence: medium. Would change it: The reading.

**Q2. Does the stop brake need its own state?**

- Options: see the brief
- Evidence: brief in the ticket, lines 90 to 94
- **Decision:** The parking brake serves as the stop brake.
- Reason: It meets the owner's decision without new state.
- Confidence: medium. Would change it: A need for a separate brake.

**Q3. Game measurements and the owner's look**

- Options: see the brief
- Evidence: brief in the ticket, lines 96 to 101
- **Open.** Recommendation: Measure in the game and have the owner look.
- Reason: It needs a game run.

### OPTS-153: Rail vehicles drive on the normal railroads, not on their own track

[Ticket](../planning/issues/bugs/OPTS-153-rail-trains-on-normal-tracks.md)

**Q1. Is a compile failure on the parent commit acceptable evidence for the placement test?**

- Options: (A) Accept it and record the reason in the commit body; (B) Rewrite the test to fail on an assertion on the parent commit (for example by calling the old spawn path)
- Evidence: brief in the ticket, lines 132 to 139
- **Decision:** Rewrite the test so that it fails on an assertion on the parent commit.
- Reason: BOARD DoD 10 asks for the assertion text.
- Confidence: high.

**Q2. Does unscheduled rail AI also keep to its group's track?**

- Options: see the brief
- Evidence: brief in the ticket, lines 141 to 146
- **Decision:** Check one game log for an unscheduled spawn; until then the rule covers scheduled trips only.
- Reason: No file states the other case.
- Confidence: medium. Would change it: The log.

**Q3. Wuppertal2 game check**

- Options: see the brief
- Evidence: brief in the ticket, lines 148 to 153
- **Open.** Recommendation: Check Wuppertal2 in the game.
- Reason: It needs a game run.

### OPTS-195: Spurhalteassistent (lane-keeping assist)

[Ticket](../planning/issues/tasks/OPTS-195-spurhalteassistent-lane-keeping.md)

**Q1. Is the `[path]` width the full lane width?**

- Options: (A) Assume it is, and use it for the clearance threshold (current code path); (B) Check a corpus of installed scenery files (read the field and compare with published German lane widths of 2.75 to 3.75 m, from …; (C) Use a fixed default lane width for the clearance and ignore the field
- Evidence: brief in the ticket, lines 73 to 81; cites `crates/opts-traffic-lanes/src/graph/segment.rs:45`
- **Decision:** Check a set of installed scenery files; 2.5 m stays the fallback.
- Reason: The meaning of the width is unverified.
- Confidence: medium. Would change it: The check.

**Q2. HUD indicator**

- Options: (A) a small text or icon in the existing HUD; (B) a tone only
- Evidence: brief in the ticket, lines 83 to 85
- **Decision:** A small text or icon in the existing HUD, with a localisation key per state.
- Reason: It is visible without sound.
- Confidence: medium. Would change it: The owner's taste.

**Q3. In-game check**

- Options: see the brief
- Evidence: brief in the ticket, lines 87 to 91
- **Open.** Recommendation: Check the hint in the game.
- Reason: It needs a game run.

### OPTS-196: Passenger greeting: game-run check, spatial distance and voice licence (from M-0159 acceptance 2)

[Ticket](../planning/issues/tasks/OPTS-196-m0159-greeting-game-run-and-spatial-playback.md)

**Q1. What does "distance" mean in acceptance 2?**

- Options: see the brief
- Evidence: brief in the ticket, lines 75 to 77
- **Decision:** Decided by record 0088; the defaults stay.
- Reason: No open point.
- Confidence: high. Would change it: The game run.

**Q2. Licence of the voice files**

- Options: (A) Confirm the licence of the installed voice files in writing, with the licence text kept in the repository's notes, before any …; (B) Ship without the voice files (tone cue only, which the code already plays, `greeting.rs:44-46`); (C) Replace the voices with recordings the project owns
- Evidence: brief in the ticket, lines 79 to 87
- **Open.** Recommendation: Confirm the licence in writing; releases ship without the voice files until then.
- Reason: A licence question. The tone cue already works without the files.

**Q3. Dated game run**

- Options: see the brief
- Evidence: brief in the ticket, lines 89 to 93
- **Open.** Recommendation: A dated game run.
- Reason: It needs the game.

### OPTS-197: Mesh fidelity: project-lead sign-off and size-limit regression test (from M-0066)

[Ticket](../planning/issues/tasks/OPTS-197-m0066-lead-signoff-and-size-limit-test.md)

**Q1. Close item 2 by documentation?**

- Options: (A) Yes: update the ticket to cite the three tests (recommended); (B) Tighten the test with a reason (a fixture tied to the largest accepted mesh)
- Evidence: brief in the ticket, lines 57 to 64
- **Decision:** Cite the three tests in the ticket.
- Reason: They cover the limit; they were not run here.
- Confidence: medium.

**Q2. Project-lead sign-off**

- Options: (A) a written line in the ticket naming the map and position checked, or "no defect found"; (B) a play-through recorded with the map and position
- Evidence: brief in the ticket, lines 66 to 70
- **Open.** Recommendation: One dated line with map and position, or "no defect found".
- Reason: The project lead's sign-off.

**Q3. Chicago blocks (`DBC_Map`) and the distant view**

- Options: (A) accept the 30 m view and record MI-0039 as checked at that distance; (B) take the distant view and register the result
- Evidence: brief in the ticket, lines 72 to 74; cites `docs/src/quality/mesh-issue-registry.md:83`
- **Decision:** Take the distant view and register the result (MI-0039).
- Reason: The registry asks for it.
- Confidence: medium.

**Q4. Hamburg backdrops above the limit**

- Options: (A) keep the rejection as intended and correct the comment (recommended); (B) raise the limit with a reason and a test
- Evidence: brief in the ticket, lines 76 to 78
- **Decision:** Backdrops above 3,000 m stay rejected; correct the comment in `model.rs`.
- Reason: The docs call it intended.
- Confidence: medium. Would change it: A missing backdrop that matters.

**Q5. Audit rerun outlier count**

- Options: see the brief
- Evidence: brief in the ticket, lines 80 to 84; also cites `crates/opts-omsi/examples/mesh_audit.rs` (short or outdated path, not found as written)
- **Decision:** Repeat the audit once, without decoding, and record the count; no threshold.
- Reason: No basis for a threshold.
- Confidence: medium.

### OPTS-273: Doors 3 and 4 do not open with Shift+/ or Shift+*

[Ticket](../planning/issues/bugs/OPTS-273-doors-3-and-4-do-not-open-with-shift-or-shift.md)

**Q1. Which keys open doors 3 and 4?**

- Options: (A) Keep Shift (current, owner decision); (B) Return to Ctrl. Not recommended: the owner reported the problem with Shift, and the Ctrl defaults were the cause
- Evidence: brief in the ticket, lines 43 to 50; cites `crates/opts-game/src/vehicle_keys/table.rs:63`
- **Decision:** Keep Shift, and scan the whole key table for clashes.
- Reason: Owner decision; Ctrl was the cause.
- Confidence: high. Would change it: A clash.

**Q2. Verify in the game, and record the parent failure**

- Options: see the brief
- Evidence: brief in the ticket, lines 52 to 57
- **Open.** Recommendation: Check doors 3 and 4 in the game.
- Reason: It needs a game run.

### OPTS-274: Wipers cannot be switched on except with the W key

[Ticket](../planning/issues/bugs/OPTS-274-wipers-cannot-be-switched-on-except-with-the-w-key.md)

**Q1. Which key switches the wipers?**

- Options: (A) Ctrl+W (current); (B) A free single key (for example a numpad key); (C) A drive-control trigger (gamepad, M-0035)
- Evidence: brief in the ticket, lines 42 to 49; cites `crates/opts-game/src/vehicle_keys/table.rs:41`
- **Decision:** Ctrl+W; the gamepad follows later.
- Reason: Owner decision of 2026-12-31 (`vehicle-keys.md:87`).
- Confidence: high.

**Q2. Game check and the W key**

- Options: (A) record it in the commit body; (B) skip if it cannot be reproduced
- Evidence: brief in the ticket, lines 51 to 57
- **Decision:** Record the parent-commit failure. The game check stays open.
- Reason: BOARD DoD 10.
- Confidence: medium.

### OPTS-275: Vehicle list: long names are cut off

[Ticket](../planning/issues/bugs/OPTS-275-vehicle-list-long-names-are-cut-off.md)

**Q1. How should the list width handle long names?**

- Options: (A) Size the list to the longest name, with a cap; (B) Fixed width with an ellipsis and a tooltip with the full name; (C) Wrap names onto two lines
- Evidence: brief in the ticket, lines 39 to 49
- **Decision:** The list is as wide as the longest name, up to a cap; beyond it option B of the brief applies.
- Reason: It meets the expected behaviour.
- Confidence: medium.

### OPTS-276: Ahlheim V5 Eichenhöhe Bf: curbs below the ground; one slab over the road

[Ticket](../planning/issues/bugs/OPTS-276-ahlheim-v5-eichenhoehe-bf-curbs-below-the-ground-one-slab-over-the-roa.md)

**Q1. Fix the chained `[spline_h]` end height now, or reproduce first?**

- Options: (A) Fix the chained end height in `spline_end_pose` (research cites `crates/opts-omsi-map/src/formats/map/tile/spline.rs:106`; …; (B) Apply a data-specific correction for the Eichenhöhe stop; (C) Reproduce first: use the project lead's position, the map probe on the Eichenhöhe tile, and the terrain probe (see the research …
- Evidence: brief in the ticket, lines 42 to 50; cites `crates/opts-omsi-map/src/formats/map/tile/spline.rs:106`
- **Decision:** Reproduce first, then fix with a probe over the whole map.
- Reason: A change to the height chain is global.
- Confidence: medium.

**Q2. Should the synthetic test be added before the fix?**

- Options: see the brief
- Evidence: brief in the ticket, lines 52 to 58; also cites `tile/tests/splines.rs` (short or outdated path, not found as written)
- **Decision:** Yes, and record its failure.
- Reason: BOARD DoD 10.
- Confidence: high.

### OPTS-277: Audio spec: [volcurve] script variables and OMSI's [3d] fall-off

[Ticket](../planning/issues/tasks/OPTS-277-audio-spec-volcurve-script-variables-and-omsi-s-3d-fall-off.md)

**Q1. Run the OMSI experiment, or accept the stand-in?**

- Options: (A) Owner runs the experiment on their installation (recommended when time allows); (B) The agent runs it on the owner's installation; (C) Accept the stand-in for now (recommended to start)
- Evidence: brief in the ticket, lines 36 to 41
- **Decision:** Accept the stand-in now; the experiment comes later.
- Reason: It needs nothing now.
- Confidence: medium. Would change it: The experiment.

**Q2. Which `[sound]` definitions are used in the experiment?**

- Options: see the brief
- Evidence: brief in the ticket, lines 43 to 44
- **Open.** Recommendation: Choose the definitions when the experiment is planned.
- Reason: It depends on the owner's installation.

### OPTS-279: Bus-stop sign fonts are too small (any stop of Ahlheim V5)

[Ticket](../planning/issues/bugs/OPTS-279-bus-stop-sign-fonts-are-too-small-any-stop-of-ahlheim-v5.md)

**Q1. What font size is correct for the stop-sign text?**

- Options: (A) Leave the scaling rule as it is (it matches the layout rules); (B) Enlarge the script-texture scaling for all stops; (C) Get a reference first: a screenshot of the stop named in the report (Altenheim, tile 4,-15), or an OMSI reference
- Evidence: brief in the ticket, lines 37 to 47
- **Decision:** Get a reference first (Altenheim, tile 4,-15); the size stays.
- Reason: No defect is proven.
- Confidence: medium. Would change it: The reference.

### OPTS-280: Ahlheim V5 Eichenhöhe Bf: platforms below the asphalt plane

[Ticket](../planning/issues/bugs/OPTS-280-ahlheim-v5-eichenhoehe-bf-platforms-below-the-asphalt-plane.md)

**Q1. Reproduce first, or act on a likely cause?**

- Options: (A) Wait for the project lead's position, then run the terrain and map probes at that point; (B) Apply the OPTS-276 chain fix now; (C) Raise the platforms by 0.15 m in the data
- Evidence: brief in the ticket, lines 43 to 53
- **Decision:** Wait for the position, then probe.
- Reason: The cause is unknown.
- Confidence: medium.

### OPTS-282: Köln and Ahlheim ground decals: hatch island 10 cm above the asphalt

[Ticket](../planning/issues/bugs/OPTS-282-koeln-and-ahlheim-ground-decals-hatch-island-10-cm-above-the-asphalt.md)

**Q1. Is the 10 cm height a defect, and what does the reference say?**

- Options: (A) Keep the island as designed (the card says so); (B) Lower the island to the asphalt level through the object's data; (C) Change the placement rule for `on_surface` decals (`placement.rs:56-90`, cited, unverified)
- Evidence: brief in the ticket, lines 41 to 51
- **Decision:** Find the reference first; until then the island stays as designed.
- Reason: The card says it is by design, and a rule change is global.
- Confidence: medium. Would change it: The reference.

### OPTS-283: Bremen Borchsholt: street texture

[Ticket](../planning/issues/bugs/OPTS-283-bremen-borchsholt-street-texture.md)

**Q1. Is the ticket actionable as it stands?**

- Options: (A) Ask the project lead for a description and a screenshot; keep the ticket open until then; (B) Close as not reproducible after a set period with no reply; (C) Search the texture files for the street at Bremen Borchsholt before any reply
- Evidence: brief in the ticket, lines 37 to 46
- **Decision:** Ask for a description and a screenshot, and keep searching in parallel (option C).
- Reason: The ticket has too little to act on.
- Confidence: medium.

### OPTS-284: Berlin Westerwaldstraße: floating cars

[Ticket](../planning/issues/bugs/OPTS-284-berlin-westerwaldstrasse-floating-cars.md)

**Q1. Is the floating a height-chain defect (like OPTS-276 and OPTS-280) or a placement defect?**

- Options: (A) Wait for the position and a screenshot, then run the terrain probe at the car's position; (B) Assume the height chain (`docs/dev/research/iss276-280-282-ground-heights-2026-12-31.md`, section 5, which calls the chain shared …; (C) Close as not reproducible after a set period
- Evidence: brief in the ticket, lines 37 to 47; cites `docs/dev/research/iss276-280-282-ground-heights-2026-12-31.md`
- **Decision:** Wait for position and screenshot, then probe.
- Reason: The research shows no shared cause.
- Confidence: medium.

### OPTS-285: Settings registry: controls.rebind and gameplay.time_scale rows

[Ticket](../planning/issues/tasks/OPTS-285-settings-registry-controls-rebind-and-gameplay-time-scale-rows.md)

**Q1. Where does gamepad and wheel rebinding (`controls.rebind`) belong: M-0142 or M-0035?**

- Options: see the brief
- Evidence: brief in the ticket, lines 36 to 48; cites `docs/src/reference/settings.md:227`
- **Decision:** M-0035, as OPTS-049 Q1.
- Reason: Decision 0081.
- Confidence: high.

**Q2. Should `gameplay.time_scale` become a real setting?**

- Options: (A) implement the row on top of the existing `sim.time_scale` control method (`docs/src/reference/control-protocol.md:295`), range 0 …; (B) remove the row from the registry; (C) leave it as is
- Evidence: brief in the ticket, lines 50 to 52; cites `docs/src/reference/control-protocol.md:295`
- **Decision:** `gameplay.time_scale` becomes a real setting, 0 to 60, default 1, with a stability test at 60; correct the M-0064 link.
- Reason: The control method exists.
- Confidence: medium. Would change it: The test fails; then the cap drops.

**Q3. Is `hidapi` allowed?**

- Options: see the brief
- Evidence: brief in the ticket, lines 54 to 58
- **Open.** Recommendation: As OPTS-049 Q3.
- Reason: A licence question.

### OPTS-286: M-0061 leftovers: UI scale suggestion, light high-contrast, loading capture

[Ticket](../planning/issues/tasks/OPTS-286-m-0061-leftovers-ui-scale-suggestion-light-high-contrast-loading-captu.md)

**Q1. First-run UI scale suggestion from the display.**

- Options: see the brief
- Evidence: brief in the ticket, lines 42 to 45
- **Decision:** Drop it, unless the display scale is readable on all three systems.
- Reason: The Done-when allows it with a reason.
- Confidence: medium.

**Q2. Light high-contrast variant.**

- Options: see the brief
- Evidence: brief in the ticket, lines 47 to 50; cites `docs/src/roadmap/phase-9/accessibility-audit.md:83`
- **Decision:** Build the light high-contrast variant.
- Reason: It addresses finding A9.
- Confidence: medium.

**Q3. Remove the interim `MinTextSize` clamp. Not a choice now: the clamp (`clamp_text_size`) is removed when the screens migrate (`docs/src/architecture/gui-design-system.md:187`). Recommendation: leave it until the screen migration …**

- Options: see the brief
- Evidence: brief in the ticket, lines 52 to 52; cites `docs/src/architecture/gui-design-system.md:187`
- **Decision:** The clamp stays until the screens have migrated.
- Reason: The design page says so.
- Confidence: high.

**Q4. Loading-screen capture through the control protocol. Recommendation: build it. The visual A/B harness `scripts/visual-ab.sh` (OPTS-292) already drives screenshots through the protocol; a loading-screen capture needs the same …**

- Options: see the brief
- Evidence: brief in the ticket, lines 54 to 58; cites `scripts/visual-ab.sh`
- **Decision:** Build it on the route that `visual-ab.sh` uses.
- Reason: The route exists.
- Confidence: medium.

### OPTS-287: HUD review sign-off and glance-time measurement

[Ticket](../planning/issues/tasks/OPTS-287-hud-review-sign-off-and-glance-time-measurement.md)

**Q1. Who signs off the HUD review, and is the glance-time measurement a separate test or part of the usability test?**

- Options: see the brief
- Evidence: brief in the ticket, lines 31 to 47; cites `docs/src/roadmap/phase-9/M-0064.md:26`, `docs/src/roadmap/phase-9/M-0064.md:34`, `docs/src/meta/usability-test-protocol.md`
- **Decision:** Part of the usability test (OPTS-288), after the limits have a source; until then "not signed off".
- Reason: M-0064 places it there.
- Confidence: medium.

### OPTS-288: Moderated usability test: 5 participants, 6 tasks

[Ticket](../planning/issues/tasks/OPTS-288-moderated-usability-test-5-participants-6-tasks.md)

**Q1. Who recruits and moderates the five participants, and where do the sessions run?**

- Options: see the brief
- Evidence: brief in the ticket, lines 33 to 49; cites `docs/src/meta/usability-test-protocol.md`
- **Decision:** In person on a lab machine; remote with written consent if that is not possible.
- Reason: It controls the fresh start. Recruiting and moderation need the owner.
- Confidence: low. Would change it: No room or moderator.

### OPTS-289: Accessibility audit leftovers: screen reader, gamepad and wheel checks

[Ticket](../planning/issues/tasks/OPTS-289-accessibility-audit-leftovers-screen-reader-gamepad-and-wheel-checks.md)

**Q1. Who performs the screen reader and the hardware gamepad and wheel checks, and with which equipment?**

- Options: (A) the owner or a tester with the hardware, using a written checklist; (B) an external accessibility review; (C) drop the hardware checks and rely on keyboard checks only
- Evidence: brief in the ticket, lines 41 to 45
- **Decision:** A tester with the hardware uses a written checklist, on the machine of OPTS-288.
- Reason: One session covers both.
- Confidence: medium.

**Q2. The `Help` and `Menu` gamepad actions do not yet work.**

- Options: see the brief
- Evidence: brief in the ticket, lines 47 to 48; cites `crates/opts-game/src/vehicle_keys.rs`
- **Decision:** Through the action registry, in the M-0035 work.
- Reason: As OPTS-285 Q1.
- Confidence: medium.

**Q3. Rules A9 to A12 (text over pictures, loading screen, report dialog).**

- Options: see the brief
- Evidence: brief in the ticket, lines 50 to 58; cites `docs/src/roadmap/phase-9/accessibility-audit.md:83`
- **Decision:** A9 stays accepted until OPTS-286 Q2 is built; A10 to A12 need screenshots.
- Reason: A reason is recorded already.
- Confidence: medium.

### OPTS-290: Water: per-map water textures and the [water] marker rule

[Ticket](../planning/issues/tasks/OPTS-290-water-per-map-water-textures-and-the-water-marker-rule.md)

**Q1. Is a `.water` file without the `[water]` marker drawn?**

- Options: (A) Keep the current rule: draw water only for tiles with the marker; (B) Draw every `.water` file; (C) Decide by an in-engine check first
- Evidence: brief in the ticket, lines 39 to 43; cites `docs/src/formats/map/tiles.md:205`
- **Decision:** Draw water only on tiles with the marker.
- Reason: The present rule; no evidence against it.
- Confidence: medium. Would change it: A comparison with OMSI.

**Q2. Interpolation inside a tile: bilinear or two triangles?**

- Options: see the brief
- Evidence: brief in the ticket, lines 45 to 45
- **Open.** Recommendation: Compare one shore tile with an OMSI screenshot before changing the code.
- Reason: It needs OMSI.

**Q3. Per-map `water.tga`, `water_bump.bmp`, `water_envmap.bmp` (47 maps, fixed names, never referenced).**

- Options: (A) Keep the plain tinted translucent water; (B) Use the files by fixed name as colour, bump and reflection
- Evidence: brief in the ticket, lines 47 to 56; cites `docs/src/formats/map/tiles.md`
- **Decision:** Keep the plain tinted water, and copy no water files.
- Reason: The files are never referenced.
- Confidence: medium. Would change it: A comparison with OMSI.

### OPTS-291: Content fidelity pass: pedestrians, parked and driving cars, Hamburg, Wuppertal stations and T-crossings

[Ticket](../planning/issues/epics/OPTS-291-content-fidelity-pass-pedestrians-parked-and-driving-cars-hamburg-wupp.md)

**Q1. What happens to R-42 (Wuppertal T-crossings turned by 90°)?**

- Options: (A) The project lead gives one junction; the team reproduces and fixes it; (B) Close R-42 as not reproduced, with MI-0063 as the record; (C) Keep it open with no deadline
- Evidence: brief in the ticket, lines 36 to 41; cites `docs/src/quality/mesh-issue-registry.md:89`
- **Open.** Recommendation: Name one junction; otherwise option B of the brief.
- Reason: Only the project lead knows the place.

**Q2. Does the project lead accept the re-checks for R-34 to R-41?**

- Options: (A) Accept each entry; (B) Reopen specific entries
- Evidence: brief in the ticket, lines 43 to 47; cites `docs/src/quality/mesh-issue-registry.md:85-88`
- **Open.** Recommendation: Accept each entry after reading its trace.
- Reason: The project lead's sign-off.

**Q3. How is the cold model load (Q-SP01) decided?**

- Options: (A) Accept the current cold load; (B) Extend the existing chain cache; (C) A new persisted format for built parts; (D) Worker threads for texture and model preparation (`docs/src/architecture/streaming-performance.md`, near line 152)
- Evidence: brief in the ticket, lines 49 to 59; cites `docs/dev/plans/r36-cold-load-plan-2026-12-22.md`, `docs/src/architecture/streaming-performance.md`
- **Decision:** Measure first; keep option A if Köln meets the target, otherwise B.
- Reason: No number exists.
- Confidence: medium. Would change it: The measurement.

### OPTS-292: Reference-view sweep for the scripted A/B run (6 to 8 views, three maps)

[Ticket](../planning/issues/tasks/OPTS-292-reference-view-sweep-for-the-scripted-a-b-run-6-to-8-views-three-maps.md)

**Q1. Which three maps and which 6 to 8 views make up the reference sweep?**

- Options: see the brief
- Evidence: brief in the ticket, lines 31 to 32; cites `docs/src/formats/map/tiles.md:205`, `scripts/visual-ab.sh`
- **Decision:** `Lemmental_Neuenbreid`, `HafenCityHamburg` and Berlin-Spandau. The views come from the pose list of `visual-ab.sh`.
- Reason: The brief names the first two; the third is the decision agent's choice because other tickets measure there.
- Confidence: low. Would change it: The owner prefers another city.

**Q2. Where are the results kept?**

- Options: (A) Outside the repository, in the scratch folder, path recorded in the issue; (B) In `docs/`
- Evidence: brief in the ticket, lines 34 to 43
- **Decision:** Outside the repository; the path goes into the ticket.
- Reason: Pictures of OMSI content stay out (ADR-0002).
- Confidence: high.

### OPTS-293: Coverage-preserving alpha mips and alpha-to-coverage

[Ticket](../planning/issues/tasks/OPTS-293-coverage-preserving-alpha-mips-and-alpha-to-coverage.md)

**Q1. Implement alpha-to-coverage for cutout materials, or stop at coverage-preserving mips?**

- Options: (A) Implement alpha-to-coverage; (B) Keep the coverage-preserving mips that exist; (C) Drop alpha-to-coverage with a recorded reason
- Evidence: brief in the ticket, lines 33 to 39; cites `docs/src/roadmap/phase-8/M-0060.md:17`, `docs/src/roadmap/phase-8/M-0059.md:7`; also cites `opts-bevy/src/texture/mips.rs` (short or outdated path, not found as written)
- **Decision:** Keep the coverage-preserving mips; decide on alpha-to-coverage after the MSAA cost is measured.
- Reason: The cost is unknown.
- Confidence: medium. Would change it: The measurement.

**Q2. Are per-class cutoffs in scope?**

- Options: see the brief
- Evidence: brief in the ticket, lines 41 to 45
- **Decision:** Cutoffs per class are deferred.
- Reason: They belong to option C.
- Confidence: medium.

### OPTS-294: Physical light calibration with cited reference values

[Ticket](../planning/issues/tasks/OPTS-294-physical-light-calibration-with-cited-reference-values.md)

**Q1. What is the source of the physical light and colour reference values?**

- Options: (A) Published, cited reference values (photometric or colorimetric sources, each with a citation); (B) Keep the Bevy defaults and the current look; (C) Calibrate by eye against the project lead's judgement, with no citation
- Evidence: brief in the ticket, lines 32 to 36
- **Decision:** Published values with a citation each, only those the test needs.
- Reason: They can be checked.
- Confidence: medium.

**Q2. How strong is the *Vivid* grade and how is *Natural* calibrated?**

- Options: see the brief
- Evidence: brief in the ticket, lines 38 to 44; cites `docs/src/roadmap/phase-8/M-0060.md:24`, `docs/src/roadmap/phase-8/M-0060.md:11,17,24`
- **Decision:** Calibrate *Natural* to the cited values and raise *Vivid* in small steps on the shared views. The final strength stays the owner's taste.
- Reason: It gives a method without guessing the value.
- Confidence: medium.

### OPTS-295: Q-ART-01 sign check: screenshot in a right-hand curve

[Ticket](../planning/issues/tasks/OPTS-295-q-art-01-sign-check-screenshot-in-a-right-hand-curve.md)

**Q1. Does the published `articulation_<k>_alpha` sign match OMSI in a right-hand curve?**

- Options: see the brief
- Evidence: brief in the ticket, lines 33 to 46; cites `docs/src/roadmap/phase-4/M-0053.md:46`
- **Decision:** The sign of 2026-11-17 stays; one OMSI screenshot checks alpha and beta together.
- Reason: A test pins it. The screenshot needs OMSI.
- Confidence: medium. Would change it: The screenshot differs.

### OPTS-296: Implement one-shot trigger system and cockpit acoustics

[Ticket](../planning/issues/tasks/OPTS-296-implement-one-shot-trigger-system-and-cockpit-acoustics.md)

**Q1. Should outside sounds heard from inside the cabin get a cabin filter?**

- Options: see the brief
- Evidence: brief in the ticket, lines 33 to 46; cites `docs/src/architecture/audio-system.md:131`
- **Decision:** Build the filter with neutral defaults; tune it after the experiment.
- Reason: The structure can be tested without invented values.
- Confidence: medium. Would change it: The experiment.

### OPTS-297: Read Weather fog and clouds.cfg; remove hard-coded fallback lighting

[Ticket](../planning/issues/tasks/OPTS-297-read-weather-fog-and-clouds-cfg-remove-hard-coded-fallback-lighting.md)

**Q1. Remove the hard-coded fallback lighting, or keep it?**

- Options: see the brief
- Evidence: brief in the ticket, lines 31 to 46; cites `docs/src/architecture/weather.md:8,15`
- **Decision:** The fallback stays only for maps without the files; the files win. Reword the Done-when.
- Reason: The ticket and the board already say it stays.
- Confidence: high.

### OPTS-298: Script-effect checks S0 to S5; audio recorded only

[Ticket](../planning/issues/tasks/OPTS-298-script-effect-checks-s0-to-s5-audio-recorded-only.md)

**Q1. Which of the script-effect checks S0 to S5 should run now?**

- Options: see the brief
- Evidence: brief in the ticket, lines 31 to 48; cites `docs/src/roadmap/phase-5/M-0054.md:45`, `docs/src/roadmap/phase-5/M-0054.md:44-45`; also cites `tests/script_effects.rs` (short or outdated path, not found as written)
- **Decision:** Run S0 to S4 with thresholds fixed beforehand; S5 is "unknown" with its reason. The C4 sign-off stays open.
- Reason: Real results without tuning after the fact.
- Confidence: medium.

**Q2. Is "recorded only" acceptable as the audio outcome?**

- Options: see the brief
- Evidence: brief in the ticket
- **Decision:** Yes, "recorded only" is enough for the audio part now.
- Reason: No check exists for it.
- Confidence: medium.

### OPTS-304: MAN NLC 21: engine sound is silent inside the trailer

[Ticket](../planning/issues/bugs/OPTS-304-man-nlc-21-engine-sound-is-silent-inside-the-trailer.md)

**Q1. Is an owner listening check enough to close the ticket?**

- Options: (A) Owner checks in the game, then closes; (B) Also read the NLC 21 files for causes B to E first; (C) Reopen as a new ticket if the check fails
- Evidence: brief in the ticket, lines 41 to 47
- **Decision:** A listening check in the game is enough; read the files only if it fails.
- Reason: The fix is on master (`45d6fd37`). The check itself stays open.
- Confidence: medium. Would change it: The check fails.

**Q2. Does the owner accept the design decision behind the fix?**

- Options: (A) Accept it; (B) Limit it to articulated vehicles
- Evidence: brief in the ticket, lines 49 to 60; cites `docs/src/formats/text/vehicles/sound_cfg.md:240-242`; also cites `tests/cabin.rs:32` (short or outdated path, not found as written)
- **Decision:** Accept the design of the fix, after the check.
- Reason: No side effect is known.
- Confidence: medium. Would change it: The check shows one.

### OPTS-305: AI vehicle sounds are all the same and too loud, especially inside the bus

[Ticket](../planning/issues/bugs/OPTS-305-ai-vehicle-sounds-are-all-the-same-and-too-loud-especially-inside-the.md)

**Q1. Why do all AI vehicles sound the same: the shared `Sounds/AI_Cars` configuration, or the base-name fallback?**

- Options: (A) Add a diagnostic first. Log each AI vehicle's configuration path and the `.wav` each voice resolved to; count distinct sets; (B) Prefer the vehicle's own `[sound_ai]` or `[sound]` before the shared file, for cars too; (C) Accept the shared sound as the intended OMSI behaviour
- Evidence: brief in the ticket, lines 39 to 50; cites `docs/dev/research/iss304-305-sound-causes-2026-12-31.md`, `crates/opts-game/src/vehicle_sound/select.rs:131-150`, `crates/opts-world-load/src/job/lookup/files.rs:68-75`
- **Decision:** Add a diagnostic first: configuration path and sound files per AI vehicle.
- Reason: Two causes are possible.
- Confidence: medium. Would change it: The diagnostic.

**Q2. What gain should AI exterior voices get when the listener is inside the player's bus?**

- Options: (A) Fixed factor chosen by ear; (B) Factor per vehicle, from a measured level; (C) No damping (status quo)
- Evidence: brief in the ticket, lines 52 to 62; cites `crates/opts-game/src/vehicle_sound/stream.rs:21-96`
- **Decision:** A fixed factor, chosen by ear in the game.
- Reason: Simplest; the value needs listening.
- Confidence: medium.

### OPTS-306: Default bus camera is too close: the trailer is not fully visible

[Ticket](../planning/issues/bugs/OPTS-306-default-bus-camera-is-too-close-the-trailer-is-not-fully-visible.md)

**Q1. How far should the default external view pull back, so the trailer is in frame?**

- Options: (A) Raise the fixed default. Change `EXTERNAL_DEFAULT_ZOOM_M` from 14 m to a value chosen in the game; (B) Fit the default to the vehicle's measured length (the whole consist) when it spawns; (C) Keep 14 m and document the trailer as clipped
- Evidence: brief in the ticket, lines 37 to 50; cites `crates/opts-bevy/src/camera/mode/vehicle_views.rs:30-32`, `crates/opts-bevy/src/camera/reset.rs:54`, `crates/opts-bevy/src/camera/state.rs:145`
- **Decision:** Fit the view to the length of the whole consist at spawn.
- Reason: It works for every vehicle.
- Confidence: medium. Would change it: The length is not available to the camera.

### OPTS-307: Cockpit view cannot be zoomed: the mouse wheel only cycles views

[Ticket](../planning/issues/stories/OPTS-307-cockpit-view-cannot-be-zoomed-the-mouse-wheel-only-cycles-views.md)

**Q1. Milestone.**

- Options: see the brief
- Evidence: brief in the ticket, lines 35 to 35
- **Open.** Recommendation: The owner assigns a milestone.
- Reason: Milestone assignment.

**Q2. Where the wheel goes after zoom.**

- Options: (A) keep cycling on a key; (B) drop cycling from the wheel only in cockpit view
- Evidence: brief in the ticket, lines 36 to 40; cites `crates/opts-bevy/src/camera/mode/vehicle_views/input.rs:28-35`, `crates/opts-bevy/src/camera/plugin.rs:61`
- **Decision:** The wheel zooms in the cockpit view; it cycles views everywhere else.
- Reason: Smallest change that does what the ticket asks.
- Confidence: medium.

### OPTS-308: Camera does not follow the steering

[Ticket](../planning/issues/stories/OPTS-308-camera-does-not-follow-the-steering.md)

**Q1. Milestone.**

- Options: see the brief
- Evidence: brief in the ticket, lines 35 to 35
- **Open.** Recommendation: The owner assigns a milestone.
- Reason: Milestone assignment.

**Q2. Which input drives the pan.**

- Options: (A) the steering axis value; (B) the wheel angle only
- Evidence: brief in the ticket, lines 36 to 36
- **Decision:** The steering axis value.
- Reason: It works with every input device.
- Confidence: medium.

**Q3. Pan limit and return.**

- Options: see the brief
- Evidence: brief in the ticket, lines 37 to 41; cites `crates/opts-bevy/src/camera/viewpoint/keys.rs:19-20`
- **Decision:** At most 30°, returning to centre with the steering.
- Reason: A starting value with no measurement behind it.
- Confidence: low. Would change it: A try in the game.

### OPTS-309: 3D vehicle preview in the spawn menu, with repaints and modules live

[Ticket](../planning/issues/tasks/OPTS-309-3d-vehicle-preview-in-the-spawn-menu-with-repaints-and-modules-live.md)

**Q1. Does a 3D vehicle preview belong in the spawn menu, with repaints and modules live?**

- Options: see the brief
- Evidence: brief in the ticket, lines 31 to 44; cites `docs/src/roadmap/phase-10/M-0106.md:23`
- **Decision:** Measure first. Small cost: live preview. Otherwise a preview behind a button. If neither fits: thumbnails.
- Reason: The ticket asks for the cost first.
- Confidence: medium.

### OPTS-310: Ego view linked to the player character is missing

[Ticket](../planning/issues/stories/OPTS-310-ego-view-linked-to-the-player-character-is-missing.md)

**Q1. Milestone and priority.**

- Options: see the brief
- Evidence: brief in the ticket, lines 35 to 35
- **Open.** Recommendation: The owner assigns a milestone.
- Reason: Milestone assignment.

**Q2. New camera mode or a change of the cockpit view.**

- Options: (A) a new camera mode beside the existing vehicle views; (B) replace the cockpit view with an ego view
- Evidence: brief in the ticket, lines 36 to 36
- **Decision:** A new camera mode beside the others.
- Reason: The cockpit view stays as it is.
- Confidence: medium.

**Q3. Which body the view is linked to.**

- Options: see the brief
- Evidence: brief in the ticket, lines 37 to 41
- **Open.** Recommendation: The player's person or seat entity.
- Reason: The ticket does not define the player character.

### OPTS-312: W cannot be bound in the tram layout, although the page says it is free

[Ticket](../planning/issues/bugs/OPTS-312-w-cannot-be-bound-in-the-tram-layout-although-the-page-says-it-is-free.md)

**Q1. Should W be bindable in a tram layout?**

- Options: (A) Keep the code and the page; close the ticket with this finding; (B) Make the reserved check depend on the kind of vehicle, so W is bindable in a tram layout
- Evidence: brief in the ticket, lines 45 to 54
- **Decision:** Keep code and page: W is refused in both layouts.
- Reason: W is the throttle of a bus and the direction selector of a tram. `layouts.rs` tests both, and the page says the same.
- Confidence: high.

### OPTS-313: Blocking paths for specific vehicle types

[Ticket](../planning/issues/tasks/OPTS-313-blocking-paths-for-specific-vehicle-types.md)

**Q1. Does a `[rule]` vehicle-type block stop the player, or only AI vehicles?**

- Options: see the brief
- Evidence: brief in the ticket, lines 34 to 43; cites `crates/opts-traffic-lanes/src/graph/lane_rules.rs:27`, `docs/src/formats/map/tiles.md:287`
- **Decision:** The rule applies to AI only; a test pins it.
- Reason: Nothing shows that OMSI stops the player.
- Confidence: medium. Would change it: An observation in OMSI.

**Q2. Add a `taxi` type?**

- Options: see the brief
- Evidence: brief in the ticket, lines 45 to 45
- **Decision:** Add `taxi` only when a tile uses it; record that none was found in the sample.
- Reason: The sample is not the whole corpus.
- Confidence: medium. Would change it: Such a tile.

**Q3. Meaning of values and flags per type. The tiles page marks the type mapping as an inference (`tiles.md:287`). Recommendation: leave it marked as an inference until an in-game check shows what a rule does to a truck or bus.**

- Options: see the brief
- Evidence: brief in the ticket, lines 47 to 51
- **Decision:** The mapping stays marked as an inference.
- Reason: No check exists.
- Confidence: medium. Would change it: An in-game check.

## Consequences

- OPTS-082 and OPTS-312 are done: this record answers their last open item.
- Vision items (OPTS-046, 047, 048, 050) keep their present state.
- New tickets are needed for: OPTS-070 Q3, OPTS-141 Q1. None was opened here.
- All other work that follows stays in the ticket named in each heading. This record changes no code.
