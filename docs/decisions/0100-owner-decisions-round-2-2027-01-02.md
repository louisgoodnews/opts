# 0100: Owner decisions, round 2, 2027-01-02

- **Status:** Accepted
- **Date:** 2027-01-02
- **Decided by:** the decision agent, under the owner's advance authorisation of 2027-01-02
- **Scope:** 23 decisions; 2 answers that the owner gave in person; 47 points stay open
- **Overview:** [round 2 in one table](../dev/research/decisions-round2-2027-01-02.md)

## Context

Round 1 (records [0095](0095-owner-decisions-2027-01-02-formats-and-evidence.md) to [0099](0099-owner-decisions-2027-01-02-game-vehicles-and-content.md)) left 61 points open. The owner then gave two directions: multiplayer is not an
explicit goal, and career stays in scope at the lowest priority with its code kept. The owner also asked for a decision
agent for the open questions. Its proposals count as accepted once they are made.

Each entry below was taken by that agent, except where **Confidence** says "answered by the owner". The owner can change
any of them. The agent read the cited files on `14c673fd`. It ran no build, no test and no game.

Questions `H1` to `H5` are questions 1 to 5 in section 9 of the [peer hosting report](../dev/research/peer-hosting-2027-01-02.md). `C2` to `C4` are
questions 2 to 4 in section 5 of the [career report](../dev/research/career-scope-2027-01-02.md). `U5` is item 5 of the list for the project lead in
the [language report](../dev/research/opts-scripting/253-content-language-definition.md).

**Checked and already decided in round 1**, so not reopened: the ten questions of OPTS-098 (R1 to R10), OPTS-203 OI-2,
OPTS-209 Q1 and Q2, OPTS-253 Q1 and Q3.

## Decision

### OPTS-046: Multiplayer and co-op dispatch have no scope note

[Ticket](../planning/issues/gaps/OPTS-046-multiplayer-co-op-dispatch.md)

**Q1. Is multiplayer a vision item, deferred, or dropped?**

- Options: (A) deferred vision item; (B) dropped; (C) scope note now
- Evidence: the owner on 2027-01-02, recorded in the ticket note and in the head of `docs/dev/research/peer-hosting-2027-01-02.md`; `docs/src/vision.md:91`
- **Decision:** Multiplayer is not an explicit goal. A session hosted on a player's own computer may be explored later, at low priority.
- Reason: The owner answered it. This record only closes the open mark of 0099.
- Confidence: answered by the owner.
- Follow-up: OPTS-046

**Q2. Lockstep or server-authoritative?**

- Options: (A) listen server: the host's game simulates, guests receive state; (B) each peer owns its bus; (C) lockstep
- Evidence: `docs/dev/research/peer-hosting-2027-01-02.md` section 4.1; `docs/src/architecture/determinism-replays.md:89` (bit equality only for the same build on the same machine)
- **Decision:** A listen server, if it is ever built. No lockstep.
- Reason: It needs no claim that the determinism page does not make, and it needs no project server.
- Confidence: high. Would change it: Bit identity across machines is claimed and tested.
- Follow-up: OPTS-046

**Q3. Which network crate?**

- Options: (A) none now; (B) `bevy_replicon` with the renet adapter; (C) `lightyear`
- Evidence: `docs/dev/research/peer-hosting-2027-01-02.md` sections 5.1 and 7 (no crate was built against OPTS)
- **Decision:** No crate now. Experiment E1 of the report decides; `bevy_replicon` with the renet adapter is tried first.
- Reason: The choice rests on descriptions only, so a dependency now would be a guess.
- Confidence: high. Would change it: The result of E1.
- Follow-up: OPTS-046

**H1. Is the first version "host drives, one guest watches as a read-only dispatcher" worth having?**

- Options: (A) yes, as the first version; (B) only a second driver counts
- Evidence: `docs/dev/research/peer-hosting-2027-01-02.md` section 6 and section 9, question 1
- **Decision:** Yes. If peer hosting is built, this is the first version. A second driver comes later.
- Reason: It uses only state that OPTS models today, needs little bandwidth and no second simulation.
- Confidence: medium. Would change it: The owner wants only a second driver.
- Follow-up: OPTS-046

