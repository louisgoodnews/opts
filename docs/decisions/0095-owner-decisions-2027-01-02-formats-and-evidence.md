# 0095: Owner decisions accepted in advance, 2027-01-02: evidence tags, formats and readers

- **Status:** Accepted
- **Date:** 2027-01-02
- **Decided by:** the decision agent, under the owner's advance authorisation of 2027-01-02
- **Scope:** 57 decisions in 31 tickets; 15 points stay open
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

### OPTS-098: Reconcile the evidence legend and the \"no mutation tests\" statements

[Ticket](../planning/issues/tasks/OPTS-098-evidence-legend-and-mutation-test-statements.md)

**R1. No record of T01 to T12, T204 or T205 exists. Keep the `[M]` claims or demote them?**

- Options: keep; demote to ❓; find the records first
- Evidence: `docs/dev/research/opts-098-legend-2027-01-01.md` section 4, item 1
- **Decision:** Demote each `[M]` claim without a record to ❓, and restore it when the record is found.
- Reason: The legend accepts `[M]` only with a test ID and the repository holds no record (`docs/src/formats/overview.md:15`).
- Confidence: medium. Would change it: The owner finds the Mutation Kit records.

**R2. `[M]` claims without a test ID in `tiles.md`**

- Options: add IDs; demote to ❓
- Evidence: `docs/dev/research/opts-098-legend-2027-01-01.md` section 4, item 2
- **Decision:** Demote Q-M01 to Q-M03 and lines 140, 142 and 153 to ❓ in the same way.
- Reason: An ID cannot be added without a record.
- Confidence: medium. Would change it: The records.

**R3. Page lines that say "no mutation tests"**

- Options: keep; reword
- Evidence: `docs/dev/research/opts-098-legend-2027-01-01.md` section 4, item 3
- **Decision:** Reword each line to say what that page tested.
- Reason: A general statement goes stale.
- Confidence: medium.

**R4. Claims that the mutation round is complete or that mesh space is "established conclusively"**

- Options: soften; keep with a record
- Evidence: `docs/dev/research/opts-098-legend-2027-01-01.md` section 4, item 4
- **Decision:** Soften them to what a record shows.
- Reason: No record exists. `coordinates.md` also lists world and tile space as an open blocker.
- Confidence: medium. Would change it: The records.

**R5. Two meanings of `[M]` and `[R]`**

- Options: relabel the architecture pages; redefine the tags
- Evidence: `docs/dev/research/opts-098-legend-2027-01-01.md` section 4, item 5
- **Decision:** `[M]` means a Mutation Kit test and `[R]` an item of the field report, nothing else. "Measured with our tools" and "observed in a run" become a new tag `[T]`, defined in the overview. The `[M]` in `org.md:21` ("observed in-game") becomes ❓ until the run is named.
- Reason: The formats and the overview already use the first meanings. The name `[T]` is the decision agent's choice.
- Confidence: medium. Would change it: The owner prefers another tag name.

**R6. `[S]` and `[C]` in the two `.osc` pages**

- Options: relabel; redefine
- Evidence: `docs/dev/research/opts-098-legend-2027-01-01.md` section 4, item 6
- **Decision:** Relabel to the overview meanings; a spec is cited by a link, not by `[S]`.
- Reason: One legend for all pages.
- Confidence: medium.

**R7. `✅`, `📈` and `[P]` are not in the legend**

- Options: add with a definition; limit the criterion to `formats`
- Evidence: `docs/dev/research/opts-098-legend-2027-01-01.md` section 4, item 7
- **Decision:** Add them with the definitions that the three pages give: read or measured, estimate, proposal.
- Reason: The acceptance item covers the architecture pages too.
- Confidence: medium.

**R8. Nine or eleven tags?**

- Options: update the count; leave it
- Evidence: `docs/dev/research/opts-098-legend-2027-01-01.md` section 4, item 8
- **Decision:** Update `strategy.md` and the ticket to the real number, including the tags added by R5 and R7.
- Reason: The text is out of date.
- Confidence: high.

**R9. 🌐 as a section icon**

- Options: change the icon; keep the note
- Evidence: `docs/dev/research/opts-098-legend-2027-01-01.md` section 4, item 9
- **Decision:** Keep the icon and the legend note.
- Reason: The overview explains it.
- Confidence: high.

**R10. Renumbering of Q-M08**

- Options: confirm Q-M11; another ID
- Evidence: `docs/dev/research/opts-098-legend-2027-01-01.md` section 4, item 10
- **Decision:** Confirm Q-M11.
- Reason: It is already used in `tiles.md:277`.
- Confidence: high.

### OPTS-099: Settle the base folder of `[mesh]` in model.cfg

