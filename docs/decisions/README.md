# Decisions

Every decision taken on the OPTS work is recorded here, one file per decision, with
its status, its date, who decided it, the options that were considered and why the
chosen one was taken. A decision that changes an earlier one supersedes it (the old
file stays, with its status updated and a link to the new one).

## Template

Copy [docs/templates/decision.md](../templates/decision.md), take the next free number, and add a row to the index.

## Index

| No. | Date | Decision | Status |
| :--- | :--- | :--- | :--- |
| [0001](0001-repair-build-before-fmt.md) | 2026-12-01 | Repair clippy, test targets and fmt on integration in one change, not with exceptions | decided |
| [0002](0002-iss127-lower-facade.md) | 2026-11-30 | OPTS-127: lower facade crate opts-bevy-core (owner option a), decision 1 amended once | decided |
| [0003](0003-iss025-hash-rule-board-only.md) | 2026-11-30 | OPTS-025: the hash rule stays on the board; roadmap extension deferred to OPTS-129 | decided |
| [0004](0004-m0157-breakdowns-electrics.md) | 2026-11-30 | M-0157: breakdowns wanted, default off, electrics as the first failure class | decided |
| [0005](0005-iss101-bump-maps.md) | 2026-12-01 | OPTS-101: bump-map loading is built inside OPTS-101 | decided |
| [0006](0006-omsi-uses-ratchet-raised.md) | 2026-12-02 | OMSI-use ratchet raised to 136 (opts-bevy) and 15 (opts-traffic) | decided |
| [0007](0007-lane-change-resume-rule.md) | 2026-12-01 | Lane change: a resume rule for slow changers; the spec criteria are kept | decided |
| [0008](0008-iss010-licences-and-rusqlite.md) | 2026-12-01 | OPTS-010: bundle the font licence texts; migrate rusqlite now | decided |
| [0009](0009-merge-flow-master.md) | 2026-12-01 | Merges go straight to master from now on | decided |
| [0010](0010-iss128-map-defaults.md) | 2026-11-30 | OPTS-128: default answers to the owner questions Q4 to Q7 | decided, owner confirmation pending |
| [0011](0011-m0156-cash-desk-scope.md) | 2026-12-01 | M-0156 covers the cash desk with a flat fare; stop-dependent fares stay in M-0170 | decided |
| [0012](0012-maincamera-reflect-removed.md) | 2026-12-01 | MainCamera keeps its Reflect removal | decided |
| [0013](0013-depot-places-from-map-objects.md) | 2026-12-01 | Depot places come from placed map objects carrying the `[depot]` flag | decided, corpus check pending |
| [0014](0014-regenerate-1280-help-settings-goldens.md) | 2026-12-01 | Regenerate the 1280x720 help and settings goldens after diff review | decided |
| [0015](0015-holidays-deferred-in-day-rule.md) | 2026-12-01 | Holidays are not applied to the timetable day rule yet | decided |
| [0016](0016-timing-tests-rerun-before-commit.md) | 2026-12-01 | A slice waits for green timing tests; they are rerun at low load before any commit | decided |
| [0017](0017-settings-vehicle-tab-golden-update.md) | 2026-12-01 | The settings Vehicle tab is intended; its golden is updated | decided |
| [0018](0018-disabled-reset-cue-restored.md) | 2026-12-01 | The disabled Reset cue is restored; the contrast fix stays | decided |
| [0020](0020-m0159-voices-runtime-reference.md) | 2026-12-01 | Passenger greetings reference the user's own installed voice files at runtime | decided |
| [0021](0021-iss002-headless-firefox.md) | 2026-12-01 | The OPTS-002 browser check uses headless Firefox, not Playwright | decided |
| [0022](0022-logger-accepts-directive-lists.md) | 2026-12-01 | The logger accepts per-target directive lists; the OPTS-002 check asserts its level took effect | decided |
| [0023](0023-depot-places-read-not-wired.md) | 2026-12-01 | Depot places are read from [depot] objects but do not drive wash or tanking yet | decided |
| [0024](0024-accept-goldens-for-disabled-label-fix.md) | 2026-12-01 | The disabled text-label fix may update every golden it changes, once each diff is shown to be only that change | decided |
| [0025](0025-golden-harness-pins-the-clock.md) | 2026-12-01 | The golden harness pins the clock; plan goldens are not regenerated for the clock | decided |
| [0026](0026-iss010-closed-known-failures-tracked.md) | 2026-12-01 | OPTS-010 is closed; the known gate failures stay on their own items | decided |
| [0027](0027-iss002-closed-after-logger-fix.md) | 2026-12-01 | OPTS-002 is closed after the browser drive-by passed on the logger fix | decided |
| [0028](0028-m0156-change-rule.md) | 2026-12-01 | M-0156 uses an OPTS tender and change rule until the OMSI rule is known | decided |
| [0029](0029-m0159-voice-rule.md) | 2026-12-01 | The greeting clip is the lowest hello of the first voice folder; a tone cue otherwise | decided |
| [0030](0030-opts-gui-test-support-feature.md) | 2026-12-02 | opts-gui's test helpers move behind a test-support feature, not into a new crate | decided |
| [0031](0031-depot-filter-onlyeditor-and-crossings.md) | 2026-12-02 | The depot-place filter drops editor-only dummies and crossing objects | decided |
| [0032](0032-roadmap-hash-ratchet.md) | 2026-12-02 | The commit-hash rule extends to the roadmap as a ratchet, then is backfilled per milestone | decided |
| [0033](0033-bus-stop-definition.md) | 2026-12-02 | A bus stop is a station id that a placed [busstop] object carries (Q-T08) | decided |
| [0034](0034-depot-groups-top-category.md) | 2026-12-02 | The depot filter matches [groups] on the top category only | decided |
| [0035](0035-m0170-bystops-only.md) | 2026-12-02 | M-0170 builds stop-dependent fares by stops only; zone fares are not built | decided |
| [0036](0036-roadmap-baseline-categories.md) | 2026-12-02 | How the remaining 946 unhashed roadmap lines are closed | decided |
| [0037](0037-worktree-cleanup-merged-clean-only.md) | 2026-12-02 | Worktree cleanup removes only merged and clean worktrees and their branch references | decided |
| [0038](0038-roadmap-baseline-remaining-27.md) | 2026-12-02 | How the remaining 27 unhashed roadmap lines are closed | decided |
| [0039](0039-worktree-decisions-iss-024.md) | 2026-12-02 | Worktree decisions for OPTS-024: merged and clean worktrees removed, the rest kept with reasons | decided |
| [0040](0040-catalogue-locked-first-run.md) | 2026-12-02 | The catalogue "database is locked" at first run is a concurrent writer; no instance guard; the missing driver profile was a consequence (fixed) | decided |
| [0041](0041-missing-texture-texchange-masters.md) | 2026-12-02 | The "texture not found" errors at the player's tile name texchange masters (an OPTS gap, OPTS-130) and one absent band texture | decided |
| [0042](0042-dirty-worktrees-iss-024.md) | 2026-12-02 | Dirty worktrees after the OPTS-024 cleanup: clean ones removed, the iss033 tree archived, the rest kept where the pre-commit hook refuses the archive | decided |
| [0043](0043-stop-display-next-departures.md) | 2026-12-02 | A bus stop's display shows the next departures from the timetable | decided |
| [0044](0044-catalogue-open-retry-notice.md) | 2026-12-02 | A locked catalogue is retried twice at startup (about 11 s), then the player gets a notice | decided |
| [0046](0046-texchange-default-entry.md) | 2026-12-02 | A texchange master with no variable value in scope shows its first entry; masters resolve to their default entry | decided |
| [0047](0047-m0122-aa-ao-and-reference-targets.md) | 2026-12-03 | M-0122: MSAA 4x stays the anti-aliasing default (smaa and off as options; the setting's Off is msaa4); AO only with a non-MSAA anti-aliasing mode; starting targets for the image checks | decided |
| [0048](0048-golden-screens-1280-regenerated.md) | 2026-12-03 | The 1280x720 help and settings goldens are treated as regenerated (0014); the golden test is re-run before any further change | decided |
| [0049](0049-iss100-wider-fallback-chain-kept.md) | 2026-12-03 | The wider texture fallback chain stays as an OPTS superset; no narrowing until a runtime test shows what OMSI does | decided |
| [0050](0050-iss129-closed-by-the-roadmap-ratchet.md) | 2026-12-03 | OPTS-129 is closed as extended through the roadmap hash ratchet; the parallel rule in 09300cc8 is not merged | decided |
| [0051](0051-m0135-excludes-displays-and-ticket-printers.md) | 2026-12-03 | Displays, on-board computers and ticket printers stay out of M-0135; they are the separate proposed milestone M-0169 | decided |
| [0052](0052-issue-status-and-adr-0016-corrections.md) | 2026-12-03 | Stale issue status lines are corrected to master; ADR-0016's diagram is redrawn to match the code | decided |
| [0053](0053-shared-build-directory-on-nvme-scratch.md) | 2026-12-05 | Shared build directory for the batch deployment | accepted |
| [0054](0054-hybrid-agent-process-on-the-existing-board.md) | 2026-12-05 | Agent process: the starter contract on the existing board | accepted |
| [0055](0055-native-input-boundary-for-traffic-and-sim.md) | 2026-12-05 | Traffic and simulation take plain inputs; the composition root converts from OMSI | accepted |
| [0056](0056-m0180-omsi-scan-behind-the-importer.md) | 2026-12-05 | opts-catalogue reads native records; the OMSI scan moves behind opts-importer | accepted |
| [0057](0057-m0032-scope-narrowed-to-the-swap-and-the-boundary.md) | 2026-12-05 | M-0032 scope narrowed to the material swap and the discovery boundary | accepted |
| [0058](0058-iss152-d4-standard-crate-dependencies.md) | 2026-12-09 | OPTS-152 D4: keep tracing and std-only debugging, add clap_complete (1 new crate) | accepted |
| [0059](0059-template-alignment-decisions.md) | 2026-12-09 | Five decisions for aligning OPTS with the template project (D1 to D5) | accepted |
| [0061](0061-iss153-rail-groups-on-their-own-track.md) | 2026-12-09 | OPTS-153: a rail AI vehicle runs only on the track of its own group (owner decision; unscheduled AI not verified) | decided |
| [0062](0062-editor-s1-start-and-loader-home.md) | 2026-12-09 | Editor S1 starts now (amends ADR-0060 §4); the world loader stays in `opts-world-load`; reporting-modal target open | decided (2), pending (3) |
| [0063](0063-editor-element-ids.md) | 2026-12-09 | Editor element IDs: UUIDs for new splines, integer IDs for OMSI codes (1 to i64::MAX), one ID space, next free ID stored in the manifest | decided |
| [0064](0064-iss150-exhaust-smoke-look.md) | 2026-12-10 | Exhaust smoke look for OPTS-150: soft generated billboard, shape kept by the cap and emission rate; options and owner decisions in the record | proposed |
| [0070](0070-determinism-rules.md) | 2026-12-13 | Determinism rules for order and float paths (M-0184): the rules page as binding for N2 and C5; owner answers recorded | accepted |
| [0071](0071-replay-format.md) | 2026-12-13 | Replay format for saved sessions and traffic runs (OPTS-191): input log with keyframes recommended; first scope traffic only | proposed |
| [0074](0074-worktree-merge-flow.md) | 2026-12-27 | Agents merge their worktree branches locally after the full gate; no pull requests (supersedes 0009) | accepted |
| [0075](0075-counting-allocator-via-stats-alloc.md) | 2026-12-27 | Allocation counts use `stats_alloc` as a dev-dependency, no OPTS `unsafe`; also records the OPTS-182 owner exception (OPTS-240) | accepted |
| [0076](0076-integer-float-strict.md) | 2026-12-27 | `int` and `float` do not mix; script authors write `2.0` (OPTS-221, OPTS-246) | accepted |
| [0077](0077-pre-commit-hook-not-installed.md) | 2026-12-27 | The git pre-commit hook is not installed; its rule is removed from CLAUDE.md and CONTRIBUTING.md (OPTS-245) | accepted |
| [0078](0078-iss044-collision-first-step-scope.md) | 2026-12-27 | OPTS-044: the collision first step is contact events and the chain test; pedestrians and crash poles are out | accepted |
| [0079](0079-iss045-trackir-via-opentrack-udp.md) | 2026-12-27 | OPTS-045: head tracking is in scope, through an opentrack UDP receiver; no native TrackIR SDK in the first version | accepted |
| [0080](0080-iss047-career-first-slice-money-after-m0156.md) | 2026-12-27 | OPTS-047: career is in scope; the first slice is the money part and waits for M-0156 | accepted |
| [0081](0081-iss049-gamepad-wheel-in-m0035-desk-after-iss045.md) | 2026-12-27 | OPTS-049: gamepad and wheel belong to M-0035; the driver's desk follows OPTS-045 and uses the action registry | accepted |
| [0082](0082-iss051-manual-sharing-with-static-index.md) | 2026-12-27 | OPTS-051: the first version of community sharing is manual files plus a static index; nothing is hosted | accepted |
| [0083](0083-iss052-component-swaps-stay-in-m0169.md) | 2026-12-27 | OPTS-052: component swaps stay in their own milestone M-0169, which builds on M-0135 without changing it | accepted |
| [0084](0084-iss054-roaming-services-from-group-lists-no-global-cfg-switch.md) | 2026-12-27 | OPTS-054: roaming services follow the map's group lists and density, with no switch in global.cfg; the siren priority stays in M-0049 | accepted |
| [0085](0085-iss143-one-facade-near-the-route.md) | 2026-12-27 | OPTS-143: the glass facade check uses one facade near the bus route, with and without AO | accepted |
| [0086](0086-iss194-tempomat-from-20-kmh-on-key-k.md) | 2026-12-27 | OPTS-194: the tempomat holds speed from 20 km/h, is cancelled by brake, throttle, second press or neutral, and uses key K | accepted |
| [0087](0087-iss195-lane-hint-centre-line-player-only.md) | 2026-12-27 | OPTS-195: the lane-keeping assistant is a hint only, measured to the centre line of the path, for the player's bus only, from 20 km/h, on key I | accepted |
| [0088](0088-iss196-greeting-distance-is-spatial.md) | 2026-12-27 | OPTS-196: the greeting's "distance" is spatial, with a 1 m reference and a 41 m maximum; the voice licence and the game run stay open | accepted |
| [0089](0089-gate-change-based-selection.md) | 2026-12-27 | The merge check runs what the change touches; no full gate; commit tier and hook evidence (supersedes the full gate of 0074) | accepted |
| [0090](0090-gate-shared-crate-threshold-40.md) | 2026-12-27 | A crate with 40 or more dependents is shared (was 30): a change to it runs the whole workspace; measured at 10 to 60 | accepted |
| [0091](0091-gate-commit-tier-compiles-tests-merge-runs-them.md) | 2026-12-27 | The commit tier compiles test binaries and runs none; the merge check runs every test of the changed crates | accepted |
| [0092](0092-gate-os-all-for-cfg-and-manifest.md) | 2026-12-27 | A cfg naming an operating system (also in any, all, not) or a manifest change runs `--os all` in the merge check | accepted |
| [0093](0093-template-structure-adopted.md) | 2026-12-31 | The template's folder structure is adopted with OPTS's own rules: `docs/planning/`, `docs/rules/`, generated issue views; the board stays hand-written (supersedes 0059 D4 in part) | accepted |
| [0094](0094-unit-tests-in-module-tests-folder.md) | 2027-01-01 | Unit tests live in `<module>/tests/*.rs` | accepted |
| [0095](0095-owner-decisions-2027-01-02-formats-and-evidence.md) | 2027-01-02 | Owner decisions accepted in advance: evidence tags, formats and readers | accepted |
| [0096](0096-owner-decisions-2027-01-02-performance.md) | 2027-01-02 | Owner decisions accepted in advance: performance | accepted |
| [0097](0097-owner-decisions-2027-01-02-anima-editor-and-assets.md) | 2027-01-02 | Owner decisions accepted in advance: Anima, editor and asset tools | accepted |
| [0098](0098-owner-decisions-2027-01-02-crates-gates-and-process.md) | 2027-01-02 | Owner decisions accepted in advance: crates, gates and process | accepted |
| [0099](0099-owner-decisions-2027-01-02-game-vehicles-and-content.md) | 2027-01-02 | Owner decisions accepted in advance: game, vehicles and content | accepted |
| [0100](0100-owner-decisions-round-2-2027-01-02.md) | 2027-01-02 | Owner decisions, round 2: multiplayer, career, milestones and language points | accepted |
| [0101](0101-anima-bus-tram-scope-owner-answers-2027-01-02.md) | 2027-01-02 | Anima bus and tram scope, owner answers | accepted |
| [0102](0102-electric-drive-first-hybrid-bus.md) | 2027-01-02 | Electric drive of the first hybrid bus: new crate `opts-sim-powertrain`, physical motor and battery model, slices (OPTS-363) | accepted |

The architecture decision records of `docs/src/adr/` (ADR-0001 to ADR-0016, ADR-0059 and ADR-0060) use their own number space. The same number may appear in both places; the folder tells which one is meant.
