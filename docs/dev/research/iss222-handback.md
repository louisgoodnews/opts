# OPTS-222 hand-back: bytecode compiler and VM (T3)

| Field | Value |
| :--- | :--- |
| **Ticket** | [OPTS-222](../../planning/issues/tasks/OPTS-222-bytecode-compiler-and-vm-derived-from-opts-sim-count-based-budget-per.md) |
| **Branch** | `agent/iss222` (from `origin/master` `2ca2dacb`, merged with `origin/master` `1422c373`) |
| **Status** | done for the object slice; the vehicle and person host surface is open (see below) |
| **Strategy** | [219-strategy.md](opts-scripting/219-strategy.md), section 5, item T3; acceptance A2 and A3 |

## Commits

| Hash | What |
| :--- | :--- |
| `5f10ce64` | ticket and board: OPTS-222 started |
| `3537f12e` | feat: bytecode compiler, VM with count budget, per-handler faults, tests, docs page |
| `832124b7` | merge of `origin/master` (`1422c373`), which carries decision 0076 |
| `e75d2932` | fix: VM keeps int and float apart, no widening opcode (decision 0076) |
| `dec4b221` | merge of `origin/master` `58ce7b7c` (decision records 0078 to 0088, ROADMAP copies) |
| (this hand-back) | ticket and board: OPTS-222 done; this file |

## What is done

- `crates/opts-script-lang/src/vm/`: `compile` turns a checked `Script` into a `Program` (init chunk
  for the state `let`s, one hook chunk per `on` block). `Runtime` runs it: `spawn`, `tick`,
  committed `output`, `take_printed`, `take_faults`, `disabled`, `last_instructions`.
- Budget: each handler call may run `budget` instructions. The count is exact: a call with no exit
  runs exactly `budget` instructions, then faults with `Budget(budget)`.
- Buffered writes: a call works on a copy of the state; `self.lit` writes and `print` lines are
  commands applied in order only when the call finishes.
- Faults: division by zero, integer overflow, budget exhaustion, and the decision 0076 mix fault. A
  fault aborts that call, keeps the state and outputs, and records a `RunFault` with entity, file,
  line, column and handler. Three faults in a row disable the handler; a finished call resets the
  count.
- Decision 0076 (accepted on master): no widening. `int` and `float` never meet in one operation;
  an `int` written over a float variable is a fault; `ExpectFloat` faults if a `float` declaration
  is given an `int`. No widening opcode exists.
- Host surface in the VM: object kind only (`ctx.step`, `ctx.dt`, `self.name`, `self.lit`,
  `print`).
- Acceptance: A2 (`vm_run.rs::a_fault_aborts_one_call_and_keeps_the_last_committed_output`,
  `three_faults_in_a_row_disable_the_handler_only`), A3
  (`vm_run.rs::budget_stops_after_exactly_the_count_and_drops_the_writes`: 100 and 101 instructions,
  same count on repeat runs, writes dropped). Also the lamp slice runs (`vm_run.rs`), and the
  decision 0076 and short-circuit cases (`vm_values.rs`).
- Docs: `docs/src/scripting/vm.md` (linked in `docs/src/SUMMARY.md`).
- Files: each source file is under 150 lines of code (counted without blank and comment lines);
  every new module has a `//!` header; every public item has rustdoc.

## Checks run

- `python -I locked_cargo.py test -p opts-script-lang --no-fail-fast`: exit 0, all test binaries
  (unit, bad, buffer, check, good, vm_run, vm_values, doc tests) pass.
- `python -I locked_cargo.py clippy -p opts-script-lang --all-targets -- -D warnings`: exit 0.
- `python scripts/test_local_ci.py`: 18 tests OK on the head before the last merge.
- `python scripts/local_ci.py --only 10-hygiene,20-docs,25-structure,30-script-tests`: pass, 0
  skipped, on `dec4b221` (the merge of `origin/master` `58ce7b7c`). An earlier run on `5f10ce64`
  failed only on a link to this file, which did not exist yet.
- Crate tests and clippy were run on `e75d2932` and are unchanged since: the later commits touch
  only docs and the board.

## Not run

- Every other `scripts/ci/checks` module, including `60-test`, `65-other-os`, `70-rustdoc` and
  `55-check`: not run, as the ticket says (no full gate). `--os all` was not needed: no `cfg` or
  dependency change.
- Tests of other crates: not run (the ticket says test only the changed crate).
- `15-format` (rustfmt) and `50-clippy` in the local CI: not run; `cargo clippy -p
  opts-script-lang` was run by hand instead. Run `cargo fmt --check -p opts-script-lang` before
  the next change if the format module is wanted.
- The git pre-commit hook: not installed in this clone (OPTS-245, decision 0077); the checks above
  were run by hand.

## Open: owner decisions and gaps

1. **Vehicle and person host surface in the VM (stop point).** The checker knows the vehicle and
   person host names, but the VM does not run them. A vehicle or person host item compiles to an
   `Unsupported` diagnostic ("not in the VM host surface yet (OPTS-246)"). The VM side needs the
   typed handles of OPTS-223 (OPTS-246 item 2). Question for the owner: which vehicle and person
   fields and calls must the VM run first, and should they wait for OPTS-223?
2. **Checker still widens (OPTS-221 follow-up of decision 0076).** The checker is unchanged here, as
   the ticket asks. A script the checker accepts with an `int` and `float` mix therefore passes
   `check` and faults at run time with the mix message. The follow-up in OPTS-221 removes the
   checker's widening; until then such scripts are caught only by the VM. `good/vehicle_limit.script`
   has this mix and is not run by the VM tests.
3. **Budget exhaustion counts toward disabling.** The strategy says a count-based budget stops the
   script for the step; it does not say whether that counts as a fault. This hand-back counts it,
   so a script that always exhausts its budget is disabled after three calls. Owner to confirm.
4. **Budget granularity.** The budget applies to each handler call (spawn and tick each have their
   own count). The strategy says "per script per step". With one tick handler per step the two are
   the same; a script with more handlers would need a per-step pool. Owner to confirm.
5. **Not in this ticket:** the command buffer order across scripts (T4, A5), hot reload (A7), the
   determinism test (A4), the run path in `opts-game` (T5), and the `opts-sim` opcode comparison.
   The VM design follows `opts-sim`'s stack machine; no code was copied.

## Process notes

- Scratch files went to the scratchpad folder under `C:/Users/LouisGoodnews/AppData/Local/Temp/claude/s/668761074208/scratchpad/iss222`.
- Cargo ran only through `locked_cargo.py`, one build at a time; the build lock was held by other
  sessions for several minutes at a time.
- No `git stash`, no `--no-verify`, no `gh` commands, no pull request.
