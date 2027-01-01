# OPTS-221 hand-back: checker for the OPTS scripting language

| Field | Value |
| :--- | :--- |
| **Issue** | [OPTS-221](../../planning/issues/tasks/OPTS-221-checker-static-types-with-inference-object-kind-ownership-declared-out.md) (strategy T2, [219-strategy.md](opts-scripting/219-strategy.md) section 5) |
| **Milestone** | [M-0202](../../src/roadmap/phase-22/M-0202.md) |
| **Branch** | `agent/iss221-checker` (from `origin/master` 950a43d7; OPTS-220 `f14ab98b` is an ancestor) |
| **Commits** | `9f3693d9` start bookkeeping; `11d04e13` the checker; plus the bookkeeping commit that marks OPTS-221 done and this report |
| **Pull request** | none. The coordinator said not to open one until the owner confirms the merge flow; `pr-lifecycle` was not run. |
| **Fast gate** | not run (no `pr-lifecycle advance` per the coordinator). |
| **Merged** | yes. Merged into `master` by `201260ec` (merge of `origin/agent/iss221-checker`, 2026-12-27). The strict int/float follow-up is `2bdbcae8` on `master`. |

## What was built

`opts_script_lang::check(file, &script)` in `crates/opts-script-lang/src/check/`:

- **Static types with inference.** `int`, `float`, `bool`, `string`, and quantities `kmh`, `m`, `s`, `EUR`. An unannotated `let` takes its value's type. `int` widens to `float`; no other implicit conversion.
- **Object-kind ownership.** Every host name is owned by a script kind (vehicle, person, object, or all). A name owned by another kind gives `C004`.
- **Declared outputs.** A script may assign only host fields marked writable for its kind. Assigning a read-only field gives `C005`. The checker returns the outputs a script writes.
- **Handlers.** A passing script returns its handlers (`spawn`, `tick`) in source order. A duplicate handler gives `C008`.
- Diagnostics use the existing `Diagnostic` (file, line, column, severity, code, message), with new codes `C001` to `C008` (`src/diagnostic.rs`).

Documentation: [docs/src/scripting/checker.md](../../src/scripting/checker.md) (author-facing codes, types, kinds; developer-facing module layout, how to add a host name or code), linked from `docs/src/SUMMARY.md`.

## Acceptance A1 (strategy section 3)

> A1 Check: a valid object script checks and its declared handlers are listed. A host call that the object kind does not own gives a diagnostic with file, line, column and code.

Met by these tests in `crates/opts-script-lang/tests/check_fixtures.rs`:

- `acceptance_a1_lamp_checks_and_lists_its_handlers`: `object_lamp.script` checks; handlers `spawn`, `tick`; output `lit`.
- `vehicle_script_declared_as_object_is_rejected_by_ownership`: a vehicle script declared as an object gets only `C004` diagnostics, including `board_next`.
- `every_bad_check_fixture_gets_its_code_at_its_position`: nine bad fixtures under `tests/fixtures/check/`, one per code family, each checked for code, line, column and file.
- `good_scripts_pass_under_their_own_kind`: the person and vehicle good fixtures pass under their own kinds.

## Gates actually run (this worktree, crate only)

Owner instruction: no full gate; test only the crate changed.

| Check | Result |
| :--- | :--- |
| `cargo test -p opts-script-lang --no-fail-fast` | exit 0. Lib 0, `bad_fixtures` 2, `check_fixtures` 5, `good_fixtures` 5, doc-tests 1. All pass. |
| `cargo clippy -p opts-script-lang --all-targets -- -D warnings` | exit 0, no warnings. |
| `RUSTDOCFLAGS=-D warnings cargo doc -p opts-script-lang --no-deps` | exit 0. |
| `scripts/structure_audit.py check crates/opts-script-lang` | 0 files over 150 LOC, 0 functions over 80 LOC, 0 regressions. (First run failed on `expr.rs` and `host.rs`; split into `call.rs` and `catalogue.rs`.) |
| `cargo fmt -p opts-script-lang` | applied. |

Not run: `scripts/local-ci.sh`, the full workspace gate, the pre-commit hook (it runs on commit; it was not bypassed), `--os all`. The `cfg`-dependency rule in CLAUDE.md does not apply: no `cfg` code and no dependency change.

## Deviation: lock wrapper

`locked_cargo.py` in the scratchpad takes the build lock correctly, but it sets `cwd` to another worktree (`planning-docs-analysis-4c561f`). A first test run therefore compiled and tested the wrong tree; the new test binary did not run. I did not edit the shared wrapper. I wrote `locked_cargo_iss221.py` in the same scratchpad. It uses the same `scripts/prflow/lock.py` `build_lock` on the same lock file, and runs cargo in this worktree. Every cargo call after that went through it. The coordinator should fix the wrapper's cwd.

## Parent-commit failure

The new test file imports `opts_script_lang::check`, which does not exist on `f14ab98b`, so the test target cannot compile there. I did not run it on the parent; this is from the source. The record is also in the commit body of `11d04e13`.

## Decisions I made (owner may redirect)

1. **int to float widening in arithmetic and comparison.** The OPTS-220 fixture `vehicle_limit.script` has `1.5 - 2`, so strict typing would reject it. I allowed `int` to widen to `float`; there is no other implicit conversion. Quantities need an explicit unit (`self.speed == 0` is rejected; `== 0 kmh` is required).
2. **Quantity rules.** Same-unit `+`, `-`, comparison; scaling by a number; `kmh / kmh` gives a `float`. `%` on `int` only.
3. **Host catalogue as a stand-in.** `check/catalogue.rs` lists the names and owners for the slice (lamp, vehicle, person fixtures). The real per-object manifest of declared outputs and inputs belongs to OPTS-223. The names for vehicle and person (`board_next`, `walk_toward`, `world.nearest`, `position`) are placeholders taken from the fixtures, not a designed surface.
4. **Untyped host values.** `world.nearest` and `self.position` return or hold an unchecked type (`Ty::Unknown`), accepted everywhere. A typed `Option` handle is not in the slice.
5. **Error codes C001 to C008** are new and stable from this change.

## What is left for A1 and the wider strategy

- **Nothing blocks A1 as written.** Its acceptance is met by the tests above.
- **Owner decisions needed:** whether `int` to `float` widening is acceptable (decision 1); the final host surface for vehicle and person (decision 3, depends on OPTS-223).
- **Not done, by design of this slice:** `match`, `emit`, events and extension commands (already rejected by the parser as `P003`); runtime faults, the instruction budget and determinism (OPTS-222 and later); the editor problems list (OPTS-224 and later); the manifest (OPTS-223).
- **Not verified:** the checker has not run on real OPTS game scripts; it runs on the slice fixtures only.

## Items not finished

- Fast gate (`pr-lifecycle advance`): not run, per the coordinator's instruction.
- Merge into `master`: done in `201260ec` (2026-12-27). Corrected 2026-12-31 under OPTS-249; this section was stale.
- Local CI modules `36`, `38`, `39` (strategy section 3): not part of T2; not added.
- Lock wrapper `cwd` fix: owner or coordinator action (see Deviation).
