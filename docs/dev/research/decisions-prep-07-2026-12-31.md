# Decision preparation, group 07 (2026-12-31)

Index of the decision briefs appended to 19 open tickets (OPTS-278 to OPTS-313, as listed in the group file). Each brief is the section `## Decision brief (2026-12-31)` at the end of its ticket file under `docs/planning/issues/tasks/`. No ticket status, frontmatter or other text was changed, and no ticket file was created.

Every ticket file was present and readable. Facts were taken from the ticket text and from the linked notes, with file and line pointers. Where a fact was not verified it is marked "unverified" in the brief.

| Ticket | Title | Open questions | Recommended option for the most important question |
| :--- | :--- | :---: | :--- |
| OPTS-278 | Local CI: green run of the local-ci job on Windows and macOS | 1 | Keep Windows and macOS in scope and run them on owner machines; otherwise narrow the done-when to Linux and record the gap |
| OPTS-281 | Migrate the engine crates to opts-model, module by module | 2 | Migrate module by module, starting with `opts-catalogue`, after assigning a milestone |
| OPTS-285 | Settings registry: controls.rebind and gameplay.time_scale rows | 3 | Move gamepad and wheel rebinding to M-0035 and correct the M-0142 status line |
| OPTS-286 | M-0061 leftovers: UI scale suggestion, light high-contrast, loading capture | 4 | Build the light high-contrast variant (it addresses accepted finding A9); drop the display-scale suggestion unless it is readable on all three systems |
| OPTS-287 | HUD review sign-off and glance-time measurement | 2 | Fold the sign-off and glance-time measurement into the usability test (OPTS-288), after sourcing the limits |
| OPTS-288 | Moderated usability test: 5 participants, 6 tasks | 2 | Run the five sessions in a lab with a human moderator and recruited participants; nothing can be done by an agent |
| OPTS-289 | Accessibility audit leftovers: screen reader, gamepad and wheel checks | 3 | Run the screen reader and hardware checks in one session with OPTS-288; keep finding A9 accepted |
| OPTS-290 | Water: per-map water textures and the [water] marker rule | 3 | Keep drawing water only for marked tiles, and keep the tinted water, until an in-engine OMSI check decides Q-M07 and Q-M08 |
| OPTS-292 | Reference-view sweep for the scripted A/B run (6 to 8 views, three maps) | 2 | Keep the captured results outside the repository and let the owner choose three maps |
| OPTS-293 | Coverage-preserving alpha mips and alpha-to-coverage | 2 | Keep the existing coverage-preserving mips; measure the MSAA cost before choosing to implement or drop alpha-to-coverage |
| OPTS-294 | Physical light calibration with cited reference values | 2 | Cite each reference value with its source, then tune *Vivid* by eye on the shared reference views |
| OPTS-295 | Q-ART-01 sign check: screenshot in a right-hand curve | 1 | Run one OMSI screenshot in a right-hand curve covering the alpha and beta signs together |
| OPTS-296 | Implement one-shot trigger system and cockpit acoustics | 2 | Add the cabin filter now with neutral parameters, and tune it after the OMSI audio experiment |
| OPTS-297 | Read Weather fog and clouds.cfg; remove hard-coded fallback lighting | 2 | Keep the fallback only when the Weather files are missing, and reword the done-when to say so |
| OPTS-298 | Script-effect checks S0 to S5; audio recorded only | 2 | Run S0 to S4 now, record S5 as unknown, and sign off the thresholds before the run |
| OPTS-302 | F-MESH-PROTECTED (1,644): keyed meshes without twin that the decoder rejects | 1 | Re-triage once with the current decoder and record the counts per reason |
| OPTS-303 | F-MESH-MISSING (343): .o3d absent from the installation; optional repair by name | 1 | Do not repair by name (OMSI parity); keep the findings as diagnostics |
| OPTS-309 | 3D vehicle preview in the spawn menu, with repaints and modules live | 1 | Measure the render cost first, then choose a live preview or an on-demand preview |
| OPTS-313 | Blocking paths for specific vehicle types | 3 | Keep the rule for AI only (the player is not stopped), pinned by a test, until an OMSI observation exists |

**Documentation defect noticed (not a decision).** `Q-M08` is used twice in `docs/src/formats/map/tiles.md` (lines 275 and 277). It is noted in the OPTS-290 brief; the renumbering is a docs task.

## Three decisions to take first

1. **OPTS-290, Q-M07 (critical).** Whether water in a `.water` file without the `[water]` marker is drawn. 93 files are affected. Recommendation: keep the marker rule until one in-engine comparison with OMSI is done.
2. **OPTS-288 (high).** Whether the moderated usability test is run, with whom and where. M-0065's acceptance criterion cannot be met without five recruited participants and a moderator.
3. **OPTS-285.** Where gamepad and wheel rebinding belongs (M-0142 or M-0035). The two milestone pages contradict each other. Recommendation: M-0035, per the 2026-11-22 decision recorded in OPTS-049.
