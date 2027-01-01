---
id: OPTS-221
type: task
title: "Checker: static types with inference, object-kind ownership, declared outputs"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0202
epic: null
blocked_by: []
relates_to: []
commits: [11d04e13, 201260ec, 2bdbcae8]
labels: []
created: 2026-12-25
updated: 2026-12-29
---

# OPTS-221: Checker: static types with inference, object-kind ownership, declared outputs

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | done: 11d04e13 (checker), in `master` (through 201260ec); strict `int`/`float` follow-up ([0076](../../../decisions/0076-integer-float-strict.md)) implemented 2026-12-29 in `opts-script-lang` (`ty.rs`, `ops.rs`, `mod.rs`, fixtures, tests, and `docs/src/scripting/checker.md`). Host surface order: below. |
| **Area** | scripting language, runtime, editor |
| **Strategy item** | T2 in [219-strategy.md](../../../dev/research/opts-scripting/219-strategy.md), section 5 |

## Summary

Checker: static types with inference, object-kind ownership, declared outputs. Decisions D1 to D8 of the strategy are accepted (2026-12-25).

## Depends on

- OPTS-220

## Acceptance criteria

- Acceptance A1 of the strategy passes.
- Follows `CLAUDE.md`: agent worktree, every cargo call under `flock /home/user/opts-build.lock`, no attribution in commits.

## Clean-room note

The language is OPTS's own. No OMSI script syntax or text is used (ADR-0002).

## Decisions (2026-12-27, by the agent)

**1. int and float (OPTS-246 item 1): strict, option (b).** Decision [0076](../../../decisions/0076-integer-float-strict.md). Follow-up, in this ticket:
- `crates/opts-script-lang/src/check/ops.rs`: remove the int-float widening in `number_result`, the comparison and the division.
- `crates/opts-script-lang/src/check/ty.rs` (`accepts`): a `float` slot accepts only `float`.
- Error message suggests the float literal (`write 2.0`).
- Fixture `tests/fixtures/good/vehicle_limit.script:8` becomes `-(1.5 - 2.0) * 3.0 / 4.0`; `check_fixtures.rs:54` keeps its name and expectation.
- New test: `2` where `float` is required is an error.
- `docs/src/scripting/checker.md` lines 49-50 are changed in the same commit as the code, not before.

**2. Host surface for vehicle and person (OPTS-246 item 2).** Order:
1. Fields per kind, now, names unchanged, no field added. Vehicle: `speed` (kmh, read), `throttle` (float, write, a declared output only), `board_next(m, s, EUR)`. Person: `position`, `walk_toward`. World: `nearest`, `step`, `dt`, `name`, `lit`.
2. Typed handle for `nearest` and `position` (216 #2): after OPTS-223, because the manifest says what a handle refers to.
3. Call convention for host calls (argument order from the VM stack): OPTS-222.
4. The catalogue is generated from the manifest, not written by hand: OPTS-223.

Stays placeholder (`Unknown` or no unit) until OPTS-223 supplies it; the repository does not state these:
- `throttle`: unit and range (no unit in the catalogue; OPTS-223 manifest).
- `position`: type (`Unknown` in `check/catalogue.rs`; OPTS-223).
- `walk_toward`: type of the first parameter (`Unknown`; OPTS-223).
- `nearest`: return type (`Unknown`; OPTS-223).

No game field was invented.

**3. Allocator (OPTS-246 item 3).** Not in this ticket; see OPTS-240 and [0075](../../../decisions/0075-counting-allocator-via-stats-alloc.md).

**4. Chrono overlays (OPTS-246 item 4).** Not in this ticket; see OPTS-243.