[Ticket](../planning/issues/tasks/OPTS-099-model-cfg-mesh-base-rule.md)

**Q1. Is the count-based rule enough, or run the in-game check (Q-R01)?**

- Options: (A) Accept the count-based rule as [C] and leave the in-game check open, with the remaining 1.2 % named; (B) Run the in-game mutation (move one `.o3d`, observe)
- Evidence: brief in the ticket, lines 67 to 77; cites `docs/dev/research/iss099-mesh-base-2026-11-29.md`
- **Decision:** Accept the count-based rule as `[C]`; the in-game tie check stays open.
- Reason: It resolves 98.8 % of 352,723 references, and ties are rare.
- Confidence: medium. Would change it: A tie case in practice.

**Q2. The doc comment of `model_mesh_dir` must state the rule (ticket Next 4).**

- Options: (A) update the doc comment to the verdict; (B) leave the comment and note the spec as the source
- Evidence: brief in the ticket, lines 79 to 83; cites `crates/opts-mesh-dir/src/lib.rs`
- **Decision:** The doc comment states the rule.
- Reason: Spec and code then agree.
- Confidence: high.

**Q3. The 1.2 % that resolve under neither base.**

- Options: (A) record them as dangling for OMSI too (no rule found); (B) look for a third base
- Evidence: brief in the ticket, lines 85 to 89
- **Decision:** Record the 1.2 % as dangling, with the count; whether OMSI finds them is ❓.
- Reason: No third base was found.
- Confidence: medium. Would change it: A base that resolves them.

### OPTS-100: Settle the texture fallback chain against the spec and the code

[Ticket](../planning/issues/tasks/OPTS-100-texture-fallback-chain.md)

**Q1. Is the broad fallback chain OMSI's rule, or a deviation?**

- Options: (A) Keep the broad chain as a documented OPTS deviation, until a game test runs; (B) Narrow `find_texture` to `dds` and `bmp`; (C) Run the game test first (Q3), then choose (a) or (b)
- Evidence: brief in the ticket, lines 68 to 79; cites `crates/opts-bevy/src/model/texture_load.rs:85-99`, `docs/src/formats/textures.md:52-55`
- **Decision:** The game test decides; until then the broad chain stays, labelled as an OPTS deviation.
- Reason: Narrowing it without evidence could remove textures.
- Confidence: medium. Would change it: The result of Q3.

**Q2. Apply the same rule to the two other readers?**

- Options: (A) align both with the rule Q1 decides; (B) record why they differ
- Evidence: brief in the ticket, lines 81 to 83; cites `crates/opts-world-load/src/road_surf_load.rs`, `crates/opts-catalogue/src/extract/refs.rs`
- **Decision:** Both readers follow the rule that Q1 settles.
- Reason: One rule for all readers.
- Confidence: medium. Would change it: A documented reason to differ.

**Q3. Runtime test: does OMSI try `.tga`, `.png` or `.jpg` before it logs a miss?**

- Options: see the brief
- Evidence: brief in the ticket, lines 85 to 87
- **Open.** Recommendation: Run the test with OPTS's own fixtures.
- Reason: It needs a game run.

**Q4. Where is the test ID recorded?**

- Options: see the brief
- Evidence: brief in the ticket, lines 89 to 93
- **Decision:** The result and its ID go into `textures.md`.
- Reason: The Done-when asks for it.
- Confidence: high.

### OPTS-101: Explain the dangling bump-map and scenery texture references

[Ticket](../planning/issues/tasks/OPTS-101-dangling-bump-map-and-scenery-texture-references.md)

**Q1. What do the 6,067 dangling bump-map names mean for OMSI?**

- Options: (A) Record them as dangling for OMSI too, with the count and the scan; (B) Find a fallback rule (cross-vehicle copy) and add it; (C) Run the runtime fixture (Q-R02 and Q-R02b) first
- Evidence: brief in the ticket, lines 73 to 82; cites `docs/dev/research/iss101-bumpmap-2026-11-29.md`
- **Decision:** Record the 6,067 names as dangling, with count and scan; OMSI's behaviour stays ❓.
- Reason: The files do not exist, and no run shows what OMSI does.
- Confidence: medium. Would change it: A game run.

**Q2. Which scenery `[matl]` count is correct: 2,863 or 5,274?**

- Options: (A) cite 2,863 with the scan, and mark report 04's figure as a discrepancy (Q-R09c); (B) re-run report 04
- Evidence: brief in the ticket, lines 84 to 88
- **Decision:** Cite 2,863 with its scan and mark 5,274 as a discrepancy.
- Reason: Only the recount is reproducible.
- Confidence: medium. Would change it: A scan that reproduces 5,274.

