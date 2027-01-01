# OPTS-094 test move plan

Status: planning only. No file has been moved. Owner decisions: [OPTS-094](../../planning/issues/tasks/OPTS-094-move-in-source-tests-to-tests-dirs.md)
(2026-12-21). Measured at commit `23ee0091` (base of `agent/iss094-plan`).

## 1. Inventory

Grep used (run from the repository root, `crates/*/src` only):

- files with a cfg(test) gate: `rg -l '#\[cfg\(test\)\]' crates/*/src --glob '*.rs' | wc -l`
- sibling `tests.rs` files: `find crates/*/src -name tests.rs | wc -l`
- test module declarations (`mod x;` after a cfg(test) gate, multi-line rg with `--count-matches`): 408
- inline test modules (`mod x {` after a cfg(test) gate, same method): 162
- all cfg(test) gate lines, `rg -o '#\[cfg\(test\)\]' crates/*/src | wc -l`: 626. The remaining
  56 gate non-module items (`use`, `fn`, `impl`) and stay in `src/`.

| Totals | Value | Note |
| :--- | ---: | :--- |
| Crates with a cfg(test) gate in `src/` | 61 of 131 | 70 crates have none |
| Source files with a cfg(test) gate | 546 | |
| Sibling `tests.rs` files | 355 | OPTS-094 says 362; the tree now has 355 |
| Test `mod x;` declarations | 408 | includes 13 `#[path]` test files |
| Inline test modules | 162 | |

Four crates named in OPTS-094 are already done, not pending: `opts-light-quality`,
`opts-spatial-zones`, `opts-sim-passengers` have no cfg(test) gate left in `src/`, and their tests sit in
`tests/` (commits `667ee978`, `cd98f622`, `79e6c4b2`). `opts-traffic` and `opts-traffic-lanes`
are partly done (commits `48eb812d`, `8fd653b4`); `opts-traffic` still has `src/agent.rs:242 mod tests;`.
The OPTS-094 figures (2,394 of 6,103 lines in `opts-traffic`) predate the splits and are stale.

## 2. Batch order

Batch = one crate, as the owner asked (one crate at a time). Crates are ordered by number of
gated source files, smallest first, and grouped in tiers. Within a tier the order is by crate name.
Counts are gated source files per batch; per-crate counts are in the scratch file
`/home/user/opts-scratch/iss094/percrate.txt`, from `percrate.sh` in the same folder.

| Batch (files per crate) | Crates | Gated files | tests.rs | Inline mods |
| :--- | ---: | ---: | ---: | ---: |
| B1 (1 file) | 31 | 31 | 24 | 7 |
| B2 (2 files) | 11 | 22 | 13 | 9 |
| B3 (3-5 files) | 6 | 26 | 17 | 4 |
| B4 (6-15 files) | 6 | 70 | 44 | 26 |
| B5 (16-125 files) | 7 | 397 | 257 | 116 |
| Total | 61 | 546 | 355 | 162 |

Crates per tier, in move order:

- B1: opts-attachments, opts-audio-curves, opts-bevy-ground, opts-bevy-season, opts-car-following,
  opts-collision, opts-consist-plan, opts-debounce, opts-edit, opts-fleet-number, opts-ground-height,
  opts-mesh-dir, opts-omsi-scan, opts-omsi-sound, opts-omsi-timetable, opts-omsi-weather, opts-repaints,
  opts-road-surf, opts-scene-trace, opts-script-canvas, opts-settings-io, opts-shell-calendar,
  opts-signals, opts-tile-loading, opts-traffic, opts-traffic-lanes, opts-traffic-weather, opts-vdf,
  opts-vehicle-script-texture, opts-vehicle-traits, **opts-wav** (first)
- B2: opts-audio, opts-bevy-bus-stops, opts-debugging, opts-exhaust, opts-logging, opts-shell-nav,
  opts-sim-rail, opts-steam, opts-stream-budget, opts-tools, opts-traffic-schedule
- B3: opts-types, opts-model, opts-sim-pedestrian, opts-catalogue, opts-l10n, opts-omsi-scenery
- B4: opts-hardware, opts-omsi-vehicles, opts-omsi-map, opts-omsi-text, opts-omsi-binary, opts-benchmark
- B5 (16-125 files): opts-cli, opts-sim, opts-importer, opts-world-load, opts-gui, opts-bevy, opts-game

## 3. First batch: opts-wav

