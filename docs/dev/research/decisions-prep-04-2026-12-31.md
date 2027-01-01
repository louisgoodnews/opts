# Decision preparation, group 04 (2026-12-31)

Index for the decision briefs appended to the ticket files listed below. Each brief is the section "## Decision brief (2026-12-31)" at the end of its ticket. No ticket status, frontmatter or other text was changed. Nothing was decided; each brief names the options, the evidence, a recommendation and what the owner must provide.

Input list: `/home/user/opts-scratch-logs/swarm/group-04` has 33 lines, not 34 as the task said. All 33 files exist and were read. The 34th ticket is not in the list and was not handled.

| Ticket ID | Title | Number of questions | Recommended option for the most important question |
| :--- | :--- | ---: | :--- |
| OPTS-105 | Re-count the map tiles that exist and fix the spec figure | 2 | Close Q-G04 as presence-only; treat "required tile" as a separate in-game test |
| OPTS-107 | Reconcile the install counts used by the specs | 3 | Keep the 18 unexplained counts as "❓" with date and scan command; do not chase them |
| OPTS-108 | Build the knowledge hub validation check and make the counts re-runnable | 3 | Exempt quoted links in the audit reports with a narrow marker, not by rewriting them |
| OPTS-110 | Reader for `.rdy` files | 3 | Use the census count in the spec; owner signs off after the review fixes |
| OPTS-111 | Reader for `.rra` files | 2 | Owner signs off now; the four OLE2 files stay listed as unsupported |
| OPTS-112 | Reader for `.ocu` files | 2 | Agent fixes the crate-graph node first, then owner signs off |
| OPTS-113 | Reader for `.amf` files | 2 | State the reader's stricter [feedback] rule in the spec, if the 43-file check still holds |
| OPTS-114 | Reader for `.oop` files | 2 | Spec says bare keywords are kept as empty values; flag meaning stays "❓" until a consumer needs it |
| OPTS-115 | Reader for `.olf` files | 2 | Record the four review gaps as "❓" in the spec, then sign off |
| OPTS-116 | Reader for `.html` files | 2 | Owner adds the one-line reason for the --no-verify commit to the ticket |
| OPTS-117 | Reader for `.kyb` files | 2 | Owner confirms the 2026-12-26 decision: keep the DirectInput comment, make the kyb crate wording say "probably" |
| OPTS-118 | Reader for `.off` files | 1 | Agent re-checks the review against the current spec, then owner signs off |
| OPTS-119 | Reader for `.xsli` files | 2 | Keep thiserror and correct the spec's "no dependency" line |
| OPTS-120 | Reader for `.itx` files | 2 | Agent applies the three spec corrections, then owner signs off |
| OPTS-121 | Reader for `.ipr` files | 1 | Owner signs off; the two empty files are recorded as such |
| OPTS-122 | Reader for `.kennz` files | 2 | Agent adds the NUL-byte wording if it is still missing, then sign-off |
| OPTS-123 | Reader for `.sichtbar` files | 1 | Agent confirms the block-shape wording, then owner signs off |
| OPTS-124 | Reader for `.dat` files | 2 | Keep "not recorded" for the remaining decimal counts and fix the column-count sentence |
| OPTS-132 | Glass material extension and routing | 2 | Replace the occlusion-term plan with the normal override that OPTS-136 found to work; rewrite stories 1.1 and 1.2 |
| OPTS-133 | Pure mapping and classification of the AO override | 1 | Go ahead: pure classification function with tests (no owner decision needed) |
| OPTS-134 | Interplay with the ambient occlusion setting | 1 | Add the two interplay tests |
| OPTS-135 | Visual check of glass with ambient occlusion | 2 | Re-run Story 4.1 with recorded numbers, then one owner look |
| OPTS-137 | Pool the glass copies per base material | 2 | Fix the pool for the instancing-off path and add a loader-path test |
| OPTS-138 | Glass copies on traffic vehicles | 2 | Agent runs the paired traffic-bus check as in OPTS-141, after confirming which models are traffic vehicles |
| OPTS-140 | Glass copies on scenery and tile vehicle models, and the visual checks | 2 | Rewrite Story 4.1 to match decision 0072; plan one game session for the four checks |
| OPTS-141 | Visual check: AI traffic vehicles with and without AO | 3 | Close the traffic check on the two passing pairs; open a new issue for the 38 skipped parts and the sync gap |
| OPTS-142 | Visual check: train windows from a platform, with and without AO | 2 | Require a train capture, time-boxed to one session, with the OPTS-141 method as fallback |
| OPTS-143 | Visual check: scenery facade with glass windows at street level, with and without AO | 2 | Confirm option A (one facade near the route) if the 2026-12-27 delegation still stands |
| OPTS-144 | Scenery light maps on glass parts: check the exclusion | 2 | Agent captures a night pane with AO on and off, with numbers; owner looks |
| OPTS-157 | Tile subtree spawn causes 40 to 80 ms frames: spread spawning with an entity budget | 2 | Owner runs the idle-machine Spandau trace and the five-repetition measurement |
| OPTS-158 | Two mirror cameras cost about 9 ms of a 17 ms frame on Spandau | 2 | Measure option 1 and replace the 5 ms estimate with the measured value before any default change |
| OPTS-159 | Static merging (instancing layer c) is researched but not productised | 2 | Default off until the three-scene bench shows the gain |
| OPTS-160 | Tile-parse coordinator: `is_known` scans the queue on every request; in-flight limit is fixed at 2 | 2 | Owner runs the cold and warm timings on the three maps, with the core count recorded |

Total questions: 65. Tickets handled: 33.

## Three decisions for the owner first

1. **OPTS-141 (priority high): traffic glass.** Close on the two passing pairs and open a new issue, or start the larger gate change. The research says the larger change is not small and carries a night-window regression risk.
2. **OPTS-132 (glass AO, blocks the M-0122 and M-0175 AO deliverable): which fix.** The ticket's occlusion-term plan is not the fix its own research found to work. Confirm the switch to the normal override (OPTS-136).
3. **OPTS-157 and OPTS-158 (P0 performance): the measurements.** Both merged changes have no measured result. OPTS-158's 5 ms target is not met on the existing data; the owner needs to run the idle-machine measurements before any default changes.

Smaller process items for the owner: the reason for the `--no-verify` commit (OPTS-116, one line); the sign-offs on the reader spec pages (OPTS-110 to OPTS-124), which are "draft awaiting human review" or "ready for the human review" (status lines).
