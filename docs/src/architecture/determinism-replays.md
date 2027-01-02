# Determinism & Replays

| Metadata | Value |
| :--- | :--- |
| **Status** | 📝 Rules written 2026-12-12 (M-0184, OPTS-188); replay format not yet decided |
| **Last Updated** | 2026-12-12 |
| **Test** | `crates/opts-traffic/tests/determinism_baseline.rs` (baseline: one worker against itself) |

This page states what "deterministic" means for OPTS, which code must meet it, and how order-changing
and float-changing work (N2, C5) is judged against it. A change to simulation output that breaks a
rule below is a defect, unless the owner accepts the change in writing and this page is updated in the
same change.

## 1. Fixed step

* The simulation advances in fixed steps. The default is 64 Hz (`--physics-hz`, default `64.0` in
  `crates/opts-cli/src/args/defaults.rs:24`). The game clamps the value to 20 to 1000 Hz
  (`crates/opts-game/src/app.rs:88`, `Time::<Fixed>::from_hz`).
* Simulation systems run in `FixedUpdate`, for example `vehicle_physics_step_system`
  (`crates/opts-bevy/src/vehicle_sim/plugin.rs:20`).
* Simulation state is a function of the fixed steps and the inputs only. It must not depend on the
  frame rate or on wall-clock time.
* Rendering may depend on the frame rate, for example to interpolate between two fixed steps for
  display. Such values must not feed back into the simulation state.

## 2. Fixed partition and reduction order

* Iteration that decides a result runs in a fixed order. Agents on a lane are sorted by position
  and then by id (`agents_by_lane` in `crates/opts-traffic/src/agent/gaps.rs:86` to `:99`, compared with
  `total_cmp` and then the id), so ties never depend on insertion or hash order.
* A `HashMap` may be used for lookups. It must not be iterated in a way that changes a result. The
  traffic crate currently follows this (its `HashMap` values are read by key or sorted before use).
* Spawn order is fixed for a fixed input. Any spawn budget (M-0186) keeps the order of
  `opts-stream-budget/src/order.rs`, and a visible delay is accepted only as a delay, not a reorder
  (owner decision Q2, OPTS-181).
* A parallel reduction must produce the same bits for every worker count. The partition is fixed by
  the data (not by the number of workers), and partial results are merged in a fixed index order.

## 3. Random numbers

* Every random choice comes from a generator with a fixed seed set at construction. The traffic world
  takes its seed in `TrafficWorld::new(graph, seed)` (`crates/opts-traffic/src/agent/world.rs:54`).
* Non-test code must not draw from an unseeded source (`thread_rng`, `from_entropy`, `rand::random`,
  `OsRng`, `from_os_rng`). A search of the workspace at this page's date found none.
* The traffic world owns one generator, seeded at construction. Adding an agent changes the sequence
  of later draws, so a change to the number of draws is a change to the output and must pass the test
  in section 6. Separate generators per vehicle or per system are not in place; a change that adds
  them needs its own test.

## 4. Float paths and the scalar reference

* All simulation maths is `f64` in the traffic crate. Rust does not contract `a * b + c` into a fused
  multiply-add unless `mul_add` is written, so the scalar code is the reference.
* A SIMD or otherwise reordered path (C5, `opts-simd-math`) must reproduce the scalar path bit for
  bit for simulation state. If it cannot, the change is a float-rule change: it needs owner approval
  and an update to this section first (ADR 0070 or its replacement records it).
* Bit equality is checked by the test in section 6, not by a tolerance.

## 5. Rayon

* Rayon is used outside the simulation: the catalogue scan and import in `opts-catalogue`
  (`crates/opts-catalogue/src/scan.rs`, `extract.rs`, `extract/files.rs`, `extract/maps.rs`,
  `extract/vehicle/detect.rs`). Parallel work there may run in any order, because its output is
  collected and sorted before it is used.
* Rayon must not run inside a `FixedUpdate` system or inside `TrafficWorld::step` unless the
  reduction satisfies section 2 (fixed partition, fixed merge order, same bits for every worker count)
  and the test in section 6 passes with that worker count. N2 (snapshot-then-commit traffic phases,
  OPTS-166) is the first change allowed to do this, and only after the test covers it.

## 6. The bit-equality test

**State hash.** Walk the agents sorted by id. For each agent feed the bit patterns of `id`, `lane`,
`s`, `speed`, `accel` and `lateral` into an FNV-1a 64-bit hash (`f64::to_bits`). Two runs are equal when
their hashes are equal after the same number of steps.

**Baseline (this milestone).** `crates/opts-traffic/tests/determinism_baseline.rs` builds a fixed
synthetic network and agent placement, runs a fixed number of steps at 64 Hz twice with the same seed,
and asserts that the hashes match. It also asserts that the hash changes when the scenario changes
(so the test cannot pass trivially).

**Required before N2 or C5 merges:**

* the same hash for 1, 2, 4 and 8 workers (N2);
* the same hash for the scalar path and the SIMD path (C5);
* the same hash on each supported build of the game, under the same machine (section 7).

## 7. Platform assumption

Bit equality is required for the same build on the same machine. Bit identity across platforms is not
claimed; the question is open (see [Articulation Physics](articulation-physics.md) Q-ART-10).

## 8. Replays and saved sessions

The format is decided in [decision 0071](../../decisions/0071-replay-format.md), accepted 2027-01-02
([decision 0096](../../decisions/0096-owner-decisions-2027-01-02-performance.md)): an input log with
full-state keyframes every 64 steps, for the traffic step only. No replay code exists yet. No feature
may claim replay support until the format is implemented and its check against section 6 passes.
Decision 0096 also proposes a wider state hash for that check; section 6 still describes the current one.

## 9. Known gaps

* The baseline test covers the traffic step only. Vehicle simulation and articulation are not covered
  by it and need their own bit-equality tests before any change to them.
* The vehicle-script claims in [vehicle-scripts-route.md](vehicle-scripts-route.md) are intentions
  until the code meets this page.

## 10. Related

* [Articulation Physics](articulation-physics.md) lists known places where the code does not yet meet
  the rules.
* OPTS-188 (decision Q9), M-0184, OPTS-166 (N2), OPTS-178 (C5), audit `docs/dev/audits/perf-paradigms-2026-12-11.md` §8.