`crates/opts-wav` has one gated module, `src/lib.rs:144-145 #[cfg(test)] mod tests;`, and one file,
`src/tests.rs` (108 lines, 6 tests). The move is `git mv crates/opts-wav/src/tests.rs crates/opts-wav/tests/decode.rs`,
with `use super::*;` (line 2 of tests.rs) changed to `use opts_wav::*;`, and the two lib.rs lines removed.

Private items needed by the tests: **none**. Reading each test body, the test uses only public
items: `decode` (`lib.rs:78`), `Wav` with pub fields `channels`, `sample_rate`, `samples` (`lib.rs:12-18`),
`Wav::seconds` (`lib.rs:24`), and `WavError` with `NotRiff`, `NoData`, `Unsupported { tag, bits }`
(`lib.rs:34-48`). The private helpers `u16_at` and `u32_at` (`lib.rs:65, 69`) are not used by tests.

So batch B1 starts with **0 widenings**. The widening question is still open for the next
batches, and see section 4.

## 4. Risks

1. **pub(crate) does not reach integration tests (decision needed).** A file under `tests/` is a
   separate crate. It can only see `pub` items. Widening to `pub(crate)`, as OPTS-094 says, will not
   compile for any test that moves to `tests/`. The real choices are: (a) `pub` items, which add public
   API that needs rustdoc (CLAUDE.md section 10) and a semver commitment; (b) a `#[doc(hidden)] pub`
   test-support module behind a cargo feature, enabled by a dev-dependency on the crate itself; or
   (c) keep those few tests unit-level under `src/`. Owner decision needed before any batch with a
   private-item use. Each widening must be listed in OPTS-094 before merge.
2. **Relative `include_str!` paths.** Six `include_str!` calls in `opts-game` tests use paths relative
   to the file (`crates/opts-game/src/settings_screen/info/tests.rs:10,14`,
   `.../scan_status/tests/text_tests.rs:11,15`, `crates/opts-game/src/shell/tests.rs:37,38`). Moving a
   file changes its depth, so these must be rewritten. The 19 files with `include_str!`/`include_bytes!`
   in `src/` need the same check.
3. **Path rewrites conflict with "moved, not edited".** 346 of the 355 sibling files use `super::`, and
   116 use `super::super` or `crate::`. These must become crate paths. OPTS-094 allows `use` rewrites; state it
   in the issue. Earlier commits already changed test bodies (`48eb812d` edited `roads.rs` and
   `geometry.rs`), against the rule.
4. **Environment-dependent tests.** 11 `src/` files use `CARGO_MANIFEST_DIR` and 10 use
   `CARGO_TARGET_TMPDIR` or temp directories. In `tests/` the `CARGO_TARGET_TMPDIR` variable is set
   for integration tests, which helps; CLAUDE.md section 3 still applies.
5. **Ratchets.** `docs/dev/structure-known.txt` and `docs/dev/function-known.txt` contain no test
   paths (grep for `tests`: 0 matches). Moves need no ratchet entries unless a moved file is over the
   150-line rule. About 37 `tests/` files already exceed 150 lines and are not reported, so test files
   look exempt. Confirm after B1 rather than assume.
6. **Budget clause is obsolete.** The crate budget was dropped on 2026-11-27
   (`6780c232`, `docs/dev/crate-budget.txt` removed). The OPTS-094 "budget re-measured and lowered"
   step cannot be done. Update OPTS-094 in the same change (CLAUDE.md section 10).
7. **Baseline audit failure.** `python3 scripts/structure_audit.py check` fails on master before any
   move: `crates/opts-world-load/src/load_job.rs` is 151 lines and not in `structure-known.txt`. Fix or
   record it first, or every batch will report it.
8. **Unverified earlier moves.** Eight OPTS-094 commits (`48eb812d` to `00890c8a`) say
   "Hook skipped: no-build phase, the code is not compiled or tested yet." Run the full gate on them
   before B2.
9. **Build and disk.** The root disk has 1.6 GB free (98% used). The full gate cannot run here. Each
   batch needs `cargo test --workspace --all-features --no-fail-fast` through `cargo-seq.sh`, on a machine
   with room, and then `find crates -name '*.rs' -exec touch {} +` in the other worktrees (CLAUDE.md section 4).

## 5. Next steps

1. Owner decides the widening route (risk 1).
2. Fix the baseline audit failure (risk 7) and verify the 8 earlier commits (risk 8).
3. Run B1 (opts-wav) in a worktree with room; run the gate; record the exit code.
4. Batch by batch, B2 to B5, each crate separately, with its widening list in OPTS-094 before merge.
