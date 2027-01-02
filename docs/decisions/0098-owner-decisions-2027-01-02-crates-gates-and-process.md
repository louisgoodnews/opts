# 0098: Owner decisions accepted in advance, 2027-01-02: crates, gates and process

- **Status:** Accepted
- **Date:** 2027-01-02
- **Decided by:** the decision agent, under the owner's advance authorisation of 2027-01-02
- **Scope:** 60 decisions in 25 tickets; 3 points stay open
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

### OPTS-027: M-0124 marked complete with an open item

[Ticket](../planning/issues/tasks/OPTS-027-m0124-evidence.md)

**Q1. Close the M-0124 acceleration and braking items now, or keep them reopened until M-0101 is evidenced?**

- Options: (A) Close M-0124 criteria 2 and 3 on the recorded thresholds, after a green run on master; (B) Keep M-0124 reopened until M-0101 criteria 2 and 3 are also evidenced; (C) Split: close M-0124 on (a), and keep M-0101 open as its own item
- Evidence: brief in the ticket, lines 71 to 84; cites `crates/opts-sim/tests/passenger_mass_acceleration.rs`, `crates/opts-sim/tests/passenger_mass_braking.rs`
- **Decision:** Split: M-0124 closes on its recorded thresholds after a green run; M-0101 stays its own open item.
- Reason: Each card then says one thing. The threshold values in the tests were not compared with the approved margins.
- Confidence: medium. Would change it: The thresholds in the two test files differ from the approved margins.

**Q2. Who runs the green run, and when?**

- Options: (A) an agent run under the build lock; (B) the owner runs it on their machine
- Evidence: brief in the ticket, lines 86 to 90
- **Decision:** An agent runs the tests, under the build lock.
- Reason: CLAUDE.md section 4 allows worktree test runs one at a time.
- Confidence: high.

### OPTS-061: Split opts-bevy to make room under its line budget

[Ticket](../planning/issues/tasks/OPTS-061-split-opts-bevy.md)

**Q1. Close OPTS-061 as superseded by OPTS-065, or finish its target?**

- Options: (A) Close OPTS-061 as superseded by OPTS-065; (B) Keep it open and re-measure
- Evidence: brief in the ticket, lines 96 to 108; cites `docs/dev/research/iss061-2026-12-24.md`, `scripts/structure_audit.py`; also cites `docs/dev/crate-budget.txt` (short or outdated path, not found as written)
- **Decision:** OPTS-061 is superseded by OPTS-065. Its status changes in a bookkeeping follow-up, because its acceptance items are not all met.
- Reason: OPTS-065 carries the same target.
- Confidence: medium.

**Q2. Does the line budget come back?**

- Options: (A) the budget returns and OPTS-061 and OPTS-062 and OPTS-094 use it; (B) no budget, and the size rules (file and function limits) stay the only size gate (CLAUDE.md §9)
- Evidence: brief in the ticket, lines 110 to 112
- **Decision:** No crate line budget. The file and function limits are the only size gate; crate totals are tracking figures.
- Reason: The gate was removed on purpose on 2026-11-27, and CLAUDE.md section 9 names only the two limits. One answer covers OPTS-056, 062, 064, 065, 084 and 094.
- Confidence: medium. Would change it: The owner wants the ratchet back.

**Q3. Order with OPTS-063.**

- Options: see the brief
- Evidence: brief in the ticket, lines 114 to 116
- **Decision:** The Bevy rule text is corrected first; the remaining splits follow it.
- Reason: OPTS-063 option 1 is approved but not written.
- Confidence: medium.

### OPTS-062: Split opts-game to make room under its line budget

[Ticket](../planning/issues/tasks/OPTS-062-split-opts-game.md)

**Q1. Agree the name and boundary of the shared-types crate (stage 2).**

- Options: (A) Accept `opts-game-state` as it is, with only the types and pure helpers; (B) Rename and redo the boundary
- Evidence: brief in the ticket, lines 111 to 119
- **Decision:** `opts-game-state` is the shared-types crate: types and pure helpers only.
- Reason: It has landed with this boundary (OPTS-084).
- Confidence: high.

**Q2. Which feature module moves first?**

