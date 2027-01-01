# Decision preparation index, group 01 (2026-12-31)

Scope: the 24 tickets listed in `swarm/group-01` (8 bugs, 16 epics). Each ticket has a `## Decision brief (2026-12-31)` section appended at its end. No frontmatter, status or other text was changed. No ticket file was missing or unreadable.

Counts of open questions come from each brief. "Recommended option" is for the most important question in the ticket. The letter refers to the option in that brief.

Two cross-ticket points:
- Several tickets still ask for decisions that the owner already made (Bevy routing of 2026-11-26, the global test-move rule of 2026-11-26, the facade rule). Those are marked "answered" in the briefs.
- Three strategy and status pairs disagree (OPTS-200, OPTS-215 and OPTS-064 against OPTS-068). The briefs name the conflict; the owner should resolve it first.

| Ticket | Title | Open questions | Recommended option (most important question) |
| :--- | :--- | ---: | :--- |
| OPTS-299 | [matl_alpha] 0 must ignore texture alpha (F-GEOM-PARTIAL, F-RENDER-EMPTY) | 1 | B: owner runs the corpus check on the affected objects before re-triage |
| OPTS-300 | F-TEXT-NOT-SHOWN (408): text textures fed by named string variables | 2 | B: static pre-check of the 408 objects, then the owner's benchmark run for the residue |
| OPTS-301 | F-GEOM-OUTSIDE and F-XFORM-SCALE (104): harness false verdicts | 1 | B: "unknown" verdict for thin silhouettes and glass, with a seeded-fault test |
| OPTS-304 | MAN NLC 21: engine sound is silent inside the trailer | 2 | A: owner's in-game check closes it (the fix is on master as 45d6fd37) |
| OPTS-305 | AI vehicle sounds are all the same and too loud, especially inside the bus | 2 | A: add the per-vehicle configuration diagnostic before any change to car sounds |
| OPTS-306 | Default bus camera is too close: the trailer is not fully visible | 1 | B: fit the default external zoom to the measured consist length (A, a fixed larger value, as a first step) |
| OPTS-311 | Vehicle assets are not released on despawn | 1 | A: do not cache per-vehicle non-path-backed sources; load them per spawn |
| OPTS-312 | W cannot be bound in the tram layout, although the page says it is free | 1 | A: close as not a defect; code and page agree (W refused in both layouts) |
| OPTS-064 | Epic: split opts-game into smaller crates | 3 | A: treat the landed OPTS-084 split as stage 2; Bevy via the opts-bevy facade |
| OPTS-065 | Epic: split opts-bevy into smaller crates | 3 | A: shared crate holds types and pure helpers only; Bevy via the opts-bevy facade |
| OPTS-066 | Epic: split opts-sim into smaller crates | 2 | A: move script first (no code dependency on vehicle, after a grep check) |
| OPTS-067 | Epic: split opts-game's omsi_world into smaller crates | 2 | A: WorldLoadJob stays in opts-game; close this epic as met and open one for opts-world-load |
| OPTS-068 | Epic: split opts-game's shell and pause functions into smaller crates | 1 | A: confirm the shared-state decision as approved and align OPTS-064 |
| OPTS-084 | Epic: split opts-game-state into smaller crates | 3 | A: set the budget to the measured total; stop at a single-concern crate (Bevy question already answered) |
| OPTS-085 | Epic: split opts-traffic into smaller crates | 3 | A: keep Blinker in opts-traffic-lanes (as landed); move agent tests to tests/ under the global rule |
| OPTS-090 | Epic: split opts-light-quality into smaller crates | 3 | C: apply the global test-move rule, re-measure, cut 2 lines only if still over |
| OPTS-092 | Epic: split opts-spatial-zones into smaller crates | 2 | C: apply the global test-move rule first; the split only if the gate still fails |
| OPTS-096 | Epic: opts-debugger, a development toolkit crate | 3 | A: own client (owner decision 3); record the Bevy and trace routing as answered |
| OPTS-109 | Epic: an OMSI reader foundation (file lookup and reading, text and binary branches) | 3 | A: accept the graph (binary branch has no file I/O) and amend the Done-when item |
| OPTS-126 | Epic: decouple the five crates from Bevy through the opts-bevy facade | 4 | A: keep u64 for saved entity fields, Entity in memory; proceed with stages 4 to 7 as in force |
| OPTS-127 | Epic: direct Bevy dependencies outside the exempt crates (rule 4) | 4 | A: accept the MainCamera Reflect removal; runtime checks need one game session |
| OPTS-145 | Epic: editor builder tool for procedural generation, and an asset library | 5 | A: vegetation first on the existing object record; keep OSM data out until a legal read |
| OPTS-200 | Epic: Blender agent toolkit for OPTS content | 2 | A: confirm the D1 to D7 answers in writing and copy them into the strategy |
| OPTS-215 | Epic: OPTS scripting language and built-in editor | 2 | A: confirm the D1 to D8 answers in writing and copy them into the strategy |

## Totals

- Tickets handled: 24 of 24.
- Open questions: 53 (bugs 11, epics 42).

## Top three decisions for the owner, in order

1. **Confirm the answers already claimed in the status lines** of OPTS-200 and OPTS-215 (D1 to D7 and D1 to D8). Their strategy files still list them as open. Every started implementation under those epics depends on them.
2. **Close the resolved questions in the epics** (Bevy routing of 2026-11-26, the global test-move rule of 2026-11-26) and apply the global test-move rule to OPTS-085, OPTS-090 and OPTS-092. This may clear two gates without any split.
3. **Run the game-side checks that only the owner can run:** the corpus check for OPTS-299, the NLC 21 sound and trailer check for OPTS-304 (the fix is on master), the AI sound listening check for OPTS-305, and the `opts-game` test name and flaky-test run for OPTS-126.
