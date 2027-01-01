# Testing rules

## What must be tested

- New behaviour has tests: the normal case, the error case, and for a parser also truncated, invalid and
  mismatching input (standards 3.10).
- A fix MUST have a test that fails on the parent commit of the fix. Record the failure and its assertion text
  in the commit body or the issue (Definition of Done 10).
- Tests check behaviour, not implementation details (standards 1.9).
- Scripts have tests too ([code.md](code.md#scripts)).

## Where tests live

| Test | Place |
| :--- | :--- |
| Unit test | In `<module>/tests/*.rs` next to the module, declared as `#[cfg(test)] #[path = "..."] mod tests;` (decision [0094](../decisions/0094-unit-tests-in-module-tests-folder.md)) |
| Integration test | The crate's `tests/` folder |
| Doc test | The rustdoc of the item |
| Script test | `scripts/test_<name>.py` |

The template's rule of a `tests/` folder in every module is adopted (decision 0094); 0059 D3 is superseded in that point.

- A test that needs a temporary folder uses `env!("CARGO_TARGET_TMPDIR")` with `tempfile::tempdir_in(...)`,
  never the system temp folder (CLAUDE.md section 3).
- Fixtures are self-made. OMSI assets are never committed ([agents.md](agents.md#clean-room)).

## Which checks run when

| When | Command | Decides |
| :--- | :--- | :--- |
| While working | `python scripts/local_ci.py --fast` | nothing; it compiles nothing |
| Before a commit that will be merged | `python scripts/local_ci.py --changed --tier commit` | nothing; it compiles the tests and runs none |
| Code change, before the merge | `python3 scripts/queue/queue.py add` (entry, no compile) | nothing; the batch run decides |
| Every 250 open entries | `python3 scripts/queue/queue.py batch`, run under the build lock | the batch run on `master` (CLAUDE.md section 4, [docs/queue/README.md](../queue/README.md)) |

- The rules for these commands are in CLAUDE.md section 4; the modules are in
  [scripts/ci/README.md](../../scripts/ci/README.md).
- "Tests pass" is a claim until the exit code was read. Name every `SKIP` line: a skipped module checked nothing.
- A check MUST NOT be weakened, disabled or skipped to make it pass. If a gate is skipped for a real reason,
  the commit body says so and the check is run by hand (Definition of Done 11).
- Only one build runs on the machine at a time: [BUILDS.md](../agents/BUILDS.md).
