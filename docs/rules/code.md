# General code rules

For source code in any language, scripts included. The full text with examples is in
[standards.md](../src/contributing/standards.md), part 1. Rust rules are in [rust.md](rust.md).

## Clarity

- A name MUST say what a thing is or does. Functions are verb phrases, booleans read as predicates, and units
  belong in the name (`speed_mps`).
- Comments MUST explain why, not what. A wrong comment is a defect.
- Commented-out code and dead code MUST NOT be committed. Git keeps the history.

## Correctness

- Errors MUST NOT be ignored silently. Handle them, return them, or say why they are safe to drop.
- Input from outside the program is checked where it enters. A malformed OMSI file is logged and skipped,
  never a crash.
- Numbers and strings with a meaning SHOULD be named constants.

## Simplicity

- Write the simplest code that solves the problem now. Do not build for hypothetical needs.
- Do not refactor while implementing a feature: note a structural problem on the
  [board](../planning/BOARD.md). It belongs to the refactoring cycle
  ([P-1015](../dev/prompts/process/P-1015-refactoring-cycle.md)).

## Performance

- Measure before optimising. A performance change comes with a measurement taken by the
  [measurement protocol](../src/architecture/performance-measurement-protocol.md).
- No blocking work on the main thread (standards 3.13).

## Scripts

- Scripts in `scripts/` use the Python standard library, run on Linux, macOS and Windows where the local CI
  calls them, and have a test `scripts/test_<name>.py`. The module `30-script-tests` runs those tests. *(script)*
- Temporary files never go to `/tmp` (CLAUDE.md section 3).