**H2. Is "direct IP, otherwise a virtual network that the players set up" acceptable?**

- Options: (A) yes; (B) a relay from the start; (C) a hosted signalling server
- Evidence: `docs/dev/research/peer-hosting-2027-01-02.md` section 5 and section 9, question 2
- **Decision:** Yes, for the first version. The user text says plainly that some connections will fail.
- Reason: It is the only option without a server, an account or a secret of the project.
- Confidence: medium. Would change it: Experiment E2 (two households) fails for most pairs.
- Follow-up: OPTS-046

**H3. May the free public relay of a third party (iroh) be used?**

- Options: (A) not in the first version; (B) yes, as an option the player switches on; (C) never
- Evidence: `docs/dev/research/peer-hosting-2027-01-02.md` section 5 (the relay terms are a search summary, not read) and section 9, question 3
- **Decision:** Not in the first version. It is looked at again after E2, and only as an option that the player switches on. Its terms are then read first; whether they are acceptable stays open.
- Reason: A third party can limit or withdraw it, and its terms were not read.
- Confidence: medium. Would change it: E2 shows that direct connections are too hard for players.
- Follow-up: OPTS-046

**H4. Should the "lockstep" wording in the crate pages be corrected?**

- Options: (A) correct it; (B) leave it
- Evidence: `docs/crates/architecture.md:21`, `docs/crates/catalog.md:88`, and a third place that the report does not name: `docs/crates/opts-sim/README.md:50`
- **Decision:** Correct all three places. They name replays and reproducible bug reports as the use of determinism, and no longer lockstep multiplayer.
- Reason: The text promises something that Q2 rejects; a stale document is a defect (CLAUDE.md section 10).
- Confidence: high.
- Follow-up: OPTS-046

**H5. Does experiment E1 get a ticket now?**

- Options: (A) no, it stays described in the report; (B) yes
- Evidence: `docs/dev/research/peer-hosting-2027-01-02.md` section 7 and section 9, question 5
- **Decision:** No ticket now. The ticket is opened when someone picks the topic up.
- Reason: The owner set no goal here, and the description in the report is complete enough to start from.
- Confidence: medium. Would change it: Somebody wants to do it.
- Follow-up: OPTS-046

### OPTS-047: Career and progression are promised but not planned

[Ticket](../planning/issues/gaps/OPTS-047-career-and-progression.md)

**Q1. Is career in the scope of M-0167, and when?**

- Options: (A) money first, independent of M-0156; (B) money first, after M-0156; (C) out of scope
- Evidence: the owner on 2027-01-02, recorded in the ticket note and in `docs/src/roadmap/phase-18/M-0167.md:8`; decision 0080
- **Decision:** In scope, at the lowest priority. Decision 0080 stays: money first, after M-0156.
- Reason: The owner answered the scope; 0080 already holds the order.
- Confidence: answered by the owner.
- Follow-up: OPTS-047

**C2. Delete the career code, or only unregister it?**

- Options: (A) delete; (B) unregister; (C) keep it registered as it is
- Evidence: the owner on 2027-01-02, recorded in the ticket note; `docs/dev/research/career-scope-2027-01-02.md` sections 1, 3 and 5; `crates/opts-game/src/plugin.rs:66`
- **Decision:** Neither. The owner ruled out deletion. The plugin and its save section also stay registered.
- Reason: The owner said that the code is kept. Unregistering it would leave code that nothing runs.
- Confidence: high. Would change it: The running plugin causes a fault or a cost in a drive.
- Follow-up: OPTS-047

**C3. What does the vision say about career?**

- Options: (A) keep the line and add the priority; (B) delete the line; (C) add "not a career game" to the non-goals
- Evidence: `docs/src/vision.md:89`, and line 92 as the model for a dated remark; `docs/dev/research/career-scope-2027-01-02.md` section 5, question 3
- **Decision:** Keep the line and add the priority with its date. The wording "not a career game" in the report is not used.
- Reason: Options B and C contradict the owner, who keeps career in scope.
- Confidence: high. Would change it: The owner changes the scope.
- Follow-up: OPTS-047

**C4. Is career part of version 1.0?**