**Q3. Does OMSI skip a missing name, or fail the object?**

- Options: see the brief
- Evidence: brief in the ticket, lines 90 to 94
- **Open.** Recommendation: Test a missing name with a fixture.
- Reason: It needs a game run.

### OPTS-102: Trace the readers of .prt, .hole, .dsc and .mp3

[Ticket](../planning/issues/tasks/OPTS-102-prt-hole-dsc-mp3-reader-trace.md)

**Q1. Do OPTS or OMSI open `.prt` and `.hole` at all?**

- Options: (A) Record "no OPTS reader" and mark OMSI's use ❓, with no runtime test; (B) Run a live log of opened paths
- Evidence: brief in the ticket, lines 77 to 87; cites `crates/opts-world-load/src/tile_ground/terrain.rs:35`, `crates/opts-bevy/src/loader.rs:47`
- **Decision:** Record "no OPTS reader"; OMSI's use is ❓; no runtime test.
- Reason: Nothing shows that rendering needs them.
- Confidence: medium. Would change it: A rendering fault that traces to them.

**Q2. Does any `.dsc` reader cover global and vehicle files?**

- Options: (A) complete the config-name count (cheap, docs-only), then decide; (B) decide now that map and vehicle `.dsc` are out of scope
- Evidence: brief in the ticket, lines 89 to 93; cites `crates/opts-omsi-weather/src/folder.rs:155-171`, `crates/opts-omsi-map/src/formats/chrono/entry/scan.rs:67-68`
- **Decision:** Finish the count of config names, then decide.
- Reason: It is cheap and docs-only.
- Confidence: medium. Would change it: The count.

**Q3. `.mp3`: keep in the spec, or remove?**

- Options: (A) record "not read, no config uses it" and drop `.mp3` from the sound spec; (B) keep it as ❓
- Evidence: brief in the ticket, lines 95 to 101; cites `crates/opts-game/src/audio_content.rs:21-25`
- **Decision:** Record "not read, no config uses it" and drop `.mp3` from the sound spec; note the 18 files.
- Reason: No scanned config names one.
- Confidence: medium. Would change it: A config that does.

### OPTS-103: Correct the parser metadata of the format specs

[Ticket](../planning/issues/tasks/OPTS-103-spec-metadata-opts-core-drift.md)

**Q1. The `[terrainmapping]` keyword and the status of `texture-cfg.md`.**

- Options: (A) keep 🟡 and state in the page that `[terrainmapping]` is out of scope; (B) add a reader for it (code, with the build rule)
- Evidence: brief in the ticket, lines 82 to 86; cites `crates/opts-bevy/src/texture/cfg_flags.rs:29-31`
- **Decision:** The page stays 🟡 and says that `[terrainmapping]` is out of scope.
- Reason: No reader exists and no known milestone needs one.
- Confidence: medium. Would change it: A milestone that needs it.

**Q2. `text/environment.md` names `.dsc` under `opts_omsi_weather` with no reader for map `.dsc` files.**

- Options: (A) narrow the row to "weather and chrono `.dsc` only"; (B) keep it
- Evidence: brief in the ticket, lines 88 to 90; also cites `text/environment.md` (short or outdated path, not found as written)
- **Decision:** Narrow the row to weather and chrono `.dsc`.
- Reason: Those are the only readers.
- Confidence: high.

**Q3. Left from the recheck: `inventory.md:86` shows ✅ for `.rra`, and mismatches 3 and 6 to 11 are not in scope.**

- Options: see the brief
- Evidence: brief in the ticket, lines 92 to 96
- **Decision:** Fix `inventory.md:86` under this ticket; mismatches 3 and 6 to 11 get a ticket.
- Reason: One line here, and the rest is separate work.
- Confidence: medium.

### OPTS-104: Decide the status of the spec-only file types (.rdy, .rra, .ocu, .amf, .oop, .olf)

[Ticket](../planning/issues/tasks/OPTS-104-spec-only-file-types-decision.md)

**Q1. The `.rdy` decision (keep the cache or not): already decided.**

- Options: see the brief
- Evidence: brief in the ticket, lines 67 to 69
- **Decision:** Keep the `.rdy` cache.
- Reason: Owner decision of 2026-12-21.
- Confidence: high.

**Q2. Do `.oop` and `.olf` need a game consumer?**

- Options: (A) keep them as tooling readers, documented as "not used by the game"; (B) remove the readers and keep the spec as "not used"
- Evidence: brief in the ticket, lines 71 to 75; cites `docs/dev/research/iss104-2026-12-24.md`
- **Decision:** `.oop` and `.olf` stay tooling readers, documented as not used by the game.
- Reason: They exist and are tested.
- Confidence: medium. Would change it: A game consumer.