- Options: (A) `passengers` (916 and 717 lines incl; (B) `in_game/weather` (1,691 lines, six dependencies); (C) `save` (1,089 plus 929, depends on `passengers`, so it waits f
- Evidence: brief in the ticket, lines 121 to 125
- **Decision:** `passengers` moves first.
- Reason: Smallest dependency set, and it unblocks `save`.
- Confidence: medium. Would change it: A dependency check that finds more edges.

**Q3. The budget (same as OPTS-061 Q2).**

- Options: see the brief
- Evidence: brief in the ticket, lines 127 to 131
- **Decision:** No crate line budget, as in OPTS-061 Q2.
- Reason: Same question.
- Confidence: medium.

### OPTS-063: The crate-graph rule that only three crates may depend on Bevy

[Ticket](../planning/issues/tasks/OPTS-063-bevy-dependency-rule.md)

**Q1. Amend rule 4 to name the exempt crates (option 1 is approved but not written).**

- Options: (A) Write the amendment now, with the exempt list; (B) Keep the rule unwritten
- Evidence: brief in the ticket, lines 85 to 95; cites `docs/dev/research/iss063-2026-12-24.md`, `docs/src/architecture/crate-graph.md`
- **Decision:** Rule 4 names the crates that declare Bevy. `crate-graph.md` already does; the other three places are aligned by the owner.
- Reason: Option 1 was approved on 2026-11-25.
- Confidence: high.

**Q2. Two crates declare `bevy` and are on no list: `opts-ambient-occlusion` and `opts-anti-alias`.**

- Options: (A) Add both to the exempt list (Bevy-facing types only, no engine logic); (B) Route them through the facade `opts-bevy-core` (OPTS-127)
- Evidence: brief in the ticket, lines 97 to 105; cites `docs/src/architecture/crate-graph.md:160-161`
- **Decision:** Neither crate goes on the list.
- Reason: On `98c541c0` only `opts-bevy-core`, `opts-bevy`, `opts-gui`, `opts-game` and `opts-game-state` have a `bevy` line in `Cargo.toml`. This differs from the brief, which predates the facade.
- Confidence: high. Would change it: One of the two declares Bevy again.

**Q3. Owner decision needed: does the amendment name the reason per crate?**

- Options: see the brief
- Evidence: brief in the ticket, lines 107 to 113
- **Decision:** Yes, the rule gives one reason per crate.
- Reason: The ticket asks for it, and it keeps the list from growing unnoticed.
- Confidence: high.

### OPTS-064: Epic: split opts-game into smaller crates

[Ticket](../planning/issues/epics/OPTS-064-epic-split-opts-game.md)

**Q1. Name and boundary of the shared-types crate (stage 2)**

- Options: (A) Treat the landed split as stage 2. OPTS-084 already created `opts-game-state` and its sub-crates (`opts-in-game-types`, …; (B) Create one more shared crate with the name `opts-game-state` proposed here; (C) Keep the question open
- Evidence: brief in the ticket, lines 98 to 106; cites `docs/dev/research/iss064-2026-12-24.md`
- **Decision:** The landed split (`opts-game-state` and its sub-crates) is stage 2.
- Reason: It exists on master with the agreed boundary.
- Confidence: high.

**Q2. May the shared crate depend on Bevy?**

- Options: (A) Yes, through the `opts-bevy` facade only. This is what the owner decided for OPTS-084 on 2026-11-26 ("Bevy routing") and for …; (B) Yes, direct `bevy` dependency
- Evidence: brief in the ticket, lines 108 to 113
- **Decision:** Yes, only through the Bevy facade.
- Reason: The owner's Bevy routing decision of 2026-11-26.
- Confidence: high.

**Q3. The 80,000-line target: keep a gate or close it as met?**

- Options: (A) Close as met, with the measured number; (B) Restore a gate at the measured size (never raised, as the owner's rule says)
- Evidence: brief in the ticket, lines 115 to 126
- **Decision:** The 80,000-line target is a tracking figure; no gate is restored.
- Reason: One answer with OPTS-061 Q2. This differs from the brief, which would restore a gate at the measured size.
- Confidence: medium. Would change it: The owner wants the ratchet back.

### OPTS-065: Epic: split opts-bevy into smaller crates

[Ticket](../planning/issues/epics/OPTS-065-epic-split-opts-bevy.md)

**Q1. Boundary of the shared-types crate (stage 3)**

- Options: see the brief
- Evidence: brief in the ticket, lines 101 to 103
- **Decision:** Types and pure helpers only; systems stay in `opts-bevy`.
- Reason: The same rule as OPTS-064.
- Confidence: high.

**Q2. Bevy dependency for the shared crate (OPTS-063)**

- Options: see the brief
- Evidence: brief in the ticket, lines 105 to 107
- **Decision:** Answered by the Bevy routing decision of 2026-11-26: import through the facade.
- Reason: No new exemption is needed.
- Confidence: high.

**Q3. The 35,000-line target for `opts-bevy`**

- Options: (A) Keep the 35,000 target and a gate at the measured size; (B) Re-base the target on the measured size after stage 3
- Evidence: brief in the ticket, lines 109 to 120
- **Decision:** 35,000 lines stays the target, re-measured after each stage; it is not a gate.
- Reason: One answer with OPTS-061 Q2.
- Confidence: medium. Would change it: The owner wants the ratchet back.

### OPTS-066: Epic: split opts-sim into smaller crates

[Ticket](../planning/issues/epics/OPTS-066-epic-split-opts-sim.md)

**Q1. Which split comes first: the shared vehicle types, or the script module (stages 4 and 5)?**

- Options: (A) Move `script` first. The research note (2026-12-24) says `script` has no code dependency on `vehicle`, so it can move without the …; (B) Move the shared vehicle types first into their own crate; (C) Split `vehicle` first, then `script`
- Evidence: brief in the ticket, lines 97 to 105; cites `docs/dev/research/iss066-2026-12-24.md`
- **Decision:** `script` moves first, after a grep confirms that it has no reference to `vehicle`; otherwise the shared types move first.
- Reason: The research found no such dependency.
- Confidence: medium. Would change it: The grep finds one.

**Q2. Owner of the driver aids and the electric charge after the split**

- Options: (A) Keep them in the vehicle crate; (B) Move them to their own crate (a name such as `opts-sim-aids`, the owner chooses)
- Evidence: brief in the ticket, lines 107 to 116; also cites `vehicle/aids.rs`, `vehicle/fuel/charge.rs` (short or outdated path, not found as written)
- **Decision:** Aids and charge get their own crate, `opts-sim-aids`, after Q1.
- Reason: Each feature can grow on its own (OPTS-064).
- Confidence: medium. Would change it: They need too much vehicle state.

### OPTS-067: Epic: split opts-game's omsi_world into smaller crates

[Ticket](../planning/issues/epics/OPTS-067-epic-split-omsi-world.md)

**Q1. Does `WorldLoadJob` stay in `opts-game`, or move?**

- Options: (A) Accept the recommendation; (B) Move `WorldLoadJob` into `opts-world-load`; (C) Keep the job and move nothing more from `omsi_world`
- Evidence: brief in the ticket, lines 94 to 102
- **Decision:** `WorldLoadJob` stays in `opts-game`; the code it feeds moves out behind a trait.
- Reason: No cycle, and it is the ticket's own recommendation.
- Confidence: medium. Would change it: `opts-world-load` already holds the job when the work starts.

**Q2. The epic's target is already met in its own terms; retarget or close?**

- Options: (A) Retarget the epic to `opts-world-load` with new stages; (B) Close this epic as met, and open a new epic for `opts-world-load`
- Evidence: brief in the ticket, lines 104 to 115
- **Decision:** The target counts as met; `opts-world-load` gets its own epic. Closing waits for the other acceptance items.
- Reason: The brief's measured numbers show the goal is reached.
- Confidence: medium.

### OPTS-068: Epic: split opts-game's shell and pause functions into smaller crates

[Ticket](../planning/issues/epics/OPTS-068-epic-split-shell-and-pause.md)

**Q1. Was the shared-state decision approved?**

- Options: (A) Confirm it as approved, citing the OPTS-084 split and the 2026-11-26 owner decisions; (B) Leave it open
- Evidence: brief in the ticket, lines 88 to 101
- **Decision:** The shared-state decision is approved; OPTS-064 is corrected to match.
- Reason: The OPTS-084 split and the decisions of 2026-11-26 already rest on it.
- Confidence: high.

### OPTS-083: Audit the codebase against the coding rules

[Ticket](../planning/issues/tasks/OPTS-083-audit-against-coding-rules.md)

**Q1. Fix the violations first, or change the rules first?**

- Options: (A) Fix clear violations first, in small batches, and bring the rule questions to the owner after; (B) Decide every rule first
- Evidence: brief in the ticket, lines 51 to 61; cites `docs/dev/research/iss083-2026-12-24.md`, `scripts/structure_audit.py`
- **Decision:** Fix undisputed violations first, in small batches.
- Reason: It needs no rule change.
- Confidence: medium.

**Q2. Dead-code allows (8): remove or justify?**

- Options: (A) remove; (B) keep and record the reason
- Evidence: brief in the ticket, lines 63 to 65
- **Decision:** Remove each dead-code allow that has no stated reason.
- Reason: An allow without a reason hides dead code.
- Confidence: medium.

**Q3. Bevy in four crates.**

- Options: see the brief
- Evidence: brief in the ticket, lines 67 to 69
- **Decision:** OPTS-063 option 1 governs; the four-crate decision is reworded to name the list.
- Reason: The later decision, and it matches the manifests.
- Confidence: medium.

**Q4. Test temp files.**

- Options: see the brief
- Evidence: brief in the ticket, lines 71 to 75
- **Decision:** Yes, the temp-file rule still applies to tests.
- Reason: CLAUDE.md section 3 states it.
- Confidence: high.

### OPTS-084: Epic: split opts-game-state into smaller crates

[Ticket](../planning/issues/epics/OPTS-084-epic-split-opts-game-state.md)

**Q1. The Bevy exemption for the three new crates (decision 1)**

- Options: see the brief
- Evidence: brief in the ticket, lines 107 to 109
- **Decision:** Answered: the crates import Bevy through the facade.
- Reason: Decision of 2026-11-26.
- Confidence: high.

**Q2. Is the budget 504 replaced by the measured total (292), and is that the way to meet it?**

- Options: (A) Set the budget to the measured total after the split, and stop at a single-concern crate; (B) Keep splitting until each crate has one concern
- Evidence: brief in the ticket, lines 111 to 118
- **Decision:** No budget; 292 lines is a tracking figure, and a further split needs a reason of its own.
- Reason: One answer with OPTS-061 Q2.
- Confidence: medium. Would change it: The owner wants the ratchet back.

**Q3. Names of the settings crate and whether `look` moves with it**

- Options: (A) Keep `opts-game-settings` as proposed, and move `look` with it. Reason: `settings` reads `look` in two places (ticket), so they …; (B) Keep `look` in `opts-game-state`
- Evidence: brief in the ticket, lines 120 to 131; cites `crates/opts-game-settings/Cargo.toml:17`
- **Decision:** Keep `opts-game-settings`, and move `look` with it.
- Reason: `settings` reads `look` in two places.
- Confidence: medium.

### OPTS-085: Epic: split opts-traffic into smaller crates

[Ticket](../planning/issues/epics/OPTS-085-epic-split-opts-traffic.md)

**Q1. Where does `Blinker` live?**

- Options: (A) Keep it in `opts-traffic-lanes` (as landed); (B) Move it to `opts-vehicle-traits` as recommended
- Evidence: brief in the ticket, lines 113 to 120; cites `crates/opts-traffic-lanes/src/lib.rs:19`, `crates/opts-traffic/src/lib.rs:43`
- **Decision:** `Blinker` stays in `opts-traffic-lanes`.
- Reason: It has landed there without a cycle.
- Confidence: high.

**Q2. Is the optional stage 2 (`opts-traffic-import`, `opts-traffic-course`) wanted now?**

- Options: (A) Now, for room for M-0111; (B) Later, when M-0111 needs the room
- Evidence: brief in the ticket, lines 122 to 129
- **Decision:** Stage 2 waits until M-0111 needs the room.
- Reason: No present need.
- Confidence: medium. Would change it: M-0111 is blocked by size.

**Q3. Agent tests (about 1,450 lines inside `src/agent/tests*`)**

- Options: (A) Move them to `tests/` as the global rule says; (B) Keep them in `src/` as the ticket says
- Evidence: brief in the ticket, lines 131 to 142
- **Decision:** The agent tests follow decision 0094: `<module>/tests/*.rs` as child modules.
- Reason: 0094 (2027-01-01) replaces the rule the brief cites.
- Confidence: high.

### OPTS-090: Epic: split opts-light-quality into smaller crates

[Ticket](../planning/issues/epics/OPTS-090-epic-split-opts-light-quality.md)

**Q1. Bevy exemption for `opts-light-quality-core` (rule 4)**

- Options: see the brief
- Evidence: brief in the ticket, lines 98 to 100
- **Decision:** No exemption is needed.
- Reason: The core crate has no dependencies.
- Confidence: high.

**Q2. Solve the 2-line overrun by a split or by cutting 2 lines?**

- Options: (A) Cut or move 2 lines (for example a comment or a helper that belongs elsewhere); (B) Complete the split (`ladder` and `resolve` into the core); (C) Apply the owner's global test rule first, then re-measure
- Evidence: brief in the ticket, lines 102 to 108
- **Decision:** Move the tests by decision 0094 and measure again; split only if a reason remains.
- Reason: The split was asked for to pass a size gate that no longer exists.
- Confidence: medium.

**Q3. How are the 485 test lines divided between the core and the facade?**

- Options: see the brief
- Evidence: brief in the ticket, lines 110 to 118
- **Decision:** Decision 0094 applies; no separate division.
- Reason: Each test goes with its module.
- Confidence: high.

### OPTS-092: Epic: split opts-spatial-zones into smaller crates

[Ticket](../planning/issues/epics/OPTS-092-epic-split-opts-spatial-zones.md)

**Q1. Bevy exemption for `opts-spatial-zones-view` (rule 4)**

- Options: see the brief
- Evidence: brief in the ticket, lines 96 to 98
- **Decision:** No exemption is needed.
- Reason: Bevy routing decision of 2026-11-26.
- Confidence: high.

**Q2. Facade or consumer change for the view crate**

- Options: (A) `opts-bevy` depends on the view crate directly; (B) The base keeps the view types in another form (for example, moves the overlay data types into the base); (C) Do not split; apply the global test rule
- Evidence: brief in the ticket, lines 100 to 112
- **Decision:** Do not split; apply decision 0094.
- Reason: As OPTS-090 Q2.
- Confidence: medium.

### OPTS-094: Move the tests out of src/ into their own tests/ directories

[Ticket](../planning/issues/tasks/OPTS-094-move-in-source-tests-to-tests-dirs.md)

**Q1. Widening private items for moved tests: keep route A, or change the approach?**

- Options: (A) Keep route A, with a widening list per batch; (B) Rewrite the tests to use the public API, or keep pure unit tests in `src/`; (C) A `test-support` feature
- Evidence: brief in the ticket, lines 69 to 80
- **Decision:** No private item is widened; the tests become child modules by decision 0094.
- Reason: A `#[path]` child module reaches private items, so route A is no longer needed. This differs from the brief, which predates 0094.
- Confidence: high.

**Q2. The budget clause cannot be met.**

- Options: see the brief
- Evidence: brief in the ticket, lines 82 to 86; also cites `docs/dev/crate-budget.txt` (short or outdated path, not found as written)
- **Decision:** Remove the budget clause from the epic.
- Reason: As OPTS-061 Q2.
- Confidence: medium. Would change it: The owner wants the ratchet back.

**Q3. Full workspace gate for the next batch.**

- Options: (A) run the per-crate test for each batch, and the full gate on a machine with enough disk; (B) accept per-crate results as the gate for this ticket
- Evidence: brief in the ticket, lines 88 to 92
- **Decision:** Per-crate tests in each batch; the batch run of the build queue is the gate.
- Reason: CLAUDE.md section 2 (OPTS-334) now describes that gate, and the full run ran out of disk.
- Confidence: medium.

### OPTS-095: The opts-bevy dependency cycle blocks Bevy routing for crate splits

[Ticket](../planning/issues/tasks/OPTS-095-opts-bevy-dependency-cycle.md)

**Q1. Close OPTS-095 as superseded?**

- Options: (A) Close as superseded, after a cargo-resolved check of the graph; (B) Keep it open as the rule record
- Evidence: brief in the ticket, lines 74 to 84; cites `docs/dev/research/iss095-2026-12-24.md`, `docs/src/architecture/crate-graph.md:119`
- **Decision:** Close as superseded once a resolved check of the graph shows no cycle and the rule of Q2 is written.
- Reason: The facade removed the cause; no cargo run was made here.
- Confidence: medium. Would change it: The check finds a cycle.

**Q2. Put the split rule into the standards.**

- Options: (A) add it to the epic method and to `docs/src/contributing/standards.md`; (B) keep it in the ticket only
- Evidence: brief in the ticket, lines 86 to 90; cites `docs/src/contributing/standards.md`
- **Decision:** The split rule goes into the epic method and the standards. The owner applies the text.
- Reason: Otherwise later splits do not see it.
- Confidence: medium.

### OPTS-096: Epic: opts-debugger, a development toolkit crate

[Ticket](../planning/issues/epics/OPTS-096-epic-opts-debugger-toolkit.md)

**Q1. Milestone assignment**

- Options: see the brief
- Evidence: brief in the ticket, lines 87 to 89
- **Open.** Recommendation: Assign it to the phase that owns development tooling.
- Reason: Only the owner assigns the milestone; no code depends on it.

**Q2. Reuse `opts-cli` for the client, or an own client?**

- Options: (A) Own client inside `opts-debugger`, as the owner decided on 2026-11-26 (decision 3); (B) Reuse `opts-cli`, as the research recommends
- Evidence: brief in the ticket, lines 91 to 96
- **Decision:** An own client inside `opts-debugger`.
- Reason: The owner decided it on 2026-11-26, and the code follows it.
- Confidence: high.

**Q3. Trace tool routing through `opts-bevy`**

- Options: see the brief
- Evidence: brief in the ticket, lines 98 to 104
- **Decision:** Answered: the trace types come through `opts-bevy`.
- Reason: Decision 2 of 2026-11-26.
- Confidence: high.

### OPTS-109: Epic: an OMSI reader foundation (file lookup and reading, text and binary branches)

[Ticket](../planning/issues/epics/OPTS-109-epic-omsi-reader-foundation.md)

**Q1. Must `opts-omsi-binary` depend on `opts-omsi-reader` (open *Done when* item)?**

- Options: (A) Accept the graph as built and amend the ticket's *Done when*; (B) Add the edge now
- Evidence: brief in the ticket, lines 114 to 121; cites `docs/src/adr/0016-omsi-reader-foundation.md`
- **Decision:** Accept the graph as built and amend the Done-when.
- Reason: It works without the extra edge.
- Confidence: medium. Would change it: A shared primitive that needs the edge.

**Q2. Chunk walking: in scope or dropped?**

- Options: see the brief
- Evidence: brief in the ticket, lines 123 to 125; cites `docs/src/formats/binary/o3d-chunks.md`
- **Decision:** Generic chunk walking is out of scope.
- Reason: `.o3d` has no chunk length field.
- Confidence: medium.

**Q3. Texture decoding (`.dds`, `.bmp`, `.tga`) and the milestone**

- Options: see the brief
- Evidence: brief in the ticket, lines 127 to 133
- **Decision:** Open a ticket for texture decoding now; the owner assigns its milestone.
- Reason: It keeps the move tracked.
- Confidence: medium.

### OPTS-126: Epic: decouple the five crates from Bevy through the opts-bevy facade

[Ticket](../planning/issues/epics/OPTS-126-epic-decouple-ground-height-and-state-crates.md)

**Q1. Entity IDs in data crates (D-ENTITY)**

- Options: (A) Keep `u64` bits (`Entity::to_bits`) in data fields; (B) Use `Entity` through the `opts-bevy` facade
- Evidence: brief in the ticket, lines 188 to 193
- **Decision:** Saved fields use `u64` bits; in-memory fields may use `Entity` through the facade.
- Reason: No Bevy type gets into a saved file.
- Confidence: medium.

**Q2. Theme scope (D-THEME, extended scope accepted?)**

- Options: see the brief
- Evidence: brief in the ticket, lines 195 to 197
- **Decision:** Go on with the extended theme scope; check that `serde` does not leak.
- Reason: The ticket records it as in force.
- Confidence: high.

**Q3. Camera (D-CAMERA a2)**

- Options: see the brief
- Evidence: brief in the ticket, lines 199 to 201
- **Decision:** Go on with a2: only `CameraSetup` moves.
- Reason: 6 edits against 73 for a1.
- Confidence: high.

**Q4. The failing `opts-game` test and the flaky `opts-world-load` test**

- Options: see the brief
- Evidence: brief in the ticket, lines 203 to 209; cites `crates/opts-world-load/src/tile/zones_system_tests.rs:50`
- **Decision:** The failing test is named and the zones test is run ten times under the build lock.
- Reason: The cause is not known. No run was made here.
- Confidence: medium.

### OPTS-127: Epic: direct Bevy dependencies outside the exempt crates (rule 4)

[Ticket](../planning/issues/epics/OPTS-127-epic-direct-bevy-dependencies.md)

**Q1. Sign-off on the `MainCamera` reflection removal (stage 1 deviation)**

- Options: (A) Accept. The ticket found no `register_type` or type-registry lookup of `MainCamera`. The current file …; (B) Restore `Reflect` with a manual impl
- Evidence: brief in the ticket, lines 186 to 191; cites `crates/opts-main-camera/src/lib.rs:14-15`
- **Decision:** Accept the removal of `MainCamera` reflection.
- Reason: The ticket found no use of it.
- Confidence: medium. Would change it: A use of reflection.

**Q2. Runtime checks that need a game run**

- Options: see the brief
- Evidence: brief in the ticket, lines 193 to 195; also cites `in_game/loading_pipeline.rs` (short or outdated path, not found as written)
- **Open.** Recommendation: One world load with a resource-presence log.
- Reason: It needs a game run.

**Q3. Milestone**

- Options: see the brief
- Evidence: brief in the ticket, lines 197 to 199
- **Open.** Recommendation: The owner names the milestone.
- Reason: Milestone assignment.

**Q4. Rule 4 text (stage 4)**

- Options: see the brief
- Evidence: brief in the ticket, lines 201 to 205
- **Decision:** The list does not grow. `crate-graph.md` rule 4 already says so; the owner aligns the other places.
- Reason: The Done-when asks for this, and the manifests match.
- Confidence: high.

### OPTS-232: Gate: run only what the change touches, with targeted tests

[Ticket](../planning/issues/tasks/OPTS-232-gate-change-based-selection.md)

**Q1. How is the full-run timing met when full gates are ruled out?**

- Options: (a) one timed full run; (b) measure the change-based run and cite the estimate; (c) drop the criterion
- Evidence: `docs/planning/issues/tasks/OPTS-232-gate-change-based-selection.md` decision brief
- **Decision:** Option b: measure the change-based run and cite the estimate of 1,000 to 3,000 s as an estimate.
- Reason: The owner ruled out full gates on 2026-12-27.
- Confidence: medium. Would change it: The owner allows one full run.

### OPTS-235: Gate: commit tier without tests, run before each commit

[Ticket](../planning/issues/tasks/OPTS-235-gate-commit-tier.md)

**Q1. Does the owner accept the commit tier (option D) as the gate for `advance`?**

- Options: (A) Accept (recommended); (B) Keep `--fast` as the commit gate; (C) Accept the commit tier only for commits that touch no code
- Evidence: brief in the ticket, lines 43 to 49; cites `scripts/local_ci.py:9-10`, `scripts/prflow/README.md:48`, `docs/dev/research/gate-optimisation-2026-12-27.md:82`
- **Decision:** Accept the commit tier as a check in worktrees.
- Reason: Decision 0091 defines it. The batch run on master stays the gate (OPTS-334).
- Confidence: medium.

**Q2. What is the warm commit-tier timing?**

- Options: see the brief
- Evidence: brief in the ticket, lines 51 to 54
- **Decision:** An agent measures it under the build lock.
- Reason: No owner input is needed.
- Confidence: medium.

### OPTS-251: Board cards without an issue file, and when BOARD.md becomes generated

[Ticket](../planning/issues/tasks/OPTS-251-board-cards-without-issue-file.md)

**Q1. How are the 92 open cards without an issue number sorted?**

- Options: (A) Apply the report's proposal (recommended). Milestone cards stay cards; every other open card gets an issue file with its text; (B) Leave the cards without files; (C) Fix the 22 contradictions first, then sort
- Evidence: brief in the ticket, lines 47 to 53
- **Decision:** Apply the report's sorting: milestone cards stay, every other open card gets an issue file. Guessed values are marked for the owner.
- Reason: It loses no card.
- Confidence: medium.

**Q2. Does `BOARD.md` become generated from the issue files?**

- Options: (A) Keep it hand-written. Decision 0093 says so (`docs/decisions/0093-template-structure-adopted.md:10`); (B) Generate it fully from the issue files; (C) Hybrid: keep the board hand-written, generate only the status column and counts (recommended)
- Evidence: brief in the ticket, lines 55 to 61; cites `docs/decisions/0093-template-structure-adopted.md:10`, `scripts/roadmap_audit.py`
- **Decision:** `BOARD.md` is generated. Definitions and rules come from `docs/planning/board-intro.md`; the old changelog stays in the archive.
- Reason: This is the state on master (OPTS-332). It replaces "the board stays hand-written" in decision 0093 and differs from the brief, which predates the generator.
- Confidence: medium.

### OPTS-278: Local CI: green run of the local-ci job on Windows and macOS

[Ticket](../planning/issues/tasks/OPTS-278-local-ci-green-run-of-the-local-ci-job-on-windows-and-macos.md)

**Q1. Must the `local-ci` job be green on Windows and macOS before this item closes, and who runs those runs?**

- Options: see the brief
- Evidence: brief in the ticket, lines 35 to 52; cites `scripts/local-ci.sh`, `scripts/local_ci.py`, `.github/workflows/ci.yml`
- **Decision:** Linux, Windows and macOS all count. Each needs one green run of `local_ci.py` on a real machine or a manually started runner. GitHub CI never decides a merge. If no machine is found by the next milestone, the ticket says "not verified" for the missing system.
- Reason: The code and `ci.yml` support all three; CLAUDE.md section 2 keeps merges local.
- Confidence: medium. Would change it: The owner drops a system.

### OPTS-281: Migrate the engine crates to opts-model, module by module

[Ticket](../planning/issues/tasks/OPTS-281-migrate-the-engine-crates-to-opts-model-module-by-module.md)

**Q1. In which order should the engine crates move from the `opts-core` facade to `opts-model`, and does the ticket need a milestone?**

- Options: see the brief
- Evidence: brief in the ticket, lines 31 to 49; cites `docs/src/roadmap/phase-13/README.md:5`, `docs/src/roadmap/phase-13/README.md:43`, `docs/src/roadmap/README.md:28`
- **Decision:** Module by module, `opts-catalogue` first. The milestone stays with the owner.
- Reason: The phase plan names it as the trial.
- Confidence: medium.

## Rule change for the owner to apply

This record changes none of these files.

1. **Bevy rule (OPTS-063, OPTS-127).** `docs/src/architecture/crate-graph.md` rule 4 already has the right list.
   Three other places do not. Proposed text for `CLAUDE.md` section 9 and `docs/src/contributing/standards.md:470`:

   > Bevy is a direct dependency only of `opts-bevy-core` (re-exports it for the leaf crates), `opts-bevy`
   > (engine plugins), `opts-gui` (user interface), `opts-game` (composition root) and `opts-game-state`
   > (derives on shared types; no systems). The list does not grow. Every other crate imports Bevy through
   > `opts-bevy-core` or `opts-bevy`.

   In `CONTRIBUTING.md:79`, remove `opts-ambient-occlusion` and `opts-anti-alias` from the list.
2. **Split rule (OPTS-095).** Proposed text for the crate rules in `docs/src/contributing/standards.md`:

   > Before a crate is split, check the graph. If `opts-bevy` reaches the crate, a part that needs Bevy stays
   > in the facade or in `opts-bevy`; only the Bevy-free part moves out, and it must not depend on `opts-bevy`.

## Consequences

- The sentence "the board stays hand-written" in [decision 0093](0093-template-structure-adopted.md) no longer applies (OPTS-251).
- No crate has a line budget. This answer is the same for OPTS-056, 061, 062, 064, 065, 084 and 094.
- New tickets are needed for: OPTS-067 Q2, OPTS-109 Q3. None was opened here.
- All other work that follows stays in the ticket named in each heading. This record changes no code.