- Options: (A) no, after 1.0; (B) yes
- Evidence: `docs/dev/research/project-report-2027-01/08-v1-criteria-and-gap.md:41` (criterion C13) and `:87` (recommends after 1.0); `docs/src/roadmap/phase-18/M-0167.md:8`
- **Decision:** Not in 1.0. Criterion C13 is left out when the 1.0 list is written.
- Reason: The lowest priority and a 1.0 condition exclude each other.
- Confidence: medium. Would change it: The owner wants career in the first stable release.
- Follow-up: OPTS-047

### OPTS-048: Challenges and scoring have no plan

[Ticket](../planning/issues/gaps/OPTS-048-challenges-and-scoring.md)

**Q1. Are challenges in scope, and where do they live?**

- Options: (A) in scope, in the scenario editor (M-0172); (B) for play only; (C) out of scope
- Evidence: `docs/src/roadmap/phase-18/M-0172.md:22` (owner decision of 2026-11-22: in scope, in the scenario editor); `docs/src/vision.md:90` already names the scenario editor for challenges
- **Decision:** In scope, in the scenario editor, under M-0172.
- Reason: The owner decided it on 2026-11-22; the brief had missed that line. The vision needs no change. The line in `docs/src/editor/README.md` is still to be written.
- Confidence: high.
- Follow-up: OPTS-048

### OPTS-050: Virtual reality has no decision

[Ticket](../planning/issues/gaps/OPTS-050-virtual-reality.md)

**Q1. Record the VR decision in the parity matrix.**

- Options: (A) add a row; (B) leave it out
- Evidence: `docs/src/vision.md:92` (owner decision of 2026-11-22); `docs/audit/omsi-parity-matrix-2026-11-18.md:179`, the TrackIR row in area M; a search of the matrix finds no VR row
- **Decision:** Add one row after TrackIR: "Virtual reality: not planned; long-term vision item (owner, 2026-11-22)". The OMSI column says "not established", since the request comes from LOTUS, not from OMSI.
- Reason: It records a decision that already exists and is the last acceptance item of the ticket.
- Confidence: high.
- Follow-up: OPTS-050

**Q2. Which frame target applies to VR?**

- Options: (A) none now; (B) a separate VR target; (C) the 60 fps target
- Evidence: `docs/src/vision.md:92` (no milestone); brief in the ticket, Question 2
- **Decision:** None now. It is set when a VR milestone exists.
- Reason: A target without a plan binds nobody.
- Confidence: high. Would change it: VR gets a milestone.
- Follow-up: OPTS-050

### OPTS-096: Epic: opts-debugger, a development toolkit crate

[Ticket](../planning/issues/epics/OPTS-096-epic-opts-debugger-toolkit.md)

**Q1. Which milestone does `opts-debugger` belong to?**

- Options: (A) M-0182, the standard crates; (B) no milestone; (C) a new one
- Evidence: `docs/src/roadmap/phase-19/M-0182.md:27` and `docs/planning/issues/epics/OPTS-152-epic-align-opts-to-template-project.md:54` (D3 keeps `opts-debugger` as the frame and trace tool and names OPTS-096)
- **Decision:** M-0182. Its page gets one line for the remaining tools of the epic.
- Reason: It is the only open milestone that names this crate. It is still proposed; this does not approve its start.
- Confidence: medium. Would change it: The owner keeps M-0182 to the three template crates.
- Follow-up: OPTS-096

### OPTS-116: Reader for `.html` files

[Ticket](../planning/issues/tasks/OPTS-116-reader-html.md)

**Q1. Why was the hook skipped for `bd5ffc6e` and `fc32c573`?**

- Options: (A) keep asking for the reason; (B) record "no reason was recorded" and stop asking; (C) rewrite history
- Evidence: `docs/dev/decisions/2026-12-26-open-decisions.md:44-70`: the skipped gates passed later on `ee0f9a45`; both commit bodies say only "on purpose"
- **Decision:** Record "no reason was recorded". The skip stays a recorded breach of the rule, and nobody is asked again.
- Reason: The reason was not found in any record, none is invented here, and the gates have passed since.
- Confidence: medium. Would change it: Whoever made the commits supplies the reason.
- Follow-up: OPTS-116