**Q3. Close OPTS-104?**

- Options: see the brief
- Evidence: brief in the ticket, lines 77 to 81; cites `docs/src/formats/inventory.md:86`
- **Decision:** Close only after the `.rra` mark in the inventory is fixed (OPTS-103 Q3).
- Reason: One acceptance item is still open.
- Confidence: high.

### OPTS-105: Re-count the map tiles that exist and fix the spec figure

[Ticket](../planning/issues/tasks/OPTS-105-map-tile-existence-recount.md)

**Q1. Does OMSI require any of the 2,064 listed tiles that are missing from their map folders?**

- Options: (A) Keep the question open in `global-cfg.md` Q-G04 and test it in the game; (B) Close Q-G04 as "presence figure only; requirement not determined", and move the requirement to a separate item; (C) Drop Q-G04
- Evidence: brief in the ticket, lines 76 to 84; cites `docs/src/formats/map/global-cfg.md:202`
- **Decision:** Close Q-G04 as "presence figure only; requirement not determined"; the requirement becomes its own item.
- Reason: Files cannot answer it.
- Confidence: medium. Would change it: A game test.

**Q2. Who closes the remaining two checkboxes: a new report for Q-R05, and a second independent run of the committed command?**

- Options: (A) Agent writes a short report closing Q-R05 and a reviewer re-runs `scripts/install_counts.py`; (B) Accept the report 01 section as the closure of Q-R05 and drop the "new report" requirement
- Evidence: brief in the ticket, lines 86 to 92; cites `scripts/install_counts.py`
- **Decision:** An agent repeats the committed command; the result goes into report 01's section, not a new report.
- Reason: A new file adds little.
- Confidence: medium.

### OPTS-107: Reconcile the install counts used by the specs

[Ticket](../planning/issues/tasks/OPTS-107-inventory-count-reconciliation.md)

**Q1. Keep the unexplained counts as "❓", or spend time on them?**

- Options: (A) Keep them as "❓" with the date and the scan command; (B) Run a per-extension diff against the census for each of the 18 values; (C) Pick one source for all and delete the rest
- Evidence: brief in the ticket, lines 80 to 90; cites `docs/src/formats/inventory.md`, `scripts/install_counts.py`
- **Decision:** Unexplained counts stay ❓ with date and command; only `.rdy` and `.surf` are pursued.
- Reason: OPTS-110 needs the `.rdy` count.
- Confidence: medium.

**Q2. For `.surf` and `.rpc`, which source is right for the install date?**

- Options: (A) Accept the census (2026-11-27) as the reference for both, mark the difference "❓"; (B) Check the `.surf` definition in `misc-types.md` (count of references or of files)
- Evidence: brief in the ticket, lines 92 to 99
- **Decision:** Check the `.surf` definition first; until then the census value counts.
- Reason: The two figures may count different things.
- Confidence: medium. Would change it: The definition.

**Q3. Close report 02, mismatch 9, in a new report?**

- Options: (A) Write the new report closing mismatch 9 (agent work); (B) Close it by a note in report 02 and drop the new-report requirement
- Evidence: brief in the ticket, lines 101 to 106
- **Decision:** An agent writes the report that closes mismatch 9.
- Reason: Report 02 is frozen.
- Confidence: medium.

### OPTS-108: Build the knowledge hub validation check and make the counts re-runnable

[Ticket](../planning/issues/tasks/OPTS-108-knowledge-hub-validation-check.md)

**Q1. Quoted broken links inside the audit report: exempt them, or rewrite the quotes?**

- Options: (A) Exempt quotations inside the audit reports, with a marker line; (B) Rewrite the quoted text to show the corrected target, with a note "was"; (C) Keep the findings and let them fail
- Evidence: brief in the ticket, lines 120 to 130; cites `docs/knowledge/reports/03-terminology-audit.md`, `scripts/knowledge_check.py`
- **Decision:** Exempt marked quotations, only in `docs/knowledge/reports/03-*`.
- Reason: An audit quote should not be repaired.
- Confidence: medium.

**Q2. Run the committed scanner on the install to reproduce the report 04 `[map]` row?**

- Options: (A) Owner runs the check command on the install and records the count; (B) Agent commits the scanner from report 04 and the owner runs it later
- Evidence: brief in the ticket, lines 132 to 137
- **Decision:** An agent commits the scanner; the owner runs it later.
- Reason: It makes the count reproducible.
- Confidence: medium.

**Q3. Date the 32 remaining `fresh` findings?**

