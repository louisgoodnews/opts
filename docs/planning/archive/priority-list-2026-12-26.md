# Priority list

Status: 2026-12-26, refreshed from the board of 2026-12-24. Merges go straight to `master` (CLAUDE.md §2);
`integration` is no longer the merge target. Earlier status: 2026-12-01, at the board closeout `c5dfa5f2`. Since 2026-11-24 this covers OPTS-127 stages 0 to 3, M-0153 stop request,
M-0157 breakdowns (electrics slice), OPTS-007, OPTS-008 and OPTS-009 (part), OPTS-100 and OPTS-101 (part), OPTS-128
stages 1 and 2, and the UI test fix. The board ([BOARD.md](../BOARD.md)) keeps the detail;
this page is the order in which the open work should be taken.

## 1. Owner decisions (nothing can move until these are made)

| # | Decision | Options | Recommendation | Source |
| :-- | :--- | :--- | :--- | :--- |
| 1 | ~~Tunnel threshold~~ decided 2026-11-24: keep 15 m; the 95 % recall criterion stays open | (decided) | see M-0115 Notes | [decision](../../src/roadmap/phase-11/M-0115.md) |
| 2 | ~~Loaded-bus minimum margins~~ decided 2026-11-24: at least 25 % less distance in 10 s; at least 20 % longer stop from 50 km/h; 15 % tolerance against m_empty/m_loaded; stored baseline | (decided) | implemented on master (`37f080db`) | [margin tests](../../src/roadmap/phase-12/M-0124.md) |
| 3 | ~~Loaded braking at speed~~ decided 2026-11-24: intended, pinned by a test | (decided) | `37f080db` | M-0124 Notes |
| 4 | ~~Breakdowns (M-0157)~~ decided 2026-11-30: breakdowns are wanted, as a setting that defaults to Off | (decided) | first slice (electrics) merged `a74458ad`; in-game check open | [decision memo](../../src/simulation/breakdowns.md), [M-0157](../../src/roadmap/phase-16/M-0157.md) |
| 5 | ~~OPTS-127 facade cycle~~ decided 2026-11-30: option (a), the lower facade crate `opts-bevy-core`; the rule 4 list does not grow except for that crate | (decided) | stages 0 to 3 merged; rule 4 text unchanged until stage 4 | [OPTS-127](../issues/epics/OPTS-127-epic-direct-bevy-dependencies.md) |
| 6 | ~~Regenerate the golden 1280x720 help and settings references~~ | decided by [0048](../../decisions/0048-golden-screens-1280-regenerated.md): done under [0014](../../decisions/0014-regenerate-1280-help-settings-goldens.md); test to be re-run on the machine | closed | `crates/opts-game/tests/golden_screens/` |
| 7 | ~~OPTS-100 wider OPTS fallback steps~~ | decided by [0049](../../decisions/0049-iss100-wider-fallback-chain-kept.md): the wider chain is kept as a superset; a runtime test comes before any narrowing | closed for now; runtime test open | [OPTS-100](../issues/tasks/OPTS-100-texture-fallback-chain.md) |
| 8 | ~~OPTS-129 roadmap hash rule~~ | closed by [0050](../../decisions/0050-iss129-closed-by-the-roadmap-ratchet.md): extended through the ratchet; `09300cc8` not merged | closed | [OPTS-129](../issues/gaps/OPTS-129-roadmap-x-line-hash.md) |
| 9 | ~~M-0135 vehicle overrides scope~~ | decided by [0051](../../decisions/0051-m0135-excludes-displays-and-ticket-printers.md): displays, computers and printers stay out; they are M-0169 | closed | [OPTS-052](../issues/tasks/OPTS-052-vehicle-component-swaps.md) |
| 10 | ~~Confirmations~~ | decided by [0052](../../decisions/0052-issue-status-and-adr-0016-corrections.md): OPTS-125 and OPTS-108 are on master; ADR-0016 diagram corrected to match the code | closed | [OPTS-109](../issues/epics/OPTS-109-epic-omsi-reader-foundation.md) |

## 2. Open verifications and ready work (take in this order)

1. ~~**`opts-traffic` lane-change test (`lane_change_statistics`).**~~ Checked 2026-12-03 on master `0a700f9b`:
   `cargo test -p opts-traffic --test lane_change_statistics` passes (`one_hundred_seeded_lane_changes_meet_the_gentleness_criteria`,
   0.59 s). The failure recorded in the M-0111 notes (2026-11-25) no longer reproduces. Card: [M-0111](../../src/roadmap/phase-11/M-0111.md).
2. ~~**Control server browser drive-by check (OPTS-002).**~~ Run again 2026-12-03 on master `2283b200` with
   `scripts/ui-checks/iss002-browser-drive-by.sh`: PASS (3 DEBUG refusals of the browser's `ping` before `auth`;
   the raw HTTP line got a parse error; authenticated `auth` and `ping` answered). OPTS-002 closed; see
   [OPTS-002](../issues/bugs/OPTS-002-control-loopback-token.md).
3. **M-0122 graphics: frame times on an idle machine.** The loaded run (`84f608d4`, merged) does not
   separate the bloom settings from the run-to-run spread, and the 16.7 ms criterion is not met.
   Rerun the baseline and bloom off/low/natural/high at fixed quality with the machine idle, before
   judging bloom or AO. Card: [M-0122](../../src/roadmap/phase-12/M-0122.md).
