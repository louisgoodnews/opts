# Decision briefs, group 03 (2026-12-31)

Index of the decision briefs appended to 27 tickets (group 03). Each brief is the section "## Decision brief (2026-12-31)" at the end of its ticket file. No frontmatter, status or existing text was changed. No new ticket was created, and no status was changed.

Method: every ticket on the list was read in full. Cited file paths were checked for existence, and the main line pointers were opened. Facts marked "unverified" were not checked (no build or game run was done). The OMSI assets rule (CLAUDE.md §8) was followed: no OMSI text or asset is quoted.

## Table

| Ticket | Title | Open questions | Recommended option for the most important question |
| :--- | :--- | ---: | :--- |
| OPTS-027 | M-0124 marked complete with an open item | 2 | Split: close M-0124 criteria 2 and 3 after a green run on master; keep M-0101 open |
| OPTS-049 | Gamepad, wheel and driver's desk input | 4 | M-0035 owns gamepad and wheel (matches decision 0081); fix M-0142 |
| OPTS-051 | Sharing and distribution of community content | 4 | No hosting in v1 (decision 0082 stands) |
| OPTS-053 | Fare computation and stop-dependent prices | 4 | Keep M-0156 unchanged; stop fares stay in M-0170 (decision 0035) |
| OPTS-054 | Roaming emergency and service vehicles | 3 | Siren priority stays in M-0049 Phase E |
| OPTS-061 | Split opts-bevy under its line budget | 3 | Close as superseded by OPTS-065, unless the owner restores the budget gate |
| OPTS-062 | Split opts-game under its line budget | 3 | Accept `opts-game-state` as the shared-types crate; move `passengers` first |
| OPTS-063 | Crate-graph rule: only three crates may depend on Bevy | 3 | Write the approved option 1 into rule 4, and add the two exempt crates |
| OPTS-070 | Tile streaming: async chunk jobs | 3 | Record the partial async parse as done; close async when a second-map measurement confirms it |
| OPTS-072 | AI traffic control methods, splines, ailist, calibration | 4 | Add one read-only `traffic.density`; move `[splinehelper]` out of the AI card |
| OPTS-076 | Pedestrians: crossings, holidays, LOD | 4 | Walkers hold at red and yellow before entry; holidays recorded as a no-op for walkers |
| OPTS-077 | Cash desk and open boarding items | 3 | Withdraw the E6 claim now; spec the cash desk before building it |
| OPTS-078 | AI scripts near the player | 3 | Test the gate through a predicate seam; keep scheduled vehicles out of the drive |
| OPTS-083 | Audit against the coding rules | 4 | Fix clear violations first; bring rule changes to the owner after |
| OPTS-094 | Move tests out of src/ | 3 | Keep route A (widen to `pub`, hidden from rustdoc) with a widening list per batch |
| OPTS-095 | opts-bevy dependency cycle | 2 | Close as superseded after a cargo-resolved check; put the split rule in standards |
| OPTS-098 | Evidence legend and "no mutation tests" | 5 | Demote `[M]` claims without a record to ❓, and restore them when the records are found |
| OPTS-099 | Base folder of `[mesh]` in model.cfg | 3 | Accept the count-based rule as [C]; update the `model_mesh_dir` doc comment |
| OPTS-100 | Texture fallback chain | 4 | Keep the broad chain as a written deviation until the game test runs |
| OPTS-101 | Dangling bump-map and scenery texture references | 3 | Record bump-map names as dangling for OMSI too, with counts |
| OPTS-102 | Readers of .prt, .hole, .dsc and .mp3 | 3 | Record "no OPTS reader" for `.prt`, `.hole` and `.mp3`; OMSI's use stays ❓ |
| OPTS-103 | Parser metadata drift in the format specs | 3 | Keep `texture-cfg.md` at 🟡 and state that `[terrainmapping]` is out of scope |
| OPTS-104 | Spec-only file types | 3 | Keep the `.rdy` cache (owner, 2026-12-21); keep `.oop`/`.olf` readers as tooling |
| OPTS-214 | Module 29-blender-export (extra) | 0 | No open question; waits on OPTS-208 and OPTS-210 |
| OPTS-307 | Cockpit view cannot be zoomed | 0 | No open question; owner assigns a milestone (gap noted) |
| OPTS-308 | Camera does not follow the steering | 0 | No open question; owner assigns a milestone and the pan limit (gap noted) |
| OPTS-310 | Ego view linked to the player character | 0 | No open question; owner assigns a milestone, then picks a new camera mode over the cockpit change |

Totals: 27 tickets handled. 23 tickets carry 2 to 5 questions (76 in total). 4 tickets (OPTS-214, OPTS-307, OPTS-308, OPTS-310) have no explicit open question in the ticket body; each brief names the gaps instead.

## Three decisions to take first

1. **The line budget (OPTS-061, OPTS-062, OPTS-094).** The budget gate was removed on 2026-11-27. Three tickets still aim at it. Decide whether the budget returns. Recommendation: no, and close OPTS-061 as superseded.
2. **The Bevy exemption in rule 4 (OPTS-063, with OPTS-083 and OPTS-095).** Option 1 was approved on 2026-11-25 but the rule text is not written, and two crates are on no list. Recommendation: write the list with reasons, and add `opts-ambient-occlusion` and `opts-anti-alias`.
3. **The Mutation Kit records (OPTS-098, with OPTS-099 and OPTS-100).** No result record for T01 to T12, T204 or T205 is in the repository. Several rules rest on them. Recommendation: demote the `[M]` claims without a record to ❓ now, and restore them when the records are found.

## Not verified in this brief

- No build, test or game run was done. The test results cited from the tickets (for example the M-0124 tests, the texture test) are the tickets' own claims.
- `docs/src/roadmap/phase-6/M-0031.md` does not exist in the worktree (OPTS-051 Q4). The ticket's work item needs it.
- `scripts/structure_audit.py` has no budget reference; `scripts/test_structure_audit.py` and several docs still name the budget file (OPTS-061 Q1).
- The rule 4 text of `docs/src/architecture/crate-graph.md` could not be located by grep (OPTS-063 Q1).