- Options: (A) Agent compares each with its spec and code and sets the date; (B) Mark the upstream Bevy entries as "external; not checked" and exempt them
- Evidence: brief in the ticket, lines 139 to 146
- **Decision:** The 16 `omsi-files` entries are compared and dated; the 7 upstream entries take option B of the brief.
- Reason: The first group must be right.
- Confidence: medium.

### OPTS-110: Reader for `.rdy` files

[Ticket](../planning/issues/tasks/OPTS-110-reader-rdy.md)

**Q1. Sign off the `.rdy` spec page so it leaves the 🟡 draft state?**

- Options: (A) Owner reads the spec page after the review fixes are in, and marks it final; (B) Owner accepts the draft as it is
- Evidence: brief in the ticket, lines 81 to 88
- **Open.** Recommendation: Sign off after the review fixes.
- Reason: A human sign-off.

**Q2. The file count: 8,198 `.rdy` files here, 5,590 in the 2026-11-27 inventory. Which number goes in the spec?**

- Options: (A) Use the census count with its date and mark the inventory figure as superseded; (B) Explain the gap first (scope or another install)
- Evidence: brief in the ticket, lines 90 to 97
- **Decision:** The spec carries 8,198 with its date; 5,590 is marked as superseded.
- Reason: The census is the later count.
- Confidence: medium. Would change it: The explanation in OPTS-107.

**Q3. Accept the one failing file (`UnsupportedVersion(6)`) as a listed exception?**

- Options: (A) Keep it listed as unsupported in the spec; (B) Add support for version 6 in the `.o3d` reader
- Evidence: brief in the ticket, lines 99 to 104
- **Decision:** The version 6 file stays listed as unsupported.
- Reason: No consumer needs it.
- Confidence: high.

### OPTS-111: Reader for `.rra` files

[Ticket](../planning/issues/tasks/OPTS-111-reader-rra.md)

**Q1. Sign off the `.rra` spec page (review verdict: "ready for the human review").**

- Options: (A) Owner signs off now; (B) Owner signs off after the other format tickets, to keep one review round
- Evidence: brief in the ticket, lines 69 to 74
- **Open.** Recommendation: Sign off now.
- Reason: A human sign-off.

**Q2. The four OLE2 files: listed as unsupported, or add an OLE2 reader?**

- Options: (A) Keep them listed as unsupported; (B) Write an OLE2 reader
- Evidence: brief in the ticket, lines 76 to 83
- **Decision:** The four OLE2 files stay listed as unsupported.
- Reason: No crate consumes this reader.
- Confidence: high.

### OPTS-112: Reader for `.ocu` files

[Ticket](../planning/issues/tasks/OPTS-112-reader-ocu.md)

**Q1. Must the review fixes land before the owner signs off the spec?**

- Options: (A) Agent applies the fixes first (crate-graph node), then the owner signs off; (B) Owner signs off now; the crate-graph fix is a separate change
- Evidence: brief in the ticket, lines 66 to 71
- **Decision:** The review fixes land first. The sign-off itself stays with the owner.
- Reason: The graph node is wrong today.
- Confidence: medium.

**Q2. The crate-graph row: is a consumer needed before the checkbox is ticked?**

- Options: (A) Tick it as N/A, with the graph's own 0-difference result as evidence; (B) Leave it open until a consumer exists
- Evidence: brief in the ticket, lines 73 to 80
- **Decision:** Tick the row as not applicable, citing the graph check.
- Reason: No consumer exists yet.
- Confidence: medium.

### OPTS-113: Reader for `.amf` files

[Ticket](../planning/issues/tasks/OPTS-113-reader-amf.md)

**Q1. Which rule wins for the `[feedback]` block: the spec's "free text" or the reader's stricter check?**

- Options: (A) Change the reader to accept the spec's free text; (B) Change the spec to state the reader's stricter rule, after a check that the 43 installed files all pass it
- Evidence: brief in the ticket, lines 68 to 73
- **Decision:** The spec states the reader's stricter rule, after confirming that all 43 files pass it.
- Reason: The reader is what was tested.
- Confidence: medium. Would change it: A file that fails.

**Q2. Sign off the spec page after the fix.**

- Options: (A) Owner signs off once Q1 is done
- Evidence: brief in the ticket, lines 75 to 79
- **Open.** Recommendation: Sign off after Q1.
- Reason: A human sign-off.

### OPTS-114: Reader for `.oop` files

[Ticket](../planning/issues/tasks/OPTS-114-reader-oop.md)

**Q1. Bare keywords: should the reader turn them into boolean flags, or should the spec say they are empty values?**

