# 0070: Determinism rules for order and float paths

- **Status:** accepted (option A, 2026-12-13)
- **Date:** 2026-12-13
- **Decided by:** the owner, 2026-12-13 (answers recorded below)
- **Scope:** M-0184 (determinism rules), and the order-changing and float-changing work it gates: N2 (OPTS-166, snapshot-then-commit traffic phases), C5 (OPTS-178, `opts-simd-math`); the test `crates/opts-traffic/tests/determinism_baseline.rs`
- **Supersedes:** none

## Context

The performance audit (`docs/dev/audits/perf-paradigms-2026-12-11.md`, §8) found that OPTS had no written rule for what "deterministic" means. Changes that alter the order of work or the float path (N2, C5) could not be judged against anything. The owner decided on 2026-12-11 (Q9, OPTS-188) that the rules page is written first, as a prerequisite for N2 and C5.

The rules themselves are already written in [determinism-replays.md](../src/architecture/determinism-replays.md) (rules written 2026-12-12). They cover:

1. fixed step (64 Hz default, clamped to 20 to 1000 Hz, simulation in `FixedUpdate`);
2. fixed partition and reduction order, with the same bits for every worker count;
3. seeded random numbers only, with no unseeded source in non-test code;
4. `f64` simulation maths and a scalar path as the reference for any reordered or SIMD path;
5. the rayon rule: rayon may run outside the simulation (catalogue scan and import) and may run inside a step only when section 2 holds and the test passes with that worker count;
6. the bit-equality test: an FNV-1a 64-bit hash of the sorted agent state, compared across runs and worker counts, with no tolerance;
7. the platform assumption: bit equality is required for the same build on the same machine, and cross-platform identity is not claimed (open question Q-ART-10 in [articulation-physics.md](../src/architecture/articulation-physics.md));
8. replays and saved sessions: not decided, and no feature may claim replay support until a format exists;
9. known gaps: the baseline covers the traffic step only.

This decision does not repeat those rules. It records whether they are accepted as binding, and what they bind.

## Options

### A. Accept the page as the binding rule set (recommended)

The rules in `determinism-replays.md` sections 1 to 7 become the project rule for any simulation step. A change that breaks one of them is a defect unless the owner accepts it in writing, and the page is updated in the same change. N2 and C5 must pass the test in section 6 before they merge. The baseline test (one worker against itself) is accepted as the starting gate.

- **Effect:** N2 and C5 have a written bar. Their merge conditions (1, 2, 4 and 8 workers; scalar and SIMD paths) are the ones section 6 lists.
- **Risk:** the rules bind code that is not yet covered by the test (vehicle simulation and articulation, section 9). Until those tests exist, the rules bind by statement, not by check.

### B. The page only; no ADR acceptance

The page stays as the rule set, but no ADR accepts it. M-0184 accepts that route: "ADR 0070 (determinism rules) is accepted, or the owner records why the rules are a page only." The page is then the decision, and this file records only that it was not made into an ADR.

- **Effect:** the same rules apply, with less formal weight. A later change to a rule needs a page edit and an owner note, not a new decision record.
- **Risk:** a page can be edited without the owner noticing; the decision record is the place where the owner's sign-off is visible.

### C. Narrow scope: traffic only

The rules bind `opts-traffic` only (the crate the baseline test covers). Vehicle simulation and the other fixed-step systems keep no rule until their own tests exist. Sections 1 to 6 of the page are read as traffic rules.

- **Effect:** the rules can be enforced now, with the test that exists.
- **Risk:** other fixed-step code (for example `vehicle_physics_step_system` in `crates/opts-bevy/src/vehicle_sim/plugin.rs`) is then outside any rule, and a later order-changing change there has no written bar.

### Not chosen: rules that bind the whole workspace now

Binding every crate at once would make section 1 (fixed step) and section 3 (seeded random numbers) into checks on crates that have no test for them yet. That is more than the milestone asks for, so it is not recommended here.

## Decision (proposed)

If the owner accepts this ADR, the following becomes the rule:

1. The rules in [determinism-replays.md](../src/architecture/determinism-replays.md), sections 1 to 7, are the project rules for any code that advances simulation state.
2. A change that alters simulation output, changes the order of a decision-relevant iteration, or changes the float path must pass the bit-equality test in section 6 before it merges. An accepted change to output is recorded in the page and in the change that makes it.
3. Rayon may run inside a simulation step only when section 2 holds and the test passes with that worker count (section 5).
4. A SIMD or reordered float path must match the scalar reference bit for bit (section 4). A tolerance is not a substitute.
5. The baseline test `crates/opts-traffic/tests/determinism_baseline.rs` is the acceptance gate for the traffic step as it is today. Its scope is the traffic step only; extending it is a separate change.

The owner's choice between options A, B and C sets the scope in item 1 and the binding in item 2.

## Consequences

- N2 (OPTS-166) and C5 (OPTS-178) cannot merge until their test coverage in section 6 exists. This is the intended effect.
- M-0184's acceptance criterion "ADR 0070 accepted, or the owner records why the rules are a page only" is met by the owner's choice of A or B. Option C leaves that criterion open until the owner says so.
- No simulation output changes in this decision or in M-0184 (docs and test only).
- The page and this ADR must be kept in step: a rule change in one is a change in the other.

## What the owner must decide

1. **Which option:** A (accept the page as binding; recommended), B (the page only, no ADR acceptance), or C (traffic only). Or a combination, for example A for the traffic step and B for the rest.
2. **Scope of the binding:** whether the rules bind all crates that advance simulation state (for example `opts-bevy` vehicle simulation), or only `opts-traffic` until each other crate has its own test. The page's section 9 lists the gaps.
3. **Is the golden-hash test the acceptance gate:** whether the bit-equality test in section 6 (the FNV-1a state hash of `determinism_baseline.rs`) is the gate for N2 and C5, or whether a different check is wanted. The page requires 1, 2, 4 and 8 workers and the scalar and SIMD paths; the owner confirms this list.
4. **Worker counts:** confirm that 1, 2, 4 and 8 workers are the required set, and on which machine the checks run (section 7 says the same machine).
5. **Replays:** whether a replay format is wanted now (which would need its own decision and a check against section 6), or whether no feature may claim replay support until one exists, as the page says.
6. **Who signs off a rule change:** the owner, as the page's opening paragraph requires, or a delegated reviewer.

## Owner decisions (2026-12-13)

1. **Option A:** the rules in the page, sections 1 to 7, are binding.
2. **Scope:** all crates that advance simulation state.
3. **Gate:** yes, the golden-hash test is the acceptance gate for N2 and C5; the 1, 2, 4 and 8 worker and scalar and SIMD lists are confirmed.
4. **Machine:** the current machine runs the checks. No dedicated worker machine is set up.
5. **Replays:** a replay format is wanted now. It is not designed yet, so it needs its own decision record and a check against section 6 before any feature may claim replay support. Until then no feature claims replay support.
6. **Rule changes:** signed off by a delegated reviewer agent, not by the owner for each change.

## Links

- Page: [determinism-replays.md](../src/architecture/determinism-replays.md)
- Baseline test: `crates/opts-traffic/tests/determinism_baseline.rs`
- Milestone: [M-0184](../src/roadmap/phase-20/M-0184.md); phase: [phase 20 README](../src/roadmap/phase-20/README.md)
- Issue: [OPTS-188](../planning/issues/tasks/OPTS-188-perf-q9-determinism-page.md); audit: `docs/dev/audits/perf-paradigms-2026-12-11.md` §8
