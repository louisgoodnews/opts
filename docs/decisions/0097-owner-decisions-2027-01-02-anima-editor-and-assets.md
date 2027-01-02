# 0097: Owner decisions accepted in advance, 2027-01-02: Anima, editor and asset tools

- **Status:** Accepted
- **Date:** 2027-01-02
- **Decided by:** the decision agent, under the owner's advance authorisation of 2027-01-02
- **Scope:** 59 decisions in 25 tickets; 7 points stay open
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

### OPTS-145: Epic: editor builder tool for procedural generation, and an asset library

[Ticket](../planning/issues/epics/OPTS-145-epic-editor-procedural-builder-and-asset-library.md)

**Q1. Native spline and mesh formats (what the builder writes)**

- Options: (A) Vegetation first, on the existing object record; (B) Define the spline record first
- Evidence: brief in the ticket, lines 71 to 78
- **Decision:** Vegetation first, on the existing object record.
- Reason: It needs no new format.
- Confidence: medium.

**Q2. ID rule for generated splines**

- Options: (A) UUID v7 for every element; (B) Stable keyed IDs for generated elements, with an override layer (research's proposal)
- Evidence: brief in the ticket, lines 80 to 87
- **Decision:** Generated elements get stable keyed IDs with an override layer.
- Reason: Manual edits survive a new run.
- Confidence: medium.

**Q3. Terrain height and the mesh format**

- Options: see the brief
- Evidence: brief in the ticket, lines 89 to 91
- **Decision:** Terrain and the mesh format are decided after the first generator.
- Reason: Vegetation should not need them (the brief marks this unverified).
- Confidence: medium.

**Q4. OSM-derived roads: licence**

- Options: (A) Do not use OSM data; (B) Use OSM data with attribution and share-alike after a legal read
- Evidence: brief in the ticket, lines 93 to 100
- **Decision:** Use no OSM data for now. Whether it may ever be used stays open until a legal read.
- Reason: It avoids a licence duty nobody has checked.
- Confidence: medium. Would change it: The legal read.

**Q5. Asset licence for the library**

- Options: see the brief
- Evidence: brief in the ticket, lines 102 to 108
- **Decision:** Only CC0 sources, with source and licence recorded per asset. Check each source page before using it.
- Reason: The simplest licence position; the claims on the pages were not verified.
- Confidence: medium.

### OPTS-200: Epic: Blender agent toolkit for OPTS content

[Ticket](../planning/issues/epics/OPTS-200-blender-agent-toolkit-epic.md)

**Q1. Confirm the answers to D1 to D7 and copy them into the strategy**

- Options: see the brief
- Evidence: brief in the ticket, lines 58 to 69
- **Decision:** D1 to D7 are answered already.
- Reason: `206-strategy.md` section 9 records them (2026-12-25); the brief is out of date here.
- Confidence: high.

**Q2. Legal read on the GPL exposure (D2)**

- Options: (A) call-only and no bundling, with a legal read before shipping; (B) bundle; (C) build123d (Apache-2.0 per the docs, not checked here) if the legal read goes against GPL-bound scripts
- Evidence: brief in the ticket, lines 71 to 75; cites `docs/dev/research/blender-toolkit/206-strategy.md`
- **Open.** Recommendation: Call Blender only and bundle nothing; get a legal read before shipping.
- Reason: The GPL question is a licence question. D2 already sets the call-only rule.

### OPTS-203: Research: export and validation pipeline

[Ticket](../planning/issues/tasks/OPTS-203-export-and-validation-pipeline.md)

**OI-1. Which checker validates FBX (path C)?**

- Options: approve a checker after its licence is read; drop path C
- Evidence: `docs/dev/research/blender-toolkit/203-export-and-validation.md` lines 65 and 74
- **Open.** Recommendation: Drop path C, or read the licence of the checker first. Until then path C stays unvalidated and its results are not accepted.
- Reason: It is a licence question and no licence was read.

**OI-2. Are the OBJ rules O1 to O5 confirmed (path B)?**

- Options: confirm; change
- Evidence: `docs/dev/research/blender-toolkit/203-export-and-validation.md` lines 57 to 62 and 75
- **Decision:** Confirm O1 to O5 with the two negative fixtures.
- Reason: They check syntax, numbers, indices, materials and bounds without an outside tool. The change to `28-assets` needs a ticket.
- Confidence: medium. Would change it: A valid kit export that a rule rejects.

### OPTS-208: Bench kit `sdk/kits/bench.py`: spec check and glTF export

[Ticket](../planning/issues/stories/OPTS-208-bench-kit-sdk-kits-bench.py-spec-check-and-gltf-export.md)

**Q1. Who runs the Blender export twice (AT1)?**

- Options: (A) The owner, or a tester, runs the kit on a machine with Blender 4.x and records the hash; (B) The agent installs Blender in the sandbox, as a user-installed binary (decision D2); (C) Accept AT1 as untested
- Evidence: brief in the ticket, lines 56 to 61; cites `docs/dev/research/blender-chain-handback.md`
- **Open.** Recommendation: Run the kit twice on a machine with Blender 4.x and record the hashes.
- Reason: It needs such a machine.

**Q2. Are the exporter option names right?**

- Options: see the brief
- Evidence: brief in the ticket, lines 63 to 63
- **Decision:** The same Blender run answers it.
- Reason: No separate work.
- Confidence: high.

**Q3. Supported Blender range and the D6 check. D3 (`docs/dev/research/blender-toolkit/206-strategy.md`, section 9, line 208) replaced the single pin with a stated supported range. The ticket does not state one. D6 needs an in-game …**

- Options: (A) Set the range to the version actually tested; (B) A wide range, untested
- Evidence: brief in the ticket, lines 65 to 73; cites `docs/dev/research/blender-toolkit/206-strategy.md`
- **Decision:** The supported range is the version or versions actually tested.
- Reason: It claims nothing unproven.
- Confidence: medium. Would change it: More tested versions.

### OPTS-209: Module `28-assets` (fast): Khronos validator and stdlib counts and bounds

[Ticket](../planning/issues/stories/OPTS-209-module-28-assets-fast-khronos-validator-and-stdlib-counts-and-bounds.md)

**Q1. What is the minimum Node.js version?**

- Options: (A) 18, the ticket's guess; (B) The current LTS at the time of the decision
- Evidence: brief in the ticket, lines 49 to 53; cites `scripts/ci/checks/28-assets.py`
- **Decision:** The minimum is Node 22.
- Reason: The gate machine has 22.24.0, and 18 (`asset_check.py:33`) is past its end of life. This differs from the brief ("current LTS"), which could make the local gate fail.
- Confidence: medium. Would change it: The machine moves to a newer LTS.

**Q2. Pin the validator package. The validator is an npm package (`gltf-validator`), downloaded at run time and not pinned (ticket, status).**

- Options: (A) An exact version plus an integrity hash; (B) A floating latest version
- Evidence: brief in the ticket, lines 55 to 59
- **Decision:** Exact version plus an integrity hash.
- Reason: The version is pinned already (`asset_check.py:35`); the hash is missing.
- Confidence: high.

**Q3. Does a missing Node skip or fail?**

- Options: see the brief
- Evidence: brief in the ticket, lines 61 to 65; cites `scripts/ci/checks/28-assets.py:2`
- **Decision:** Skip with a named reason; `--strict` fails.
- Reason: The plan (AT6) says so.
- Confidence: high.

### OPTS-211: Tool wrappers `blender_run` and `asset_validate`: job folder, timeout, hash log

[Ticket](../planning/issues/stories/OPTS-211-tool-wrappers-blender_run-and-asset_validate-job-folder-timeout-hash-l.md)

**Q1. Where does a job folder live, and what is the timeout?**

- Options: (A) Job folders under the project scratch folder (CLAUDE.md §3 forbids `/tmp` for scratch); (B) Job folders inside the repository
- Evidence: brief in the ticket, lines 49 to 57
- **Decision:** Job folders go into the project scratch folder; the default timeout is 300 s, with an override per job.
- Reason: CLAUDE.md section 3. 300 s is a starting value with no measurement behind it.
- Confidence: low. Would change it: Real export times.

### OPTS-213: OPTS glTF importer rules in Rust (fixture test in `CARGO_TARGET_TMPDIR`)

[Ticket](../planning/issues/stories/OPTS-213-opts-gltf-importer-rules-in-rust-fixture-test-in-cargo_target_tmpdir.md)

**Q1. Does the importer stay in slice 1, or move to slice 2?**

- Options: (A) Keep it in slice 1; (B) Move it to slice 2
- Evidence: brief in the ticket, lines 49 to 57; cites `docs/dev/research/blender-toolkit/206-strategy.md`
- **Decision:** The importer moves to slice 2.
- Reason: It then does not hold up slice 1.
- Confidence: medium.

### OPTS-215: Epic: OPTS scripting language and built-in editor

[Ticket](../planning/issues/epics/OPTS-215-epic-opts-scripting-language-and-built-in-editor.md)

**Q1. Confirm the answers to D1 to D8**

- Options: see the brief
- Evidence: brief in the ticket, lines 46 to 58
- **Decision:** D1 to D8 stand as the strategy recommends; the strategy text should say so.
- Reason: OPTS-224 and OPTS-227 record the owner's acceptance of 2026-12-25.
- Confidence: high.

**Q2. Which decisions gate the started implementation issues?**

- Options: see the brief
- Evidence: brief in the ticket, lines 60 to 66; cites `docs/dev/research/opts-scripting/219-strategy.md`
- **Decision:** OPTS-220 and OPTS-225 are checked against D1 and D5 before they merge.
- Reason: It costs little.
- Confidence: medium.

### OPTS-223: Engine boundary: read snapshot, manifest, command buffer applied after the set, sorted

[Ticket](../planning/issues/tasks/OPTS-223-engine-boundary-read-snapshot-manifest-command-buffer-applied-after-th.md)

**Q1. Unit and range of `throttle`**

- Options: (A) a fraction from 0.0 to 1.0; (B) percent from 0 to 100
- Evidence: brief in the ticket, lines 60 to 64
- **Decision:** `throttle` is a fraction from 0.0 to 1.0.
- Reason: The usual pedal form; not checked in the code.
- Confidence: medium. Would change it: The controller uses another range.

**Q2. Types of `position`, `walk_toward` and the return type of `nearest`**

- Options: see the brief
- Evidence: brief in the ticket, lines 66 to 68; cites `crates/opts-script-lang/src/check/catalogue.rs`
- **Decision:** The types come from the manifest of this ticket.
- Reason: One source.
- Confidence: medium.

**Q3. Typed handle for `nearest` and `position`**

- Options: (A) a typed handle (a wrapper that names the object kind) (recommended): the checker can then refuse a person handle where a vehicle …; (B) a plain id
- Evidence: brief in the ticket, lines 70 to 72
- **Decision:** A typed handle.
- Reason: The checker can refuse a person where a vehicle is meant.
- Confidence: medium.

**Q4. Manifest as the single source**

- Options: see the brief
- Evidence: brief in the ticket, lines 74 to 80
- **Decision:** The manifest is the single source.
- Reason: OPTS-221 item 4 says so.
- Confidence: high.

### OPTS-226: Editor MVP: L2 editing buffer and opts-gui view with the eight features of strategy section 3

[Ticket](../planning/issues/tasks/OPTS-226-editor-mvp-l2-editing-buffer-and-opts-gui-view-with-the-eight-features.md)

**Q1. Keep the current view on `bevy_text::EditableText` (Option A), or switch?**

- Options: (A) Keep Option A (recommended); (C) Switch to a custom text view
- Evidence: brief in the ticket, lines 72 to 77; cites `docs/dev/research/iss226-editor-mvp-handback.md`
- **Decision:** Keep `bevy_text::EditableText`.
- Reason: The spike chose it, and undo already exists in the buffer.
- Confidence: medium. Would change it: The desktop checklist fails.

**Q2. Should feature 6 (Run and Stop with output panel) wait for OPTS-224, or ship without it?**

- Options: (A) Wait (status quo); (B) Ship the MVP without feature 6 and add Run later (recommended); (C) Show a disabled Run button with a message
- Evidence: brief in the ticket, lines 79 to 86; cites `docs/dev/research/opts-scripting/219-strategy.md:129-141`
- **Decision:** The first version ships without Run and Stop; they follow with OPTS-224. T7 of the strategy is complete only then.
- Reason: A8 asks that every command has an action and a test, not that this feature exists.
- Confidence: medium.

**Q3. Who runs the desktop checklist from OPTS-225?**

- Options: (A) Owner runs the checklist once, after the view exists (recommended); (B) Rely on headless tests only
- Evidence: brief in the ticket, lines 88 to 93
- **Open.** Recommendation: Run the desktop checklist once the view exists.
- Reason: It needs the owner's desktop.

### OPTS-253: Research: one definition of the content language for both compilers

[Ticket](../planning/issues/tasks/OPTS-253-research-one-definition-of-the-language.md)

**Q1. Does the Python compiler stay a full second compiler, or later call the Rust one?**

- Options: (A) Full second compiler, checked by one shared conformance suite (recommended); (B) Python calls the Rust compiler; (C) Python checks only a subset
- Evidence: brief in the ticket, lines 59 to 65; cites `docs/src/adr/0061-anima-language.md:505-517`
- **Decision:** A full second compiler in Python, checked by one shared test suite.
- Reason: Two implementations check the specification.
- Confidence: medium. Would change it: They drift apart despite the suite.

**Q2. Does the owner give access to `src/vbl/` and `docs/vbl/` of the vehicle project?**

- Options: (A) Owner copies the two folders, or a summary, where this session can read them (recommended); (B) Research only question 3 and the existing summaries
- Evidence: brief in the ticket, lines 67 to 71
- **Open.** Recommendation: Copy the two folders, or a summary, after a licence and clean-room check.
- Reason: Only the owner has access.

**Q3. Must existing `.vbl` files keep working, or does the format break at a new edition?**

- Options: (A) Migration tool for existing files; (B) Break at the new edition, as the pack edition mechanism allows (recommended); (C) Hard break with a short note, no tool
- Evidence: brief in the ticket, lines 73 to 79; cites `docs/src/adr/0061-anima-language.md:358`
- **Decision:** Break at edition 2027; write a migration tool only if a real pack needs it.
- Reason: A clean language, and no known pack is affected.
- Confidence: medium. Would change it: Such a pack.

### OPTS-255: Anima specification, part 1: types and objects

[Ticket](../planning/issues/tasks/OPTS-255-anima-specification-part-1-types-and-objects.md)

**Q1. Lists begin at 1, or 0?**

- Options: (A) Keep 1 and test with authors (recommended); (B) Change to 0 now; (C) Allow both, chosen per list
- Evidence: brief in the ticket, lines 42 to 48; cites `docs/src/anima/01-types-and-objects.md:475`
- **Decision:** Lists begin at 1; test it with authors.
- Reason: It matches "door 1".
- Confidence: medium. Would change it: The author test.

**Q2. Unit list for weather and heating (open point O4, line 473).**

- Options: see the brief
- Evidence: brief in the ticket, lines 50 to 51
- **Decision:** Units for weather and heating come with their domain steps.
- Reason: Point O4 says so.
- Confidence: high.

**Q3. Which of the review's findings are adopted?**

- Options: (A) Adopt all findings as proposed; (B) Adopt the High findings, decide each by choice, defer the Medium (recommended); (C) Reject the findings with reasons
- Evidence: brief in the ticket, lines 53 to 58
- **Decision:** Adopt F-01 to F-05 as listed below; the Medium findings are decided later.
- Reason: The High findings block an implementation.
- Confidence: medium.

**F-01. Module names: lower case or capitals?**

- Options: lower case; capitals
- Evidence: `docs/dev/research/anima-spec-review-2026-12-31.md` F-01
- **Decision:** Lower case with `_`; change the examples and the grammar.
- Reason: The naming table in part 1 already says so.
- Confidence: medium.

**F-02. A module of the same name on an instance**

- Options: replaces; stands beside
- Evidence: `docs/dev/research/anima-spec-review-2026-12-31.md` F-02
- **Decision:** It replaces the one of the type. A232 applies only to two modules on the same thing.
- Reason: Part 2 line 158 and the ADR agree on it.
- Confidence: medium.

**F-03. Connections in variants, modules and instances**

- Options: add `connect` to the grammar; allow it only in a struct
- Evidence: `docs/dev/research/anima-spec-review-2026-12-31.md` F-03
- **Decision:** Add `connect` to the grammar of `variant`, `module` and `instance`.
- Reason: The text promises it.
- Confidence: medium.

**F-04. Enum cases**

- Options: capitals; lower case
- Evidence: `docs/dev/research/anima-spec-review-2026-12-31.md` F-04
- **Decision:** Capitals; correct the grammar in part 3.
- Reason: Part 1 and all examples use capitals.
- Confidence: high.

**F-05. `moves` in the grammar**

- Options: optional; mandatory
- Evidence: `docs/dev/research/anima-spec-review-2026-12-31.md` F-05
- **Decision:** Optional; merge the three productions for state fields into one.
- Reason: The text says that it may be left out, and its own example does so.
- Confidence: high.

### OPTS-256: Anima specification, part 2: instances

[Ticket](../planning/issues/tasks/OPTS-256-anima-specification-part-2-instances.md)

**Q1. Which further wraps are needed?**

- Options: see the brief
- Evidence: brief in the ticket, lines 42 to 44
- **Decision:** Further wraps wait for the first real vehicle.
- Reason: Point O3 says so.
- Confidence: high.

**Q2. A `place` on a slot that holds no part (for example `roof_unit at roof_front` while `roof_climate` is false) has no rule and no code (ticket line 29).**

- Options: (A) Make it an error with a new code (recommended); (B) Allow it and ignore it silently; (C) Allow it with a warning
- Evidence: brief in the ticket, lines 46 to 51
- **Decision:** It is an error with a new code.
- Reason: A silent no-op hides mistakes.
- Confidence: medium. Would change it: A valid case that it blocks.

### OPTS-257: Anima specification, part 3: world

[Ticket](../planning/issues/tasks/OPTS-257-anima-specification-part-3-world.md)

**Q1. The numbers of all limits (O1). Open until proof 1 measures them.**

- Options: see the brief
- Evidence: brief in the ticket, lines 42 to 44
- **Decision:** The limits wait for proof 1.
- Reason: They need measurements.
- Confidence: high.

**Q2. Larger changes between versions than `formerly` can express (O5): is a `migrate` block needed?**

- Options: see the brief
- Evidence: brief in the ticket, lines 46 to 48
- **Decision:** No `migrate` block until a pack needs it.
- Reason: The table says so.
- Confidence: high.

**Q3. Which packs need the player's agreement?**

- Options: (A) A pack declares the vehicle it belongs to in `pack.toml`; (B) The player agrees to every `world.spawn` and `traffic.control`, whatever the pack (recommended); (C) The player is only ever told
- Evidence: brief in the ticket, lines 50 to 58; cites `docs/src/anima/03-world.md:95`
- **Decision:** The player agrees to every `world.spawn` and `traffic.control`, whatever the pack. This changes decided point O3.
- Reason: "Belongs to one vehicle" is not defined anywhere (F-13).
- Confidence: medium. Would change it: The number of prompts annoys players.

### OPTS-258: Anima specification, part 4: time and rules

[Ticket](../planning/issues/tasks/OPTS-258-anima-specification-part-4-time-and-rules.md)

**Q1. Is three faults in a row the right number?**

- Options: see the brief
- Evidence: brief in the ticket, lines 42 to 44; cites `crates/opts-script-lang/src/vm/runtime.rs:184`; also cites `vm/fault.rs` (short or outdated path, not found as written)
- **Decision:** Three faults in a row, until proof 1.
- Reason: As implemented (`vm/fault.rs:6`).
- Confidence: medium. Would change it: Proof 1.

**Q2. Which media do connections need besides air, current and heat?**

- Options: (A) Leave fuel out of edition 2027; (B) Add fuel to the medium table now; (C) Decide when a vehicle needs fuel (recommended). Same pattern as O5 in part 1
- Evidence: brief in the ticket, lines 46 to 52
- **Decision:** Fuel is decided when a vehicle needs it.
- Reason: As with the other media.
- Confidence: medium.

**Q3. Conversations between two people (O5).**

- Options: see the brief
- Evidence: brief in the ticket, lines 54 to 56
- **Decision:** Keep the tendency (a sequence with questions) until proof 2.
- Reason: It is untested.
- Confidence: medium. Would change it: Proof 2.

### OPTS-260: Anima lexer

[Ticket](../planning/issues/tasks/OPTS-260-anima-lexer.md)

**Q1. Is `opts-anima` a new crate, or is the Anima front end part of `opts-script-lang`?**

- Options: (A) New crate `opts-anima` for the outward language, with `opts-script-lang` as the internal form (recommended); (B) Put the lexer and parser into `opts-script-lang`
- Evidence: brief in the ticket, lines 36 to 42; cites `docs/src/adr/0061-anima-language.md:514`
- **Decision:** A new crate `opts-anima`, layer L2, for the outward language; `opts-script-lang` is the internal form.
- Reason: ADR-0061 rejects extending `opts-script-lang` only. The boundary is written into the ADR first, and the crate gets a row in CONTRIBUTING.
- Confidence: medium.

### OPTS-264: Epic: vehicles and complex objects from pictures

[Ticket](../planning/issues/epics/OPTS-264-vehicles-and-complex-objects-from-pictures.md)

**Q1. Is the strategy (OPTS-272) accepted, and when?**

- Options: (A) Accept the strategy after OPTS-270 and OPTS-271 are written; (B) Accept only the first slice (one simple solo bus, outside, three pictures, no interior, no scripts; OPTS-272 Description); (C) Drop the epic now
- Evidence: brief in the ticket, lines 37 to 42
- **Decision:** The strategy is accepted only after OPTS-270 and OPTS-271 are written.
- Reason: The rights report decides whether pictures may be used.
- Confidence: medium.

**Q2. Is the priority right?**

- Options: see the brief
- Evidence: brief in the ticket, lines 44 to 48
- **Decision:** Priority stays low.
- Reason: Nothing can start yet.
- Confidence: medium.

### OPTS-265: Epic: references and facts for a rebuild

[Ticket](../planning/issues/epics/OPTS-265-references-and-facts-for-a-rebuild.md)

**Q1. What format is the reference sheet?**

- Options: (A) One structured file per vehicle (for example TOML) with value, unit, source, estimate flag and licence per picture; (B) A Markdown page per vehicle; (C) A database or JSON schema with tooling
- Evidence: brief in the ticket, lines 35 to 40
- **Decision:** One TOML file per vehicle: value, unit, source, estimate flag, and licence per picture.
- Reason: A check can read it.
- Confidence: medium.

**Q2. Which picture licences count as known?**

- Options: (A) Accept only licences the owner lists (for example CC BY, CC BY-SA, public domain); (B) Accept any licence with an author and a link; (C) Owner's own photos only
- Evidence: brief in the ticket, lines 42 to 51
- **Open.** Recommendation: Accept only licences on a list taken from OPTS-271.
- Reason: A licence question.

### OPTS-266: Epic: a modular system of vehicle parts

[Ticket](../planning/issues/epics/OPTS-266-a-modular-system-of-vehicle-parts.md)

**Q1. What does a part specification contain, and how are joints modelled?**

- Options: (A) Named joints with fixed frame transforms, and numeric ranges for moving pieces; (B) Geometry only, with a list of joint names; (C) Parametric formulas per part
- Evidence: brief in the ticket, lines 35 to 40
- **Decision:** Named joints with fixed frames, and number ranges for moving parts.
- Reason: Parts that do not fit can be detected.
- Confidence: medium.

**Q2. Which real bus is the first set for?**

- Options: (A) One public bus, chosen by the owner; (B) A fictional bus that only exercises the specification
- Evidence: brief in the ticket, lines 42 to 50; cites `docs/dev/research/blender-toolkit/205-novel-approaches.md`
- **Decision:** A fictional bus first, then a real one once OPTS-265 has a sheet.
- Reason: It needs no rights.
- Confidence: medium.

### OPTS-267: Epic: the rebuild loop from pictures

[Ticket](../planning/issues/epics/OPTS-267-the-rebuild-loop-from-pictures.md)

**Q1. How close must the measured points be?**

- Options: (A) Pixel distance at the picture's resolution; (B) Real-world distance on the vehicle, in metres, using the scale in the reference sheet (OPTS-265); (C) Both, with the stricter one binding
- Evidence: brief in the ticket, lines 35 to 40
- **Decision:** 5 cm on the vehicle.
- Reason: The brief's starting value; no measurement behind it.
- Confidence: low. Would change it: The first trial.

**Q2. When does the loop stop?**

- Options: (A) A fixed round limit; (B) Improvement below a threshold for N rounds; (C) Both (B, capped by A)
- Evidence: brief in the ticket, lines 42 to 47
- **Decision:** Stop after three rounds that each improve by less than 1 %, or after 20 rounds.
- Reason: The brief asks for both limits; the numbers are the decision agent's.
- Confidence: low. Would change it: The first trial.

**Q3. How does a person's manual number survive the loop?**

- Options: (A) Locked parameters that the loop never changes; (B) A log of overrides, with the loop allowed to propose changes; (C) The agent may overwrite after review
- Evidence: brief in the ticket, lines 49 to 58
- **Decision:** Hand-set parameters are locked.
- Reason: The Done-when asks for it.
- Confidence: medium.

### OPTS-268: Epic: from a rebuilt shape to a vehicle for the game

[Ticket](../planning/issues/epics/OPTS-268-from-a-rebuilt-shape-to-a-vehicle-for-the-game.md)

**Q1. Where does the triangle and texture budget come from?**

- Options: (A) Derive the budget from the frame target (60 fps high, 30 fps low; decision memo item 185, …; (B) Reuse an existing OPTS vehicle or scenery budget, if one exists (unverified); (C) No budget; only a regression check against the first exported vehicle
- Evidence: brief in the ticket, lines 35 to 40; cites `docs/dev/research/decision-memos-2026-12-27.md`
- **Decision:** The budget is derived from 60 and 30 fps and a measured scene.
- Reason: It rests on a decided target.
- Confidence: medium.

**Q2. Is full-size simulation data part of "for the game"?**

- Options: (A) Yes, required now; (B) Later, as its own epic; (C) Only the fields the drive test uses
- Evidence: brief in the ticket, lines 42 to 51
- **Decision:** First slice: only the fields the drive test uses; the rest follows option B.
- Reason: The drive test needs no more.
- Confidence: medium.

### OPTS-269: Epic: scripting rebuilt objects with Anima

[Ticket](../planning/issues/epics/OPTS-269-scripting-rebuilt-objects-with-anima.md)

**Q1. How does a script say where a part sits?**

- Options: (A) By joint or part name from the part specification of OPTS-266; (B) By numeric index in the part list; (C) By a path such as `body/door_left`
- Evidence: brief in the ticket, lines 34 to 45
- **Decision:** By joint or part name from OPTS-266.
- Reason: Names can be checked on both sides.
- Confidence: medium.

### OPTS-270: Research: findings of the earlier project and the state of the art

[Ticket](../planning/issues/tasks/OPTS-270-findings-of-the-earlier-project-and-the-state-of-the-art.md)

**Q1. How are the findings of the earlier project made available?**

- Options: (a) the owner supplies them; (b) start with the state of the art; (c) drop part 1
- Evidence: `docs/planning/issues/tasks/OPTS-270-findings-of-the-earlier-project-and-the-state-of.md` decision brief
- **Decision:** Option b: the state-of-the-art part starts now and part 1 stays open. Access to the earlier project remains an owner input.
- Reason: It makes progress without guessing.
- Confidence: medium. Would change it: The owner supplies the files.

### OPTS-271: Research: rights on pictures, designs and names

[Ticket](../planning/issues/tasks/OPTS-271-rights-on-pictures-designs-and-names.md)

**Q1. What may the project publish from pictures of real buses, and with real names or liveries?**

- Options: (A) Private use only until a legal review (recommended); (B) Publish packs without logos, liveries or names, with a recorded origin; (C) Publish freely with disclaimers
- Evidence: brief in the ticket, lines 40 to 45
- **Decision:** Private use only until the legal review.
- Reason: No publishing risk. What may be published stays open.
- Confidence: medium. Would change it: The review.

**Q2. Is a lawyer consulted before any publication?**

- Options: (A) Yes, before publishing (recommended); (B) No; rely on the research report
- Evidence: brief in the ticket, lines 47 to 52
- **Open.** Recommendation: Yes, before any publication.
- Reason: It costs money and concerns rights.

### OPTS-323: Anima performance: owner decisions D1 to D5

[Ticket](../planning/issues/tasks/OPTS-323-anima-performance-spec-decisions.md)

**D1. Must errors in types that no instance uses fail the pack load?**

- Options: (a) yes; (b) no
- Evidence: `docs/dev/research/opts-240-323-331-owner-briefs-2027-01-01.md` section 2.2
- **Decision:** Yes. Checking stays complete; generating code only when it is needed is allowed.
- Reason: ADR-0061 line 296: checked completely before anything runs.
- Confidence: high.

**D2. Is a budget fault reported at the block or at the instruction?**

- Options: (a) block; (b) instruction
- Evidence: `docs/dev/research/opts-240-323-331-owner-briefs-2027-01-01.md` section 2.3
- **Decision:** At the exact instruction. Charging per block is allowed if the runtime can recover that position.
- Reason: The specification says that the editor shows the place.
- Confidence: medium. Would change it: Recovering the position costs too much.

**D3. Is a `wake on` rule allowed?**

- Options: (a) only declared reads; (b) a `wake on` rule
- Evidence: `docs/dev/research/opts-240-323-331-owner-briefs-2027-01-01.md` section 2.4
- **Decision:** Only declared reads. Measure the share of idle ticks first.
- Reason: It needs no new syntax.
- Confidence: medium. Would change it: The measurement.

**D4. Does `pack.toml` carry a pinned budget per type?**

- Options: (a) no; (b) yes
- Evidence: `docs/dev/research/opts-240-323-331-owner-briefs-2027-01-01.md` section 2.5
- **Decision:** No, for now.
- Reason: No measured value exists.
- Confidence: medium. Would change it: Proof 1.

**D5. Which VM time per bus tick is too slow for native code?**

- Options: (a) a number now; (b) after a measurement
- Evidence: `docs/dev/research/opts-240-323-331-owner-briefs-2027-01-01.md` section 2.6
- **Decision:** No number until it is measured.
- Reason: A number now would be a guess.
- Confidence: medium. Would change it: The measurement.

## Consequences

- OPTS-257 Q3 changes the decided point O3 of the Anima specification, part 3.
- The answers for OPTS-255 to OPTS-258 and OPTS-323 still have to be written into the specification, in those tickets.
- New tickets are needed for: OPTS-203 OI-2. None was opened here.
- All other work that follows stays in the ticket named in each heading. This record changes no code.