- Options: (A) Change the reader: a bare keyword becomes `true`; (B) Change the spec to say bare keywords are kept as empty values, and list the meaning as ❓
- Evidence: brief in the ticket, lines 68 to 73
- **Decision:** The spec says that bare keywords are kept as empty values; their meaning is ❓.
- Reason: No evidence shows what the game does with them.
- Confidence: medium. Would change it: A consumer that needs a flag.

**Q2. Sign off the spec page after Q1.**

- Options: see the brief
- Evidence: brief in the ticket, lines 75 to 78
- **Open.** Recommendation: Sign off after Q1.
- Reason: A human sign-off.

### OPTS-115: Reader for `.olf` files

[Ticket](../planning/issues/tasks/OPTS-115-reader-olf.md)

**Q1. Record the four review gaps in the spec, or fix them?**

- Options: (A) Record each gap as an open point in the spec (❓), no code change; (B) Close the gaps in the reader and tests
- Evidence: brief in the ticket, lines 69 to 74
- **Decision:** Record the four gaps as ❓ in the spec; no code change.
- Reason: They are open points, not faults of the reader.
- Confidence: medium.

**Q2. The 2 files without a language-code header: listed as exceptions?**

- Options: (A) Keep them listed (as in Done-when line 52)
- Evidence: brief in the ticket, lines 76 to 80
- **Decision:** The two files stay listed as exceptions.
- Reason: As the Done-when has it.
- Confidence: high.

### OPTS-116: Reader for `.html` files

[Ticket](../planning/issues/tasks/OPTS-116-reader-html.md)

**Q1. Why was the hook skipped for commit `bd5ffc6e` (and `fc32c573`, the spec commit)?**

- Options: (A) Owner adds one line with the reason to OPTS-116 (and the commit body is left as it is); (B) Rewrite the commit message; (C) Revert or redo the commit
- Evidence: brief in the ticket, lines 74 to 82
- **Open.** Recommendation: Add one line with the reason to the ticket; do not rewrite history.
- Reason: Only the owner knows why the hook was skipped.

**Q2. Sign off the spec page, and accept the partial coverage (1,314 of 1,318 parse).**

- Options: (A) Accept; list the 4 failing files with their reasons, as the ticket already does; (B) Fix the 2 `Malformed` cases in the reader
- Evidence: brief in the ticket, lines 84 to 89
- **Decision:** Accept 1,314 of 1,318 and list the four files. The sign-off stays with the owner.
- Reason: No consumer needs them.
- Confidence: medium.

### OPTS-117: Reader for `.kyb` files

[Ticket](../planning/issues/tasks/OPTS-117-reader-kyb.md)

**Q1. Confirm the 2026-12-26 decision on the "DirectInput" comment, and approve its follow-up wording fix.**

- Options: (A) Confirm: keep the comment; fix the `.kyb` crate's top-level wording from "DirectInput scan codes" to "probably DirectInput scan …; (B) Reopen: replace the comment with "classic PC scan code"; (C) Mark the code as unknown
- Evidence: brief in the ticket, lines 68 to 74; cites `crates/opts-omsi-kyb/src/lib.rs`, `crates/opts-omsi-kyb/src/lib.rs:7-9`
- **Decision:** Keep the comment; the crate text becomes "probably DirectInput scan codes, open as Q-03".
- Reason: The decision of 2026-12-26 and its evidence.
- Confidence: high.

**Q2. Sign off the spec page once the follow-up is done.**

- Options: see the brief
- Evidence: brief in the ticket, lines 76 to 79
- **Open.** Recommendation: Sign off after the wording fix.
- Reason: A human sign-off.

### OPTS-118: Reader for `.off` files

[Ticket](../planning/issues/tasks/OPTS-118-reader-off.md)

**Q1. Sign off the `.off` spec page after the 2026-12-25 fixes?**

- Options: (A) Owner signs off; (B) Agent re-runs the review against the current spec first
- Evidence: brief in the ticket, lines 77 to 84
- **Decision:** An agent repeats the review first. The sign-off stays with the owner.
- Reason: The recorded verdict still says "needs fixes first".
- Confidence: medium.

### OPTS-119: Reader for `.xsli` files

[Ticket](../planning/issues/tasks/OPTS-119-reader-xsli.md)

**Q1. Is a `thiserror` dependency acceptable for the XML reader, or should the reader drop it?**

- Options: (A) Keep the dependency; correct the spec's "no dependency" line; (B) Drop `thiserror`; write the error type by hand
- Evidence: brief in the ticket, lines 77 to 82
- **Decision:** Keep `thiserror` and correct the spec line.
- Reason: The workspace already uses it (CONTRIBUTING crate table).
- Confidence: high.

**Q2. Sign off the spec page after Q1.**

