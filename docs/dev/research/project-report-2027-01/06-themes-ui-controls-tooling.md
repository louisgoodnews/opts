# Project report 2027-01, part 6: open themes B (1 of 2)

Themes: UI and accessibility, controls and input, tooling and gates.
Part 7 ([07-themes-scripting-toolkit-docs.md](07-themes-scripting-toolkit-docs.md)) covers scripting, Anima, the Blender toolkit, docs, and legal and clean room.

**As of:** `origin/master` at `df9593de` (2027-01-01). "Open" means a status other than `done` or `dropped` in `docs/planning/issues/`. Ticket statuses are quoted as the tickets state them. Commit hashes were checked with `git merge-base --is-ancestor <hash> origin/master`.

## Summary

| Theme | State | Open tickets (this part) | What blocks it |
| :--- | :--- | ---: | :--- |
| UI and accessibility | partly working | 12 | Dated on-screen checks, and people and hardware for the usability and accessibility tests |
| Controls and input | partly working | 9 (includes OPTS-285, also listed in part 7's scope note) | Owner decisions on which milestone owns gamepad and wheel; key reports from the owner |
| Tooling and gates | partly working | 16 | Windows and macOS runs, a pinned validator, owner decisions on the gate and the benchmark chain |

The fast gate passes on this tree (section 3). The gate is green only when the pinned `gltf-validator` is present, see section 3.

---

## 1. UI and accessibility

**State: partly working.** Several visible defects are fixed on `master`. The items still open are mostly evidence items: a dated screenshot, an on-screen check, a real usability test, or a screen-reader check. No code path for these is missing. The people and hardware for the tests are.

### What is open

| ID | Title | Status |
| :--- | :--- | :--- |
| OPTS-055 | Key chips of different width push the Help table's descriptions out of line | in-progress (M-0174 still proposed) |
| OPTS-056 | The Reset label is nearly invisible on the light theme | in-progress |
| OPTS-082 | There is no Credits screen | in-progress (milestone not assigned) |
| OPTS-128 | AI buses on the mini map and the full-size map | in-progress (stage 5 and in-game check open) |
| OPTS-146 | The in-game Settings pane does not scroll | in-progress (real-mouse wheel check open) |
| OPTS-275 | Vehicle list: long names are cut off | in-progress (no commit yet) |
| OPTS-279 | Bus-stop sign fonts are too small (Ahlheim V5) | backlog |
| OPTS-286 | M-0061 leftovers: UI scale suggestion, light high-contrast, loading capture | backlog |
| OPTS-287 | HUD review sign-off and glance-time measurement | backlog |
| OPTS-288 | Moderated usability test: 5 participants, 6 tasks | backlog |
| OPTS-289 | Accessibility audit leftovers: screen reader, gamepad and wheel checks | backlog |
| OPTS-309 | 3D vehicle preview in the spawn menu, with repaints and modules live | backlog (requested by the owner 2026-12-09) |

OPTS-285 (settings registry rows) is listed under controls, section 2.

### What is done on master

| Ticket | Result | Commit |
| :--- | :--- | :--- |
| OPTS-055 | Help key chips fixed so descriptions share one column | `21aeec92` |
| OPTS-056 | Disabled Reset label meets 4.5:1 on the light theme (decision 0018) | `d3fd638e` |
| OPTS-146 | Page Up, Page Down, Home and End scroll the settings pane; the pane scrolls under the pause gate | `b2425a45`, `dd73c7b7` (merge `b1aa8c72`) |
| OPTS-082 | Credits tab on the Help page (the checklist still says there is no Credits screen) | `c782b47b` |
| OPTS-147, OPTS-154 | In-game vehicle menu has a background and its buttons respond to clicks | `ff2777dc` |
| OPTS-128 | Stages 1 to 4 and stage 6 (docs) of the AI-bus map markers | `caf982db`, `ca4f8e64`, `846cea3f`, `8f7c9ebf` |
| OPTS-289 (part) | HUD in a layout matrix (M-0071); language packs load from the user directory (M-0083) | named in the ticket; the commits are not cited there |

### Decisions needed from the owner

- **OPTS-055, Q1:** should the Settings key rows share the Help key-column rule? Recommended: yes, after a dated 1920x1080 screenshot. Fallback C if a rebound key is wider than 240 px.
- **OPTS-056, Q1:** which colour rule applies to a disabled Reset label? Recommended: the rule the owner accepted on 2026-12-01.
- **OPTS-146, Q1:** how is the real mouse wheel checked? Recommended: option A (the cheaper one).
- **OPTS-082:** is the Credits tab enough, or should a separate screen exist? Recommended: accept the tab now, reopen only if the owner wants the checklist wording met literally.
- **OPTS-128:** confirm the default that "map menu" means the full-size map (F6). Recommended: confirm.
- **OPTS-275:** the ticket's recommendation is a width that follows the longest name, capped. Another agent is working on it (ticket line 24), so check for a branch first.
- **OPTS-279:** what font size is correct? The ticket says no defect is provable without a reference. Recommended: take a screenshot of the named stop, or an OMSI reference, before any change. The project lead's screenshot is still awaited.
- **OPTS-286:** four items, each build or drop. Recommended: drop with a reason, unless the display scale is already readable on all three systems.
- **OPTS-287:** who signs off the HUD review? Recommended: option 1, source the glance-time limits first (`report-analysis.md` §2), then measure inside OPTS-288.
- **OPTS-288:** who recruits and moderates five participants, and where do sessions run? Recommended: option 1, a lab machine, if a room and a moderator are free in the next milestone. Otherwise option 2 with a written consent form.
- **OPTS-289:** who does the screen-reader and hardware checks? Recommended: option (a), on the same machine as OPTS-288, so one session covers both. Without it, the gamepad path of usability task 4 stays unverified.
- **OPTS-309:** does a 3D preview belong in the spawn menu? Recommended: measure the frame cost with the menu open on the lab machine first, then decide.

### Data or machines needed

- A 1920x1080 window and a dated screenshot (OPTS-055, OPTS-056).
- A real mouse and display for the in-game wheel check (OPTS-146).
- A lab machine with a screen reader, a gamepad and a steering wheel, and five participants (OPTS-288, OPTS-289).
- The project lead's screenshot or position of the named bus stop (OPTS-279).
- Frame-time measurement on the lab machine (OPTS-309).

### Recommended order

1. Close the cheap evidence items: the screenshot for OPTS-055, the on-screen check for OPTS-056, the real-mouse check for OPTS-146.
2. Decide in writing OPTS-286 (drop or build) and OPTS-082 (milestone or out of scope). Both are decisions, not work.
3. Run one lab session for OPTS-288 and OPTS-289 together.
4. OPTS-287 after the glance-time limits are sourced, inside the same session.
5. OPTS-309 measurement, then the owner decision on the spawn-menu preview.

---

## 2. Controls and input

**State: partly working.** The keyboard layer works: 26 built-in actions are in the settings registry, and keyboard rebinding has a first slice (OPTS-049 body; OPTS-285 says keyboard bindings are real since 2026-10-20). Analogue axes for throttle, brake and steering are in place (`a63a5730`). Two key defaults were fixed on `master` (`6c764613`: Shift for doors 3 and 4, Ctrl+W for the wipers). Gamepad and wheel rebinding are **not built**, and their milestone is contested. Camera and view requests from 2026-12-09 have no decision yet.

### What is open

| ID | Title | Status |
| :--- | :--- | :--- |
| OPTS-049 | Gamepad, wheel and driver's desk input | in-progress (M-0035) |
| OPTS-285 | Settings registry: controls.rebind and gameplay.time_scale rows | in-progress (M-0063) |
| OPTS-273 | Doors 3 and 4 do not open with Shift+/ or Shift+* | in-progress (M-0141) |
| OPTS-274 | Wipers cannot be switched on except with the W key | in-progress (M-0141) |
| OPTS-312 | W cannot be bound in the tram layout, although the page says it is free | backlog (M-0141) |
| OPTS-307 | Cockpit view cannot be zoomed: the mouse wheel only cycles views | backlog |
| OPTS-308 | Camera does not follow the steering | backlog |
| OPTS-310 | Ego view linked to the player character is missing | backlog |
| OPTS-050 | Virtual reality has no decision | deferred (vision item, no milestone) |

### What is done on master

| Ticket | Result | Commit |
| :--- | :--- | :--- |
| OPTS-049 (part) | Throttle, brake and steering analogue axes in M-0035 (decision 0081); desk interface proposed as M-0168 | `a63a5730` |
| OPTS-273, OPTS-274 (part) | Shift for doors 3 and 4; Ctrl+W for the wipers | `6c764613` |
| OPTS-146 (keys) | Paging keys scroll the settings pane | `b2425a45` |

### Decisions needed from the owner

- **OPTS-049 and OPTS-285, the same question:** does M-0142 or M-0035 own gamepad and wheel rebinding? The two milestone pages contradict each other. Recommended: the ticket's option (a), which matches the recorded owner decision. If this stays open, the "Done when" point 1 of OPTS-049 stays unmet. The desk-interface question needs either a recorded "out of scope" or the proposed milestone.
- **OPTS-273:** which keys open doors 3 and 4? The owner must report the keys pressed. Option B (back to Ctrl) is not recommended, because the owner reported the problem with Shift and Ctrl was the original cause.
- **OPTS-274:** which key switches the wipers? Recommended: option A, with the gamepad follow-up recorded as C.
- **OPTS-312:** the ticket's bug is not reproduced in the repository. Recommended: option A (close as not reproduced, unless the owner remembers a version of the page that is still in the repository history).
- **OPTS-307:** where does view cycling go once the wheel zooms? Options: keep it on a key, or drop it from the wheel only. Owner choice needed.
- **OPTS-308:** which input drives the pan? The steering axis value (works with keyboard and pad, speed must be tuned) or the wheel angle. Owner choice needed.
- **OPTS-310:** a new camera mode beside the vehicle views, or a replacement of the cockpit view? The ticket does not say. Owner choice needed.
- **OPTS-050:** record the VR decision in the parity matrix and the vision. The vision already says it is a long-term item with no milestone (dated 2026-11-22). Recommended: option A.

### Data or machines needed

- The owner's report of the keys pressed for OPTS-273 and OPTS-274, and a game run to reproduce them.
- A gamepad and a steering wheel for OPTS-049 and OPTS-289. No run on such hardware is recorded.
- A real mouse for the wheel check in OPTS-146.

### Recommended order

1. The owner answers the milestone question for gamepad and wheel (OPTS-049 and OPTS-285 together). This unblocks the only large missing feature in this theme.
2. The owner supplies the key reports for OPTS-273 and OPTS-274, then decides the defaults.
3. Close OPTS-312 as not reproduced, if the owner agrees.
4. The three camera decisions (OPTS-307, OPTS-308, OPTS-310), one at a time.
5. Gamepad and wheel build and hardware check, after step 1 and with the lab machine from part 1.

---

## 3. Tooling and gates

**State: partly working.** The change-based gate is on `master`: `ce3bcc24` holds the code of OPTS-231, OPTS-232 and OPTS-234, and `c2ac1886` (OPTS-230) removed the duplicate clippy and format steps. Locking (`bdac26b1`, OPTS-229), the commit-tier timing and the Windows and macOS runs are open. Other tooling is partly done: the test move (OPTS-094) has batch B1 only, and the debugger crate (OPTS-096) has two tools.

### Gate result on this tree (required by this part)

- `python3 scripts/local_ci.py --fast --strict` on `df9593de`: **exit 0**, 9 of 9 modules pass, 0 skipped.
- Without the validator, the same run exits **1**, because `28-assets` is skipped ("the npm package gltf-validator 2.0.0-dev.3.10 is not installed") and `--strict` counts a skip as a failure.
- The validator was installed outside the worktree with `npm install --prefix <scratch>/npm gltf-validator@2.0.0-dev.3.10` and run with `NODE_PATH=<scratch>/npm/node_modules`. Nothing was added to the tracked tree.
- **Finding:** `scripts/test_asset_check.py::test_other_version_than_pinned_is_refused` fails when a real `gltf-validator` is installed in the worktree's own `node_modules`. The test sets `NODE_PATH` to a fake package, but Node finds the local install first. The test is not hermetic. This is a code defect and is not fixed here (docs only). It needs a ticket.
- **Finding:** a gate run from another worktree failed in `20-docs` because of a broken link in a new research file of that worktree. That was not this tree. The gate checks the tree it runs in, so this is not a defect of the runner.

### What is open

| ID | Title | Status |
| :--- | :--- | :--- |
| OPTS-232 | Gate: run only what the change touches, with targeted tests | in-progress (code on master; timing open) |
| OPTS-235 | Gate: commit tier without tests, run before each commit | in-progress (warm timing open) |
| OPTS-278 | Local CI: green run of the local-ci job on Windows and macOS | in-progress |
| OPTS-083 | Audit the codebase against the coding rules | in-progress |
| OPTS-094 | Move the tests out of src/ into their own tests/ directories | in-progress (batch B1 only) |
| OPTS-096 | Epic: opts-debugger, a development toolkit crate | in-progress (frames and escapes tools) |
| OPTS-061 | Split opts-bevy to make room under its line budget | in-progress (superseded by OPTS-065?) |
| OPTS-062 | Split opts-game to make room under its line budget | in-progress |
| OPTS-027 | M-0124 marked complete with an open item | in-progress (half verified on master) |
| OPTS-191 | Replay format for saved sessions and traffic runs | in-progress (ADR 0071 proposed) |
| OPTS-240 | Owner decision: how allocation counts are taken in benches and tests | backlog (decision 0075 recorded by the agent) |
| OPTS-318 | Epic: replay-driven frame benchmark from the scripted drive | backlog |
| OPTS-326 | Epic: benchmark provenance and replay-driven measurement | backlog |
| OPTS-327 | Epic: chain-cache key from a generator fingerprint | backlog |
| OPTS-328 | Epic: fixtures at run time, so the post-restore touch is not needed | backlog |
| OPTS-331 | Owner decisions from the cross-runtime proposals | backlog |

OPTS-230 (`c2ac1886`) and the macOS gaps (OPTS-198, `0d849987`, `4863f23c`) are done on `master`. The pre-commit evidence path (OPTS-234) and the gate parallelism (OPTS-231) are on `master` through `ce3bcc24`.

### Decisions needed from the owner

- **OPTS-232:** how is the "full-run timing comparison" accepted when full gates are ruled out? Options: one timed full run (option a); change-based timing with the full figure labelled as an estimate (option b, recommended); or drop the criterion (option c).
- **OPTS-235:** accept the commit tier (option a, recommended). It runs the modules 10 to 50 and 70 without tests; the merge check stays full.
- **OPTS-278:** must `local-ci` be green on Windows and macOS before this item closes? Recommended: yes, with option 3 as the fallback if no owner machine is free in the next milestone, and the gap stated in the ticket.
- **OPTS-083, Q1:** fix violations first, or change the rules first? Recommended: fix the violations nobody disputes (for example file-length limits), and wait on Bevy until OPTS-063 is decided.
- **OPTS-094, Q1:** the widening of private items for moved tests. Recommended: keep route A. The rustdoc hiding check was not run for each batch and is unverified.
- **OPTS-061:** close as superseded by OPTS-065, or finish its target? Recommended: close as superseded, unless the owner wants the budget back.
- **OPTS-062:** agree the name and boundary of the shared-types crate (stage 2). Recommended: option (a).
- **OPTS-096:** scope and placement of the debugger crate. Recommended: assign it to the phase that owns development tooling.
- **OPTS-027, Q1:** close the M-0124 acceleration and braking items now, or keep them reopened until M-0101 is evidenced? Recommended: (c), since the tests exist and are green on `master` per the ticket. These have not been run in this report (no cargo here).
- **OPTS-240:** ratify decision 0075 (`stats_alloc` as a dev-dependency, no `unsafe` in OPTS). Recommended: option (a). The crate needs its licence and supply-chain check before it is added.
- **OPTS-331:** three owner answers: whether the post-restore touch rule in CLAUDE.md §1 and §4 may change once OPTS-328 has measured the fix; the budget target; and whether Anima is metered.

### Data or machines needed

- A Windows machine and a macOS machine for OPTS-278. No such run is recorded.
- Node.js and the npm package `gltf-validator` at `2.0.0-dev.3.10`. The package is not pinned in the repository, and the gate skips without it. Pinning it is a separate decision.
- A replay that reproduces the same state hash on three repetitions for each reference map (OPTS-326). Not yet measured.
- A lab machine for the benchmark numbers (OPTS-318, OPTS-327). Build runs must stay one at a time (CLAUDE.md §4).

### Recommended order

1. Decide OPTS-232 (timing) and OPTS-235 (commit tier). Both are small and finish the gate chain.
2. Fix the test-isolation defect in `test_asset_check.py` (its own ticket), and pin the validator version in the repository, so the gate does not depend on a `NODE_PATH` the next agent may not know.
3. Get the Windows and macOS machines for OPTS-278.
4. Continue the test move (OPTS-094) one crate at a time, and close OPTS-061 as superseded if the owner agrees.
5. Ratify decision 0075 (OPTS-240), then take the allocation counts (OPTS-241, a performance item outside parts 6 and 7).
6. Benchmark chain: OPTS-318, then OPTS-326, then OPTS-327 and OPTS-328, and finally the owner decisions of OPTS-331. Do not change CLAUDE.md's touch rule before OPTS-328 has measured the run-time fix.