### OPTS-127: Epic: direct Bevy dependencies outside the exempt crates (rule 4)

[Ticket](../planning/issues/epics/OPTS-127-epic-direct-bevy-dependencies.md)

**Q3. Which milestone does the Bevy epic belong to?**

- Options: (A) none; (B) a new one in Phase 13; (C) a refactoring cycle of Phase 999
- Evidence: the sibling epics OPTS-126, OPTS-085 and OPTS-068 and OPTS-095 have `milestone: null`; no roadmap page names OPTS-127; the code stages 0 to 3 are on master
- **Decision:** None. What remains is the rule text and one game run.
- Reason: A milestone for finished code adds only bookkeeping.
- Confidence: medium. Would change it: The owner wants every epic under a milestone.
- Follow-up: OPTS-127

### OPTS-253: Research: one definition of the content language for both compilers

[Ticket](../planning/issues/tasks/OPTS-253-research-one-definition-of-the-language.md)

**O-R1. Is `exterior` a reserved room name or a library value?**

- Options: (A) a reserved room name, written in the specification; (B) a library value
- Evidence: `docs/dev/research/opts-scripting/253-content-language-definition.md:140`; `crates/opts-vbl/src/acoustics.rs:12` and `crates/opts-vbl/src/lower.rs:15` (special cases); `crates/opts-vbl/tests/compile_vbl.rs:17` uses it in a portal without declaring it
- **Decision:** A reserved room name for the outside air. It always exists and needs no declaration. The specification states it where it defines rooms and portals. It is no keyword of the language.
- Reason: The compiler already works this way, so no file changes its meaning. Whether a file may give `exterior` its own values is left to that text.
- Confidence: medium. Would change it: The Python compiler treats the name differently.
- Follow-up: OPTS-253

**U5. Does a `.vbl` file with an unknown unit stop compiling?**

- Options: (A) yes, error A008; (B) it stays a silent pass
- Evidence: `docs/src/anima/01-types-and-objects.md:449` (A008); the report, table 2 row 4 and item 5 (`18 lb` is read as 18 kg); Q3 in record 0097 (break at edition 2027)
- **Decision:** Yes. An unknown unit is error A008 from edition 2027 on, in both compilers.
- Reason: The draft specification already has the rule, and a silent wrong mass is worse than an error.
- Confidence: medium. Would change it: The files of the vehicle project, which were not readable, use such units widely.
- Follow-up: OPTS-253

### OPTS-277: Audio spec: [volcurve] script variables and OMSI's [3d] fall-off

[Ticket](../planning/issues/tasks/OPTS-277-audio-spec-volcurve-script-variables-and-omsi-s-3d-fall-off.md)

**Q2. Which `[sound]` definitions are used in the experiment?**

- Options: (A) definitions that OPTS writes itself; (B) definitions from the owner's installation
- Evidence: `docs/src/architecture/audio-system.md:116` (the experiment: a loop of known range, with and without the fifth value, on an empty map); ADR-0002; the same choice for fixtures in record 0095, OPTS-100 Q3
- **Decision:** Two looping definitions written for the test, with a tone made by OPTS: the same range, once without and once with the fifth value. Nothing from the installation is copied.
- Reason: The range is then known exactly and no OMSI content is involved.
- Confidence: medium. Would change it: OMSI does not load the test object.
- Follow-up: OPTS-277

### OPTS-307: Cockpit view cannot be zoomed: the mouse wheel only cycles views

[Ticket](../planning/issues/stories/OPTS-307-cockpit-view-cannot-be-zoomed-the-mouse-wheel-only-cycles-views.md)

**Q1. Which milestone does the cockpit zoom belong to?**

- Options: (A) M-0109; (B) a new one; (C) none
- Evidence: commit `64a5acb5` ("cockpit wheel zooms", M-0109) is on master; `crates/opts-bevy/src/camera/mode/vehicle_views/input.rs:27-46`; `docs/src/architecture/camera-system.md:44`
- **Decision:** M-0109, the milestone that the commit names.
- Reason: The work is already there. The ticket still says backlog and its boxes are empty, so it needs a check of both boxes, not new code.
- Confidence: high.
- Follow-up: OPTS-307

### OPTS-308: Camera does not follow the steering