- Options: see the brief
- Evidence: brief in the ticket, lines 84 to 87
- **Open.** Recommendation: Sign off after the correction.
- Reason: A human sign-off.

### OPTS-120: Reader for `.itx` files

[Ticket](../planning/issues/tasks/OPTS-120-reader-itx.md)

**Q1. Apply the three spec corrections before the owner signs off?**

- Options: (A) Agent applies the three corrections to the spec (the reader is not changed), then owner signs off; (B) Owner signs off now and the corrections follow
- Evidence: brief in the ticket, lines 67 to 72
- **Decision:** An agent applies the three corrections first. The sign-off stays with the owner.
- Reason: The spec is wrong on one error rule.
- Confidence: high.

**Q2. Crate-graph `placeholder` note for `opts-omsi-itx`.**

- Options: see the brief
- Evidence: brief in the ticket, lines 74 to 79
- **Decision:** The `placeholder` note stays.
- Reason: The brief finds nothing to decide.
- Confidence: high.

### OPTS-121: Reader for `.ipr` files

[Ticket](../planning/issues/tasks/OPTS-121-reader-ipr.md)

**Q1. Sign off the `.ipr` spec page.**

- Options: (A) Owner signs off
- Evidence: brief in the ticket, lines 68 to 73
- **Open.** Recommendation: Sign off; two of ten files being empty is a recorded fact.
- Reason: A human sign-off.

### OPTS-122: Reader for `.kennz` files

[Ticket](../planning/issues/tasks/OPTS-122-reader-kennz.md)

**Q1. Is the remaining review item (a NUL byte at the start of a line) fixed?**

- Options: (A) Agent checks and applies the NUL wording, if it is still missing
- Evidence: brief in the ticket, lines 69 to 75
- **Decision:** An agent adds the NUL wording if it is still missing.
- Reason: The spec is silent on one error case.
- Confidence: medium.

**Q2. Sign off the spec page.**

- Options: see the brief
- Evidence: brief in the ticket, lines 77 to 80
- **Open.** Recommendation: Sign off after Q1.
- Reason: A human sign-off.

### OPTS-123: Reader for `.sichtbar` files

[Ticket](../planning/issues/tasks/OPTS-123-reader-sichtbar.md)

**Q1. Sign off the spec page, with the block-shape rule from the review.**

- Options: (A) Agent confirms the block-shape wording, then the owner signs off
- Evidence: brief in the ticket, lines 69 to 75
- **Open.** Recommendation: Confirm the block-shape wording, then sign off.
- Reason: A human sign-off.

### OPTS-124: Reader for `.dat` files

[Ticket](../planning/issues/tasks/OPTS-124-reader-dat.md)

**Q1. The decimal counts of the remaining rows: state them, or keep "not recorded"?**

- Options: (A) Keep "not recorded" and correct the column-count sentence; (B) The owner provides the counts by a run of the reader on `helper/stars.dat` and the agent records only the counts (not the content)
- Evidence: brief in the ticket, lines 71 to 78; also cites `helper/stars.dat` (short or outdated path, not found as written)
- **Decision:** Keep "not recorded" and correct the column-count sentence.
- Reason: Honest, and no consumer needs more.
- Confidence: medium. Would change it: The owner wants a full spec.

**Q2. Sign off the spec page.**

- Options: see the brief
- Evidence: brief in the ticket, lines 80 to 83
- **Open.** Recommendation: Sign off after the correction.
- Reason: A human sign-off.

### OPTS-299: [matl_alpha] 0 must ignore texture alpha (F-GEOM-PARTIAL, F-RENDER-EMPTY)

[Ticket](../planning/issues/bugs/OPTS-299-matl-alpha-0-must-ignore-texture-alpha-f-geom-partial-f-render-empty.md)

**Q1. Is the `[matl_alpha] 0` change (commit `9a57c94e`) accepted before the corpus check runs?**

- Options: (A) Close on code review and the unit tests; (B) Owner runs the corpus check on the affected objects, then the two findings are re-triaged; (C) Revert `9a57c94e` until the corpus check passes
- Evidence: brief in the ticket, lines 39 to 55; cites `crates/opts-benchmark/src/scenery/verdict/rules.rs:23-30`
- **Decision:** The corpus check comes before acceptance and before the next merge in this area.
- Reason: The change reached master unchecked.
- Confidence: medium.

### OPTS-300: F-TEXT-NOT-SHOWN (408): text textures fed by named string variables

[Ticket](../planning/issues/bugs/OPTS-300-f-text-not-shown-408-text-textures-fed-by-named-string-variables.md)

**Q1. Which cause applies to each of the 408 objects: missing font bitmap, asset defect, or code?**