4. **M-0157 breakdowns: in-game check (acceptance 3).** The electrics slice is merged (`a74458ad`) behind a
   default-off setting; the game run is open. Card: [M-0157](../../src/roadmap/phase-16/M-0157.md).
5. **M-0153 stop request: open parts.** The in-game lamp check, the rear-door and baby-switch interlocks
   (script-driven, no host test), and the rear button `door_haltewunsch_2`, which is not routed. Card:
   [M-0153](../../src/roadmap/phase-16/M-0153.md).
6. **OPTS-128 AI buses on the maps: the look and the hover.** Stage 2 (mini map dots with arrows, `ca4f8e64`)
   is merged; the full-size map is a later stage. The look and the hover need a game run. Issue file:
   [OPTS-128](../issues/stories/OPTS-128-feature-ai-buses-on-the-map.md).
7. **M-0152 free-drive boarding: in-game check at a timetabled stop (acceptance 3).** Rule and tests are on
   master; the game run is open. Work item: [OPTS-036](../issues/bugs/OPTS-036-free-drive-boarding.md).
8. **OPTS-127 direct Bevy dependencies: open checks.** Resource registration in a game run and the loading
   pipeline's tuple rebinding in a real world load. Stage 4 (rule 4 text) waits until the exempt crates no
   longer declare `bevy`. Issue file: [OPTS-127](../issues/epics/OPTS-127-epic-direct-bevy-dependencies.md).

Review queue (not ordered here): the reader specs OPTS-110 to OPTS-124 and the other Review items on the board.

## 3. Recently merged (for reference)

- `agent/iss127-stage3` (`c6e6abe4`, merge `a09b6364`, 2026-12-01): eight crates off direct Bevy; stages 0 to 3
  of OPTS-127 are now on master (stage 0 and 1 `3a0de5ab`, stage 2 `41b5cab6`).
- `agent/m0153-stop-request` (`7b945eb4`, 2026-12-01): the stop request is latched from riders with one stop to
  go; M-0153 stays In Progress for the open parts (item 5 above).
- `agent/m0157-breakdowns` (`a74458ad`, 2026-12-01): electrics breakdown model, flag bridge and repair behind a
  default-off setting.
- `23568fea` (2026-12-01): `check_write` refuses a symlink target (OPTS-007) and the save `map_folder` and bus
  paths are checked (OPTS-008); OPTS-009 is partly done (helper only).
- `dfc7c169` (2026-12-01): the texture fallback chain and bump-map binding (OPTS-100, OPTS-101, partly done; not
  yet verified in game).
- `agent/iss128-buses` (`caf982db`, 2026-11-30 and `ca4f8e64`, 2026-12-01): the scheduled AI bus data, then the
  mini map dots (OPTS-128, stages 1 and 2).
- `agent/fix-headtrack-ui-tests` (`68637026`, 2026-12-01): the screen test app adds `HeadTrackPlugin`, as the real
  app does.
- `dfe21b24` (2026-11-24): the on-screen F12 refuel refusal toast check passed while
  moving and refuel passed while stopped ([record](../../dev/ui-checks/2026-11-24-f12-refuel-toast.md)).
- Fails-on-parent and logged-skip rules in the Definition of Done (`95eb2275`, 2026-11-24, OPTS-022, OPTS-023).
  The parent-commit run of `trailer_front_live.rs` could not be recorded: that test file is introduced by the
  fix itself. See the board's changelog.
- Rail trailer exhaust rule (`6fb458e7`, `22272ae4`, 2026-11-24, recorded 2026-11-29): the rail trailer
  exhaust outlet, formerly section 2 item 1. In-game check and the real head's emitter stay open.
- `agent/gui-keyboard-flaky` (`706e25d5`): the combobox pick no longer depends on the order of the
  focus and activation systems; the combobox tests moved to `keyboard_combobox.rs`.
- `agent/m0123-feedback` (`438d4d2c`): a refused refuel shows a toast on F12 and sets `refused` in the
  `vehicle.fuel` answer (protocol 1.37.0); removal checks recorded.
- `agent/m0122-run` (`84f608d4`): the M-0122 frame-time measurement note.
- `agent/iss038-verify` (`d43c1cf5`): the trailer's exhaust emitter is read when its variables are
  named `auspuff`, the German for exhaust pipe.

## 4. Operations

- The main checkout's `target/` was cleared on the owner's instruction (2026-11-24). `/home` had
  about 36 GB free afterwards. Agents build in the scratch disk, `/home/louisgoodnews/nvme2n1/Dokumente/opts-scratch/target-featuregap`.
- Shared build artefacts can be stale across worktrees. If a test reports an old value (for example
  an old protocol version), touch its sources and rebuild before concluding anything.
- Timing-sensitive tests (the settings frame-time check) can fail under load. Rerun before treating a
  failure as real.
- Worktrees: closed (OPTS-024, 2026-12-21; decision [0039](../../decisions/0039-worktree-decisions-iss-024.md)).
  The owner still decides the staged `agent/roadmap-038` tree named in 0039, if it exists.
