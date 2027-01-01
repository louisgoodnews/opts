# Project report 2027-01, part 7: open themes B (2 of 2)

Themes: scripting language and Anima (including the built-in editor), the Blender toolkit and content from pictures, docs, legal and clean room.
Part 6 ([06-themes-ui-controls-tooling.md](06-themes-ui-controls-tooling.md)) covers UI and accessibility, controls and input, and tooling and gates.

**As of:** `origin/master` at `df9593de` (2027-01-01). "Open" means a status other than `done` or `dropped`. Statuses are quoted as the tickets state them. Commit hashes were checked against `origin/master`.

Not in these two parts: performance tickets (ISS-157 to ISS-179, ISS-236 to ISS-242, ISS-314 to ISS-317, ISS-329), crate-split epics (ISS-064 to ISS-068, ISS-084, ISS-085, ISS-090, ISS-092, ISS-126, ISS-127, ISS-281), and the format-reader tickets (ISS-110 to ISS-124). They belong to other themes.

## Summary

| Theme | State | Open tickets (this part) | What blocks it |
| :--- | :--- | ---: | :--- |
| Scripting language (OPTS) and built-in editor | partly working | 7 | Editor view and run path are open; the engine boundary is not built |
| Anima (content language) | partly working (spec) / blocked (compiler) | 16 | The specification has open rules and no compiler yet; five owner decisions on performance |
| Blender toolkit and content from pictures | blocked | 14 | No Blender binary on this machine; owner values (Node floor, timeouts, budgets); rights research |
| Docs (spec and knowledge hub) | partly working | 11 | Owner answers on count and rule questions; status drift between tickets and files |
| Legal and clean room | blocked (for picture-based rebuilds) | 5 | Rights research not started; owner legal review; voice-file licence |

---

## 1. Scripting language (OPTS) and the built-in editor

**State: partly working.** The language service, checker, bytecode compiler and VM, and an editing buffer are on `master`. The editor view and the object-script run path are not. Tickets record the strategy as accepted, but the strategy file still says nothing is accepted (see Docs, section 3).

### What is done on master

| Ticket | Result | Commit |
| :--- | :--- | :--- |
| ISS-216, ISS-217, ISS-218 | Research: language design, runtime, built-in editor | `629b9417`, `28c23244`, `b3cde8b3` |
| ISS-219 | Strategy: design, first slice, owner decisions | `9bd0389d` |
| ISS-220 | Language-service crate `opts-script-lang` (L2): lexer, parser, diagnostics | `f14ab98b` |
| ISS-221 | Checker: static types, object-kind ownership, declared outputs | `11d04e13`, `201260ec`, `2bdbcae8` |
| ISS-222 | Bytecode compiler and VM, count-based budget | `3537f12e`, `e75d2932` |
| ISS-225 | Editor spike: 500-line multi-line buffer on Bevy EditableText; verdict: keep Option A | `4b658d1c` |
| ISS-226 (part) | L2 editing buffer: caret, selection, clipboard, undo and motion | `54ba48d4` |

### What is open

| ID | Title | Status |
| :--- | :--- | :--- |
| ISS-215 | Epic: OPTS scripting language and built-in editor | in-progress (M-0202) |
| ISS-226 | Editor MVP: `opts-gui` view and features 1, 3 to 8 | in-progress (M-0202) |
| ISS-223 | Engine boundary: read snapshot, manifest, command buffer applied after the set | backlog |
| ISS-224 | Object-script run path in `opts-game` (attach, start/stop at next tick, hot reload) | backlog (depends on ISS-223) |
| ISS-227 | Script determinism test and local CI modules 36, 38, 39 | backlog (depends on ISS-223, ISS-226) |
| ISS-145 | Epic: editor builder tool for procedural generation, and an asset library | backlog (blocked until the editor exists, M-0051) |
| ISS-167 | N3: compile OMSI vehicle scripts to a flat tape (research; the OMSI script VM, not Anima) | backlog (spike answered: no-go as specified) |

### Decisions needed from the owner