[Ticket](../planning/issues/stories/OPTS-308-camera-does-not-follow-the-steering.md)

**Q1. Which milestone does the camera pan with the steering belong to?**

- Options: (A) M-0109, as a follow-up item; (B) M-0166, head tracking; (C) a new one
- Evidence: `docs/src/roadmap/phase-11/M-0109.md` (driver view comfort, done 2026-10-29); commit `64a5acb5` already added later camera work to it; M-0166 is hardware input and is not approved
- **Decision:** M-0109, as a follow-up item added when the work starts.
- Reason: It is a small comfort feature of the driver view. The milestone is closed, so this stretches it.
- Confidence: low. Would change it: The owner prefers a new camera milestone.
- Follow-up: OPTS-308

### OPTS-310: Ego view linked to the player character is missing

[Ticket](../planning/issues/stories/OPTS-310-ego-view-linked-to-the-player-character-is-missing.md)

**Q1. Which milestone and priority does the ego view get?**

- Options: (A) no milestone, priority low; (B) a new milestone
- Evidence: `docs/src/architecture/camera-system.md:12` (key 1, available when a human is loaded); `crates/opts-bevy/src/camera/mode/ego.rs:33-48`; `ROADMAP.md:202` lists the ego perspective as delivered outside milestones
- **Decision:** No new milestone; the priority stays low. First a game check whether key 1 already meets both boxes.
- Reason: The code for the view is on master. The ticket says "not yet in the game", which the code does not support.
- Confidence: medium. Would change it: The check fails, or the owner means walking on foot (`docs/src/architecture/ego-perspective.md`), which is larger work.
- Follow-up: OPTS-310

**Q3. Which body is the view linked to?**

- Options: (A) the driver figure of the active vehicle; (B) a separate walking character
- Evidence: `crates/opts-bevy/src/human/eyes.rs:25-42` (the anchor follows the driver of the active vehicle); `docs/src/architecture/camera-system.md:66-68`
- **Decision:** The driver figure in the seat of the active vehicle.
- Reason: This is what the code does. A walking character is a separate proposal.
- Confidence: medium. Would change it: The owner wants to walk on foot.
- Follow-up: OPTS-310

## Open points

These were not decided. Licences, rights, sign-offs by a person and missing data are the owner's; a game run or a
measurement must be made first. The recommendations of round 1 stand.