- Options: (A) Owner runs the benchmark on the installed game data and records the cause per object; (B) Static pre-check first, then A. Read each `.sco` for a `[stringvarnamelist]` and for the named string variable, and count the …; (C) Change code now on the investigation note
- Evidence: brief in the ticket, lines 52 to 63; cites `docs/src/meta/scenery-benchmark-triage-2026-10-12.md`, `crates/opts-benchmark/src/scenery/diag.rs`, `crates/opts-benchmark/src/scenery/verdict/rules.rs`
- **Decision:** Static check first, then a look at the rest.
- Reason: It sorts out missing name lists cheaply.
- Confidence: medium.

**Q2. Should the fix for code defects (if any) land under this ticket or a new one?**

- Options: (A) Under this ticket (the ticket's Done-when item 2 already asks for a test per code fix); (B) One ticket per distinct cause, opened after Q1
- Evidence: brief in the ticket, lines 65 to 72
- **Decision:** Under this ticket until there is more than one code cause.
- Reason: The Done-when already asks for tests.
- Confidence: medium.

### OPTS-301: F-GEOM-OUTSIDE and F-XFORM-SCALE (104): harness false verdicts

[Ticket](../planning/issues/bugs/OPTS-301-f-geom-outside-and-f-xform-scale-104-harness-false-verdicts.md)

**Q1. How should the harness treat thin silhouettes and glass, where it gives false F-GEOM-OUTSIDE and F-XFORM-SCALE verdicts?**

- Options: (A) Per-category thresholds; (B) A verdict of "unknown" for thin silhouettes and glass, with a reason; (C) A per-object override list with a reason for each
- Evidence: brief in the ticket, lines 37 to 50; cites `crates/opts-benchmark/src/scenery/verdict/rules.rs:15-30`, `crates/opts-benchmark/src/scenery/verdict/thresholds.rs`, `crates/opts-benchmark/tests/seeded_faults.rs`
- **Decision:** "Unknown" with a reason for thin shapes and glass, plus a seeded fault that must still fail.
- Reason: It removes false verdicts without hiding the defect test.
- Confidence: medium. Would change it: The category grows too wide.

### OPTS-302: F-MESH-PROTECTED (1,644): keyed meshes without twin that the decoder rejects

[Ticket](../planning/issues/tasks/OPTS-302-f-mesh-protected-1-644-keyed-meshes-without-twin-that-the-decoder-reje.md)

**Q1. Re-triage the 1,644 `F-MESH-PROTECTED` findings with the exact decoder, or accept them as the known research limit?**

- Options: see the brief
- Evidence: brief in the ticket, lines 31 to 46; cites `docs/src/meta/scenery-benchmark-triage-2026-10-12.md:33,60`, `docs/src/architecture/scenery-benchmark.md:170`, `docs/src/architecture/scenery-benchmark.md:189`
- **Open.** Recommendation: Repeat the triage once with the present decoder and record the counts.
- Reason: It works on keyed meshes, and Q-008 stops that analysis until the owner decides (OPTS-347).

### OPTS-303: F-MESH-MISSING (343): .o3d absent from the installation; optional repair by name

[Ticket](../planning/issues/tasks/OPTS-303-f-mesh-missing-343-o3d-absent-from-the-installation-optional-repair-by.md)

**Q1. Should the loader repair a missing `.o3d` mesh by file name, as it already does for textures?**

- Options: see the brief
- Evidence: brief in the ticket, lines 31 to 44; cites `docs/src/meta/scenery-benchmark-triage-2026-10-12.md:62`
- **Decision:** No repair by name.
- Reason: OMSI would not do it, and a file of the same name can be another object.
- Confidence: medium. Would change it: The owner wants an option that is off by default.

### OPTS-347: The decision on keyed (protected) o3d files is not recorded: question Q-008 says analysis stops, the addenda continue it

[Ticket](../planning/issues/tasks/OPTS-347-the-decision-on-keyed-protected-o3d-files-is-not.md)

**Q1. What is the policy for keyed (protected) `.o3d` files?**

- Options: display only; stop all analysis; other
- Evidence: `docs/src/formats/binary/o3d.md` Q-008 and `docs/src/editor/README.md` section 6
- **Open.** Recommendation: Show them read-only as today; never write, export or convert them; no further analysis.
- Reason: It concerns the protection that authors chose and the clean-room policy. The owner should state it.

## Consequences

- The `[M]` tags are changed in OPTS-098, not by this record.
- The sign-off of each reader specification stays with the owner.
- New tickets are needed for: OPTS-103 Q3, OPTS-105 Q1. None was opened here.
- All other work that follows stays in the ticket named in each heading. This record changes no code.