- **ISS-215:** the status line says the owner accepted the strategy on 2026-12-25. The strategy file (`docs/dev/research/opts-scripting/219-strategy.md`) still says "Nothing here is accepted" and lists D1 to D8 as open. The owner must confirm which is true, and the file needs the answers written in (a docs fix, section 3).
- **ISS-226, Q1:** keep Option A for the editor (the ticket's recommendation). The undo feature is already in the L2 buffer (`54ba48d4`), so the view only has to use it. Keyboard layout and pointer selection are not tested until the view exists.
- **ISS-224 and ISS-227:** no open question in the ticket. Both wait on ISS-223.
- **ISS-145:** five questions, all deferred until the editor exists. Recommended: option A for the first generator, which is vegetation first.
- **ISS-167:** keep the no-go on the tape (option A, recommended). The spike answer is a no-go as specified; the measurement is in ISS-237 (`c9b306c0`, on `master`).

### Data or machines needed

- A display to check the editor view (ISS-226). No visual check is recorded.
- Nothing external for the language work; it is local code and tests.

### Recommended order

1. Owner confirms the strategy acceptance (ISS-215), and the strategy file is updated to match.
2. ISS-223 (engine boundary), since ISS-224 and ISS-227 depend on it.
3. ISS-226, the `opts-gui` view, then Run and Stop (the run path, ISS-224).
4. ISS-227 determinism test and CI modules once 223 and 226 are in.
5. ISS-145 only after the editor exists.

---

## 2. Anima (content language)

**State: partly working for the specification, blocked for the compiler.** ADR-0061 is accepted (2026-12-31, per ISS-252). The specification is drafted in four parts, and each part still has rules without error codes. No Anima compiler exists: the crate `opts-anima` is not created, and the lexer, parser and checker are backlog. Anima has no runtime in the repository, so its performance tickets are proposals only.

### What is open

| ID | Title | Status |
| :--- | :--- | :--- |
| ISS-252 | Epic: Anima, the OPTS content language | in-progress (M-0208) |
| ISS-253 | Research: one definition of the content language for both compilers | backlog (M-0208) |
| ISS-255 | Anima specification, part 1: types and objects | in-progress (M-0208) |
| ISS-256 | Anima specification, part 2: instances | in-progress (M-0208) |
| ISS-257 | Anima specification, part 3: world | in-progress (M-0208) |
| ISS-258 | Anima specification, part 4: time and rules | in-progress (M-0208) |
| ISS-260 | Anima lexer | in-progress (M-0209) |
| ISS-261 | Anima parser: declarations and types | backlog (M-0209) |
| ISS-262 | Anima parser: statements and expressions | backlog (M-0209) |
| ISS-263 | Anima type checker without ownership | backlog (M-0209) |
| ISS-269 | Epic: scripting rebuilt objects with Anima | backlog (M-0210) |
| ISS-320 | Epic: Anima compile speed (parse, check, startup) | backlog |
| ISS-321 | Epic: Anima run speed and memory per instance | backlog |
| ISS-322 | Epic: Anima budget and cost measurement | backlog (high) |
| ISS-330 | Epic: count Anima rule steps per tick in the frame ledger | backlog |
| ISS-323 | Anima performance: owner decisions D1 to D5 | backlog |

ISS-260 is listed as in-progress in its file, but no commit or branch is recorded on `master`.

### Decisions needed from the owner

- **ISS-253:** which route defines the language for both compilers? Recommended: a full second compiler checked by one shared conformance suite. The vehicle-building project that holds the Python compiler is not reachable from a cloud session, so the table of differences cannot be built from it yet.
- **ISS-255, Q1:** keep the numbering from 1 (matching "door 1" and the OMSI authors), and test it with the authors. Recommended: option a. The test with authors is not in any milestone (row O6).
- **ISS-256:** defer (recommended). Its open rules wait for the first real vehicle.
- **ISS-257:** defer (recommended). The `anima profile` tool is named in the text; whether it exists is unverified.
- **ISS-258:** keep three rules and defer the change until proof 1 measures the faults of real scripts. The fault rule is already implemented (`crates/opts-script-lang/src/vm/runtime.rs:184`, `DISABLE_AFTER`).
- **ISS-260, Q1:** create the new crate `opts-anima` for the outward language, with `opts-script-lang` as the internal form (recommended).
- **ISS-263:** split into three slices before it starts (names and types; units, traits and implementations; results and errors). Recommended.
- **ISS-269, Q1:** how does a script say where a part sits? Recommended: option A, matching ISS-266.
- **ISS-323:** five owner decisions on Anima performance. D1 asks whether errors in types that no instance uses must fail the pack load. The other four are in the ticket. Each answer goes into the specification section it touches.
- **ISS-331:** the owner answers for the cross-runtime proposals, including Anima metering. See part 6.

### Data or machines needed

- Access to the vehicle-building project that holds the Python `.vbl` compiler (ISS-253). Not reachable from this session.
- The authors' test for part 1's syntax (ISS-255, row O6). Not scheduled.
- A machine with the OMSI installation to record the `.osc` baseline (ISS-322): reading the installation's scripts is allowed under CLAUDE.md §8, and the result is written in own words.
- A host and command recorded for each baseline (ISS-322 done-when).

### Recommended order

1. Owner answers ISS-323 D1 to D5 and ISS-253's route; these decide the spec text.
2. Finish the specification rules: every compiler-checked rule gets an error code (open in ISS-255 to ISS-258).
3. ISS-260 lexer, then ISS-261 and ISS-262 parsers. Each needs its spec part to reach done-when first.
4. ISS-263 checker in three slices.
5. Baselines first (ISS-322), then the compile (ISS-320) and run (ISS-321) epics. Do not start performance work before the baseline exists.
6. ISS-269 (rebuilt objects) last: it needs parts and the runtime.

---

## 3. Blender toolkit and content from pictures

**State: blocked.** The design and the first steps are on `master`. The first vertical slice (one static bench, as glTF) cannot be finished here: the export needs a Blender binary, which is not on this machine, and the fixtures depend on that export. The picture-based rebuild epics are in backlog behind two research tickets.

### What is done on master

| Ticket | Result | Commit |
| :--- | :--- | :--- |
| ISS-201 to ISS-205 | Research: how an agent drives Blender, formats, pipeline, packaging, novel approaches | done (no commit cited) |
| ISS-206 | Strategy: implementation options and first slice | `f686b275` |
| ISS-207 | Detect and record the Blender version; declare the supported range | `66f8554c` |
| ISS-208 (step 1) | Bench kit spec check for `scenery.bench`; PR #50 merged | `e4d62f77`, `903f5f4c` |
| ISS-209 (module) | Module `28-assets`: counts and bounds; the validator half needs the npm package | `347017da` |

### What is open

| ID | Title | Status |
| :--- | :--- | :--- |
| ISS-200 | Epic: Blender agent toolkit for OPTS content | in-progress (M-0201) |
| ISS-208 | Bench kit: glTF export (step 2) | in-progress (AT1 open) |
| ISS-209 | Module 28-assets: Khronos validator | in-progress (status stale, see section 4, Docs) |
| ISS-210 | Committed fixtures `assets/test/bench/` | blocked |
| ISS-211 | Tool wrappers `blender_run` and `asset_validate` | backlog |
| ISS-212 | SDK primer, topic index and size guard | backlog |
| ISS-213 | OPTS glTF importer rules in Rust | backlog |
| ISS-214 | Module 29-blender-export: re-export and compare | backlog |
| ISS-264 | Epic: vehicles and complex objects from pictures | backlog (M-0210) |
| ISS-265 | Epic: references and facts for a rebuild | backlog |
| ISS-266 | Epic: a modular system of vehicle parts | backlog |
| ISS-267 | Epic: the rebuild loop from pictures | backlog |
| ISS-268 | Epic: from a rebuilt shape to a vehicle for the game | backlog |
| ISS-272 | Strategy: rebuilding vehicles from pictures, and the first slice | backlog |

### Decisions needed from the owner

- **ISS-208, Q1:** who runs the Blender export twice (AT1 needs equal SHA-256 on two runs)? The ticket's recommendation is option A now, and B if the sandbox can reach a Blender source. Until then AT1 stays open, and ISS-210 stays blocked.
- **ISS-209, Q1:** the minimum Node.js version. The ticket's first guess is 18. The strategy (D4) accepts a floor but does not state it. Recommended: the owner states the number.
- **ISS-210, Q1:** where the committed fixtures come from. The ticket's recommendation is option A now, C if possible, not B. Without a Blender binary, nothing is produced.
- **ISS-211, Q1:** job folder location and timeout. Recommended: one default value set by the owner, with a per-job override. The value is the owner's to set.
- **ISS-213, Q1:** does the importer stay in slice 1? Recommended: option B (move it to slice 2). The Blender run is the real blocker, and moving this item does not shorten it.
- **ISS-212 and ISS-214:** no owner question. The slice output is glTF only (D1).
- **ISS-265, Q1:** the reference-sheet format. Recommended: option A, so the licence check can read fields.
- **ISS-266, Q1:** the part specification and how joints are modelled. Recommended: option A; it gives the fit check that "parts that do not fit" needs.
- **ISS-267, Q1:** how close the measured points must be. The number is the owner's; recommended option B, because the reference sheet carries dimensions. The ticket's starting value of 5 cm has no measurement behind it.
- **ISS-268, Q1:** the triangle and texture budget. The ticket gives no number; recommended option A, with the owner approving the numbers.
- **ISS-264:** accept the strategy (ISS-272) after ISS-271 (rights). Recommended.
- **ISS-272:** confirm the strategy (option a, recommended). It depends on ISS-270 and ISS-271, both backlog.

### Data or machines needed

- A machine with Blender installed by the user. The SDK calls a user-installed binary and never bundles it (research 204; Blender is GPL). This is the real blocker for ISS-208, ISS-210 and everything after them.
- Network access to the npm registry for the `gltf-validator` package (ISS-209). It is not pinned yet; the gate skips without it.
- Reference pictures, dimensions and licences for one simple solo bus (ISS-265, ISS-272). The owner's earlier project (ISS-270) is not reachable.

### Recommended order

1. Owner states the Node.js floor (ISS-209) and the job-folder and timeout defaults (ISS-211). These are small and unblock the wrappers and the module.
2. A machine with Blender runs step 2 of ISS-208 (AT1). Then ISS-210 fixtures, then ISS-211, ISS-212, ISS-213 and ISS-214.
3. Picture-based epics only after the rights research (ISS-271) and the findings (ISS-270) are written. Until then, ISS-265 and ISS-272 are the only ones that can start, as research.

---

## 4. Docs (spec and knowledge hub)

**State: partly working.** The knowledge-hub validation check is on `master` (`8c606a58`), and the gate's `20-docs` module passes on this tree. The spec-reconciliation tickets are in progress: counts, metadata and fallback rules are partly settled, and the open items need owner answers or a game run. Several status lines disagree with the files they cite.

### What is done on master

| Ticket | Result | Commit |
| :--- | :--- | :--- |
| ISS-108 (part) | Validation check and tests for the knowledge hub; no Cargo build needed | `8c606a58` |
| ISS-098 (part) | Evidence legend and three headers reconciled | `e9e30085` |
| ISS-099 (part) | `[mesh]` base folder settled from install counts (rule in `model_cfg.md`) | `c0a3b88e` |
| ISS-100, ISS-101 (part) | Bump maps and the texture fallback chain in code and tests | `dfc7c169` |
| ISS-102 (part) | Reader trace for `.prt`, `.hole`, `.dsc`, `.mp3` | `e8cd905d` |
| ISS-103 (part) | Parser metadata and prose: `opts-core` mentions corrected | `18703f1a` |
| ISS-105, ISS-107 (part) | Install re-count; 8 earlier values explained, 18 unexplained | `bf4383b3` |

### What is open

| ID | Title | Status |
| :--- | :--- | :--- |
| ISS-098 | Reconcile the evidence legend and the "no mutation tests" statements | in-progress |
| ISS-099 | Settle the base folder of `[mesh]` in `model.cfg` | in-progress (in-game check Q-R01 open) |
| ISS-100 | Settle the texture fallback chain against the spec and the code | in-progress (runtime test Q-R03 not run) |
| ISS-101 | Explain the dangling bump-map and scenery texture references | in-progress (Q-R02, Q-R09 open) |
| ISS-102 | Trace the readers of `.prt`, `.hole`, `.dsc`, `.mp3` | in-progress (runtime questions open) |
| ISS-103 | Correct the parser metadata of the format specs | in-progress (done-when 3 and 4 open) |
| ISS-104 | Decide the status of the spec-only file types | in-progress (text items open) |
| ISS-105 | Re-count the map tiles and fix the spec figure | in-progress (route-required open) |
| ISS-107 | Reconcile the install counts used by the specs | in-progress (18 values unexplained) |
| ISS-108 | Knowledge hub validation check and re-runnable counts | in-progress (quoted counts and bar items partly done) |
| ISS-251 | Board cards without an issue file; when BOARD.md becomes generated | in-progress (M-0182) |

### Decisions needed from the owner

- **ISS-098, Q1:** records of the Mutation Kit 1 and 2 results. They are not in the repository. Recommended: option (c). The owner provides the records or decides to demote the claim.
- **ISS-099, Q1:** is the count-based rule enough, or is the in-game check (Q-R01) needed? Recommended: (a) now; (b) only if a tie case appears.
- **ISS-100, Q1:** is the broad texture fallback OMSI's rule, or an OPTS deviation? Recommended: (c), with (a) as the interim. Not (b) before the test.
- **ISS-101, Q1:** what do the 6,067 dangling bump-map names mean? They are 63 % of 9,574 names. Recommended: (a) now, and (c) if the look matters, which needs a game run.
- **ISS-102, Q1:** do OPTS or OMSI open `.prt` and `.hole` at all? Recommended: (a) now; (b) only if a `.prt` or `.hole` is needed for correct rendering.
- **ISS-103, Q1:** the `[terrainmapping]` keyword has no reader; `texture-cfg.md` is now Draft. Options: keep Draft, or mark the keyword unsupported. Owner choice.
- **ISS-104:** the `.rdy` decision is already taken (2026-12-21). Readers exist for all six types. The ticket records its first done-when item as met on 2026-12-31; the others were not checked in this report.
- **ISS-105, Q:** recommended (b). The measured figure is sound; the requirement question is not answerable from files, and the spec should say so.
- **ISS-107:** recommended (a) now, and (b) for `.rdy` and `.surf`, because ISS-110 depends on the `.rdy` count.
- **ISS-108:** keep the check's exemption narrow (only inside `docs/knowledge/reports/03-*`), so that the audit may quote a broken link. Recommended (a).
- **ISS-251:** apply the report's proposal (option a, recommended). The report counts 373 checklist lines in `docs/planning/BOARD.md`, 225 without an `ISS` number, 92 of them open; 61 issue files are not named on the board; 22 contradictions.

### Status drift found in this part

These are docs defects (CLAUDE.md §10). Fix them in the same change as the status they cite:

- **ISS-209** says the work is on branch `agent/iss209-assets-validator`, not merged. Commit `347017da` is on `master`.
- **ISS-200** says D1 to D7 were answered on 2026-12-25. The strategy file `docs/dev/research/blender-toolkit/206-strategy.md` says "Blocked until owner decisions (§5)" and lists D1 to D7 as open.
- **ISS-215** says the strategy was accepted on 2026-12-25. The file `docs/dev/research/opts-scripting/219-strategy.md` says nothing is accepted (see section 1).
- **ISS-260** is in-progress with no recorded commit or branch.
- The gate's `20-docs` run on this tree reports "5 contradictions (5 known); 119 issues have no own card (not compared)" from `scripts/planning/board_status.py`. These are the same board drift as ISS-251.

### Data or machines needed

- The owner's OMSI installation, to re-run the count commands (ISS-099, ISS-101, ISS-107). The scan commands are named in each ticket.
- A game run for the texture and bump-map questions (ISS-100 Q-R03, ISS-101 Q-R02 and Q-R09).
- The Mutation Kit 1 and 2 records (ISS-098). Not in the repository.

### Recommended order

1. Fix the status drift above (ISS-209, ISS-200, ISS-215, ISS-260) and decide ISS-251. These produce the gate's "contradictions" and confuse the next agent.
2. Owner answers for the count questions (ISS-105, ISS-107), then the reports they need.
3. The rule questions (ISS-099, ISS-102), which are docs-only once the counts are fixed.
4. Game runs for ISS-100 and ISS-101, when a machine is free.
5. ISS-103 and ISS-104 close when the owner answers their questions.

---

## 5. Legal and clean room

**State: blocked** for any picture-based rebuild. The research that the rebuild needs (ISS-270 and ISS-271) has not started. The clean-room policy itself is in place (ADR-0002, CLAUDE.md §8), and the ticket notes apply it (for example the Blender note in ISS-208 and ISS-211). I did not audit the repository for clean-room violations; that is outside this part.

### What is open

| ID | Title | Status |
| :--- | :--- | :--- |
| ISS-271 | Research: rights on pictures, designs and names | backlog (M-0210) |
| ISS-270 | Research: findings of the earlier project and the state of the art | backlog (M-0210) |
| ISS-196 | Passenger greeting: voice-file licence and game run | in-progress |
| ISS-051 | Sharing and distribution of community content | backlog |
| ISS-240 | Owner decision: how allocation counts are taken (licence check of `stats_alloc`) | backlog |

### Decisions needed from the owner

- **ISS-271, Q1:** private use only until a legal review (option a, recommended). The ticket says the report is not legal advice and that open points go to the owner. Its second question is in the ticket.
- **ISS-270:** how is the owner's earlier project made accessible? Recommended: option (b), do the state-of-the-art part now and keep part 1 pending. The earlier project is not online.
- **ISS-196:** confirm in writing the licence of the installed voice files, with the licence text kept in the repository's notes, before any shipping (option A, recommended). The dated game run is a separate item.
- **ISS-051, Q1:** does the first version host anything? Recommended: option (a), which matches decision 0082 (manual file sharing and a static git index; nothing hosted). The M-0031 page is not in the repository.
- **ISS-240:** ratify decision 0075 (`stats_alloc` as a dev-dependency; OPTS writes no `unsafe`). The crate is MIT-licensed per the ticket; its licence and supply-chain check must pass before it is added. The gate's `45-deny` module passes on this tree.
- **ISS-272, ISS-264, ISS-265:** the rebuild strategy is blocked by ISS-271. Recommended: no picture is used for a rebuild until the rules for private use are written.

### Data or machines needed

- A legal review by a person qualified to give one. The ticket says the report is not legal advice.
- The licence text of the voice files (ISS-196).
- The owner's earlier project's findings (ISS-270).
- Licence per picture, as a field in the reference sheet (ISS-265).

### Recommended order

1. Owner accepts ISS-271 option (a): private use only until review. This is the smallest decision that unblocks research.
2. ISS-270 state-of-the-art part, written into `docs/dev/research/`.
3. ISS-196 licence confirmation before any shipping of voice files.
4. ISS-051 hosting decision before M-0031 is planned.
5. Rebuild epics (ISS-264 to ISS-268) only after steps 1 and 2.

---

## Cross-part notes

- ISS-331 (owner decisions from the cross-runtime proposals) is in part 6, but its Anima question is in section 2 above.
- ISS-232 and ISS-235 (gate) are in part 6. ISS-227 (script determinism CI modules) is in section 1 above, because it gates the scripting work.
- The docs-status drift in section 4 is also a gate finding: `20-docs` prints the contradictions but still passes on this tree.