| Ticket | Question | Kind | Recommendation | What settles it |
| :--- | :--- | :--- | :--- | :--- |
| [OPTS-203](../planning/issues/tasks/OPTS-203-export-and-validation-pipeline.md) OI-1 | Which checker validates FBX (path C)? | licence or rights | Drop path C, or read the licence of the checker first. Until then path C stays unvalidated and its results are not accepted. | The owner drops path C, or the licence of a checker is read and accepted. |
| [OPTS-347](../planning/issues/tasks/OPTS-347-the-decision-on-keyed-protected-o3d-files-is-not.md) Q1 | What is the policy for keyed (protected) `.o3d` files? | licence or rights | Show them read-only as today; never write, export or convert them; no further analysis. | One line from the owner on protected files. |
| [OPTS-049](../planning/issues/tasks/OPTS-049-gamepad-wheel-and-desk-input.md) Q3 | The hidapi licence. | licence or rights | Add no `hidapi` dependency until its licence has been read. | The licence of `hidapi` and of its build script is read and accepted. |
| [OPTS-285](../planning/issues/tasks/OPTS-285-settings-registry-controls-rebind-and-gameplay-time-scale-rows.md) Q3 | Is `hidapi` allowed? | licence or rights | As OPTS-049 Q3. | Same answer as OPTS-049 Q3. |
| [OPTS-196](../planning/issues/tasks/OPTS-196-m0159-greeting-game-run-and-spatial-playback.md) Q2 | Licence of the voice files | licence or rights | Confirm the licence in writing; releases ship without the voice files until then. | A written confirmation of the licence of the voice files. |
| [OPTS-200](../planning/issues/epics/OPTS-200-blender-agent-toolkit-epic.md) Q2 | Legal read on the GPL exposure (D2) | licence or rights | Call Blender only and bundle nothing; get a legal read before shipping. | A legal read on calling Blender. |
| [OPTS-265](../planning/issues/epics/OPTS-265-references-and-facts-for-a-rebuild.md) Q2 | Which picture licences count as known? | licence or rights | Accept only licences on a list taken from OPTS-271. | The list of accepted picture licences, after OPTS-271. |
| [OPTS-271](../planning/issues/tasks/OPTS-271-rights-on-pictures-designs-and-names.md) Q2 | Is a lawyer consulted before any publication? | licence or rights | Yes, before any publication. | A yes or no, and a budget. |
| [OPTS-110](../planning/issues/tasks/OPTS-110-reader-rdy.md) Q1 | Sign off the `.rdy` spec page so it leaves the 🟡 draft state? | sign-off | Sign off after the review fixes. | The owner reads the page after the review fixes. |
| [OPTS-111](../planning/issues/tasks/OPTS-111-reader-rra.md) Q1 | Sign off the `.rra` spec page (review verdict: "ready for the human review"). | sign-off | Sign off now. | The owner reads the page; the review found nothing that blocks it. |
| [OPTS-113](../planning/issues/tasks/OPTS-113-reader-amf.md) Q2 | Sign off the spec page after the fix. | sign-off | Sign off after Q1. | The owner reads the page after the Q1 fix. |
| [OPTS-114](../planning/issues/tasks/OPTS-114-reader-oop.md) Q2 | Sign off the spec page after Q1. | sign-off | Sign off after Q1. | The owner reads the page after the Q1 fix. |
| [OPTS-117](../planning/issues/tasks/OPTS-117-reader-kyb.md) Q2 | Sign off the spec page once the follow-up is done. | sign-off | Sign off after the wording fix. | The owner reads the page after the wording fix. |
| [OPTS-119](../planning/issues/tasks/OPTS-119-reader-xsli.md) Q2 | Sign off the spec page after Q1. | sign-off | Sign off after the correction. | The owner reads the page after the correction. |
| [OPTS-121](../planning/issues/tasks/OPTS-121-reader-ipr.md) Q1 | Sign off the `.ipr` spec page. | sign-off | Sign off; two of ten files being empty is a recorded fact. | The owner reads the page. |
| [OPTS-122](../planning/issues/tasks/OPTS-122-reader-kennz.md) Q2 | Sign off the spec page. | sign-off | Sign off after Q1. | The owner reads the page after the Q1 check. |
| [OPTS-123](../planning/issues/tasks/OPTS-123-reader-sichtbar.md) Q1 | Sign off the spec page, with the block-shape rule from the review. | sign-off | Confirm the block-shape wording, then sign off. | The block-shape wording is confirmed, then the owner reads the page. |
| [OPTS-124](../planning/issues/tasks/OPTS-124-reader-dat.md) Q2 | Sign off the spec page. | sign-off | Sign off after the correction. | The owner reads the page after the correction. |
| [OPTS-141](../planning/issues/tasks/OPTS-141-glass-visual-traffic.md) Q2 | Look at the van and Civic pair with the owner before closing (Story 1.2 last box, and "Done when"). | sign-off | Look at the two pairs and confirm. | The owner looks at the two image pairs. |
| [OPTS-142](../planning/issues/tasks/OPTS-142-glass-visual-trains.md) Q2 | Owner's look before closing. | sign-off | Look at the capture once it exists. | The owner looks at the capture once it exists. |
| [OPTS-143](../planning/issues/tasks/OPTS-143-glass-visual-scenery.md) Q2 | Owner's look at the with-AO and without-AO capture. | sign-off | Look at the captures once they exist. | The owner looks at the captures once they exist. |
| [OPTS-197](../planning/issues/tasks/OPTS-197-m0066-lead-signoff-and-size-limit-test.md) Q2 | Project-lead sign-off | sign-off | One dated line with map and position, or "no defect found". | One dated line with map and position, or "no defect found". |
| [OPTS-291](../planning/issues/epics/OPTS-291-content-fidelity-pass-pedestrians-parked-and-driving-cars-hamburg-wupp.md) Q2 | Does the project lead accept the re-checks for R-34 to R-41? | sign-off | Accept each entry after reading its trace. | The project lead accepts MI-0059 to MI-0062. MI-0059 was never looked at on screen. |
| [OPTS-253](../planning/issues/tasks/OPTS-253-research-one-definition-of-the-language.md) Q2 | Does the owner give access to `src/vbl/` and `docs/vbl/` of the vehicle project? | owner data | Copy the two folders, or a summary, after a licence and clean-room check. | The two folders of the vehicle project, or a summary, after a licence and clean-room check. |
| [OPTS-291](../planning/issues/epics/OPTS-291-content-fidelity-pass-pedestrians-parked-and-driving-cars-hamburg-wupp.md) Q1 | What happens to R-42 (Wuppertal T-crossings turned by 90°)? | owner data | Name one junction; otherwise option B of the brief. | One junction (map, tile, position). Without one: close R-42 as not reproduced. |
| [OPTS-043](../planning/issues/gaps/OPTS-043-abs-asr-driver-aids.md) Q2 | Which script drives ABS and ASR, and does the stock ABS act on OPTS wheel speeds? | owner data | The relevant scripts are read on an OMSI installation and the result is recorded in prose. | The scripts are read on an OMSI installation and described in prose. |
| [OPTS-049](../planning/issues/tasks/OPTS-049-gamepad-wheel-and-desk-input.md) Q4 | Wheel hardware test. | owner data | One wheel is tested on Linux and Windows and its axis values are recorded. | One wheel, tested on Linux and Windows, with its axis values. |
| [OPTS-208](../planning/issues/stories/OPTS-208-bench-kit-sdk-kits-bench.py-spec-check-and-gltf-export.md) Q1 | Who runs the Blender export twice (AT1)? | owner data | Run the kit twice on a machine with Blender 4.x and record the hashes. | Two runs of the kit on a machine with Blender 4.x, with equal hashes. |
| [OPTS-012](../planning/issues/bugs/OPTS-012-tunnel-zones-empty-splines.md) Q3 | In-game checks still open | game run | One capture at tile 2405_11277 with `zones.query` output. | One capture at tile 2405_11277 with the output of `zones.query`. |
| [OPTS-054](../planning/issues/tasks/OPTS-054-roaming-emergency-services.md) Q3 | One-map game check and the density check. | game run | Check one map in the game, including density. | One map, including density. |
| [OPTS-075](../planning/issues/bugs/OPTS-075-trailer-front-seam-and-couple-front.md) Q3 | In-game check at two speeds on a trailer bus | game run | Drive one trailer bus at two speeds. | One trailer bus at two speeds. |
| [OPTS-078](../planning/issues/tasks/OPTS-078-ai-scripts-near-the-player.md) Q3 | In-game check of criteria 1 and 2. | game run | Check criteria 1 and 2 in the game. | Criteria 1 and 2 in the game. |
| [OPTS-100](../planning/issues/tasks/OPTS-100-texture-fallback-chain.md) Q3 | Runtime test: does OMSI try `.tga`, `.png` or `.jpg` before it logs a miss? | game run | Run the test with OPTS's own fixtures. | OMSI log for `.tga`, `.png` and `.jpg` fixtures made by OPTS. |
| [OPTS-101](../planning/issues/tasks/OPTS-101-dangling-bump-map-and-scenery-texture-references.md) Q3 | Does OMSI skip a missing name, or fail the object? | game run | Test a missing name with a fixture. | OMSI log for a fixture with a missing name. |
| [OPTS-127](../planning/issues/epics/OPTS-127-epic-direct-bevy-dependencies.md) Q2 | Runtime checks that need a game run | game run | One world load with a resource-presence log. | One world load with a log of the registered resources. |
| [OPTS-151](../planning/issues/bugs/OPTS-151-bus-creeps-in-neutral-and-on-flat-ground.md) Q3 | Game measurements and the owner's look | game run | Measure in the game and have the owner look. | Speed from rest in neutral and on flat ground, and the owner's look. |
| [OPTS-153](../planning/issues/bugs/OPTS-153-rail-trains-on-normal-tracks.md) Q3 | Wuppertal2 game check | game run | Check Wuppertal2 in the game. | Wuppertal2 in the game. |
| [OPTS-195](../planning/issues/tasks/OPTS-195-spurhalteassistent-lane-keeping.md) Q3 | In-game check | game run | Check the hint in the game. | The hint in the game. |
| [OPTS-196](../planning/issues/tasks/OPTS-196-m0159-greeting-game-run-and-spatial-playback.md) Q3 | Dated game run | game run | A dated game run. | A dated run with the map name. |
| [OPTS-226](../planning/issues/tasks/OPTS-226-editor-mvp-l2-editing-buffer-and-opts-gui-view-with-the-eight-features.md) Q3 | Who runs the desktop checklist from OPTS-225? | game run | Run the desktop checklist once the view exists. | The desktop checklist, once the view exists. |
| [OPTS-273](../planning/issues/bugs/OPTS-273-doors-3-and-4-do-not-open-with-shift-or-shift.md) Q2 | Verify in the game, and record the parent failure | game run | Check doors 3 and 4 in the game. | Doors 3 and 4 in the game, and the failure on the parent commit. |
| [OPTS-290](../planning/issues/tasks/OPTS-290-water-per-map-water-textures-and-the-water-marker-rule.md) Q2 | Interpolation inside a tile: bilinear or two triangles? | game run | Compare one shore tile with an OMSI screenshot before changing the code. | One shore tile next to an OMSI screenshot. |
| [OPTS-159](../planning/issues/tasks/OPTS-159-perf-static-merging.md) Q2 | Run the instancing bench on an idle machine (five repetitions, three scenes). | measurement | Five repetitions on an idle machine. | Five repetitions of the bench on an idle machine. |
| [OPTS-180](../planning/issues/tasks/OPTS-180-perf-q1-mirror-ladder.md) Q3 | Measurement and visual check | measurement | Compare levels 0 and 1 and check a mirror at speed. | Frame time at levels 0 and 1, and a mirror at speed. |
| [OPTS-242](../planning/issues/tasks/OPTS-242-perf-spawn-batch-measurement.md) Q1 | Who runs the Spandau profile baseline (five repetitions with `OPTS_SYSTEM_TIMING`)? | measurement | Run the Spandau profile five times. | The Spandau profile, five times. |
| [OPTS-302](../planning/issues/tasks/OPTS-302-f-mesh-protected-1-644-keyed-meshes-without-twin-that-the-decoder-reje.md) Q1 | Re-triage the 1,644 `F-MESH-PROTECTED` findings with the exact decoder, or accept them as the known research … | measurement | Repeat the triage once with the present decoder and record the counts. | One triage with the present decoder over the installation. It also waits for OPTS-347. |
| [OPTS-277](../planning/issues/tasks/OPTS-277-audio-spec-volcurve-script-variables-and-omsi-s-3d-fall-off.md) Q-AU01 | What is OMSI's own fall-off with distance? | measurement | Keep the stand-in until the experiment is run. | The OMSI experiment: loudness over distance, with and without the fifth value. Until then the stand-in stays (0099, Q1). |

## Change for the owner to apply

This record does not change `docs/src/vision.md`. Both texts belong to its section "A Game".

1. **Multiplayer (OPTS-046 Q1).** Replace line 91, `- Multiplayer (long-term) with dispatcher/driver roles.`, with:

   > - Multiplayer is not an explicit goal. OPTS runs no server; a session hosted on a player's own computer
   >   may be explored later, with low priority (owner decision 2027-01-02).

2. **Career (OPTS-047 C3).** Replace line 89, `- Single-player career mode with progression.`, with:

   > - Single-player career mode with progression (lowest priority; owner decision 2027-01-02).

No rule file needs a change.

## Consequences

- Decision [0080](0080-iss047-career-first-slice-money-after-m0156.md) stays in force. The proposal in the career report to supersede it is not adopted.
- The open marks of 0098 and 0099 for the points above are answered here. Those records are not edited.
- No new ticket is needed: every follow-up stays in the ticket named in its entry. The `milestone` fields of OPTS-096, OPTS-307 and
  OPTS-308 are changed with that follow-up, not here.
- OPTS-307 and OPTS-310 describe features that are already in the code on master. Their status is checked in those tickets.
- No ticket is closed by this record, because none has its last acceptance item met by it. This record changes no code.
