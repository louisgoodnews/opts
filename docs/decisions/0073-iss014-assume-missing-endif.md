# 0073: OPTS-014: OPTS assumes the missing `{endif}` of the HH109 battery toggle

- **Status:** accepted
- **Date:** 2026-12-21
- **Decided by:** the project owner, who could not check the game's behaviour on a local machine and judged the unclosed `{if}` a bug of the bus's developer
- **Scope:** OPTS-014 (milestone M-0160); the script compiler `crates/opts-sim/src/script/compiler/control.rs` and the tests `crates/opts-sim/tests/script_vm/unclosed_if.rs`
- **Supersedes:** none

## Context

The battery toggle trigger in four HH109 `cockpit.osc` files opens an `{if}` that has an `{else}` and no `{endif}` (parser lines in OPTS-014). The owner does not edit the game's files: Steam's file verification would restore the original, so an edit would not last.

## Decision

OPTS treats an `{if}` that is still open at the end of its block as closed at that end, with the `{else}` as the else branch. That is the behaviour the compiler already had; this decision makes it the rule for these scripts and pins it with tests. The warning stays, so the file is still reported.

The off press therefore runs the `{else}` branch and zeroes the busbar. Tests: `script_vm::unclosed_if` (the off branch, the on branch, and the warning).

## Consequences

- The four HH109 vehicles get the off branch OPTS assumes. If the bus developer's intent is different, the tests will need to change with the decision.
- Nothing in the game's files is changed.
- The real script's off behaviour is still not observed in a game run.
