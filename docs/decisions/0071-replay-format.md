# 0071: Replay format for saved sessions and traffic runs

- **Status:** accepted 2027-01-02 by the decision agent under the owner's advance authorisation (option C, K = 64, full state, traffic step only); see [0096](0096-owner-decisions-2027-01-02-performance.md)
- **Date:** 2026-12-13
- **Decided by:** the decision agent, under the owner's advance authorisation of 2027-01-02. The owner decided on 2026-12-13 that a replay format is wanted now (ADR 0070, answer 5).
- **Scope:** OPTS-191; M-0184 (phase 20); [determinism-replays.md](../src/architecture/determinism-replays.md) §8 and §9. The first feature is the traffic step only (see "First scope").
- **Supersedes:** none

## Context

ADR 0070 is accepted (option A, 2026-12-13). Its rules bind the simulation steps: a fixed step (§1), a fixed reduction order (§2), seeded random numbers only (§3), the scalar `f64` reference (§4), and the bit-equality gate (§6). The page (§8) says that replays are not decided, and that "no feature may claim replay support" until a format exists. OPTS-191 asks for the format, a check against §6, and a decision record. This record answers those questions. It does not write replay code.

What the code does today, as read on 2026-12-13 (no build or test was run; line numbers are from the worktree at `64c0bbdd`):

**Traffic step.** `TrafficWorld::step(dt)` (`crates/opts-traffic/src/agent/step.rs:11`) runs in this order: `extend_plan` for each agent, `add_phantoms`, the lane-change pass, lookahead, signal gaps, `compute_accelerations`, `integrate_agents`, strategic and deadlock timeouts, the stuck check (which can despawn an agent and return early), `advance_lanes`, `update_axles`, and `remove_phantoms`.

**State that the step reads and writes.**

- The agent list. `Agent` (`crates/opts-traffic/src/agent.rs:68` to `:136`) has about 35 fields. The stepped ones include `lane`, `s`, `speed`, `accel`, `lateral`, `plan`, `route`, `stops`, `waiting_s`, `stuck_s`, `ignore_conflicts_until`, the lane-change timers (`lc_due`, `lc_cooldown_until`, `lc_next_check`, `resume_until`), `strategic` and `strategic_wait_s`, `external_accel` and `desired_accel`.
- World fields (`crates/opts-traffic/src/agent/world.rs:14` to `:40`): `time`, `clock_base`, `next_id`, `rng`, `events`, `obstacles`, `last_phantoms`, `stats`, `weather`, `signals`, `stuck_after_s`, `open_road_speed`, and `by_lane`. `by_lane` is a cache that the step rebuilds, so it is not state in the replay sense.
- The lane graph is built once and read during the step. `replace_graph` (`agent/world/replace.rs:10`) swaps it.

**Random numbers.** The traffic generator is SplitMix64 in `crates/opts-traffic-density/src/rng.rs`. Its state is one `u64`, and the seed sets it. The only draw in the traffic step that I found is `self.rng.below(total)` at `crates/opts-traffic/src/agent/routing.rs:90`, in `pick_next`, which is called from `extend_plan`. The doc comment on `TrafficWorld::new` says the seed also fixes "lane changes". I found no draw in the lane-change code (a search of `rng` in `opts-traffic/src` found only that one line). That doc comment and the code disagree, and the replay design should not rely on either until the owner confirms which is meant.

**Inputs from outside the step.** These public setters change state between steps and so must be in any input log:

| Call | Where |
| :--- | :--- |
| `spawn` | `agent/world/spawn.rs:8` |
| `despawn` | `agent/world/access.rs:43` |
| `set_external_accel` | `agent/world/access.rs:32` |
| `set_stuck_after` | `agent/world/access.rs:26` |
| `set_obstacles` | `obstacles.rs:44` |
| `set_route`, `push_stop` | `agent/stops.rs:78`, `:92` |
| `set_clock` | `agent/world/clock.rs:8` |
| `set_signals` | `agent/world/clock.rs:19` |
| `set_weather` | `agent/world/weather.rs:9` |
| `set_open_road_speed` | `agent/world/speed.rs:7` |
| `replace_graph` | `agent/world/replace.rs:10` |

In the game, the lane graph comes from map content that is read at run time. This record did not trace that path. A replay of a real session therefore depends on the map content as well as the seed and the inputs.

**The §6 hash.** `crates/opts-traffic/tests/determinism_baseline.rs` feeds six fields per agent into FNV-1a: `id`, `lane`, `s`, `speed`, `accel` and `lateral`. It computes one hash at the end of the run. Three points follow:

1. The hash does not cover the other agent fields above, the world time, the clock, the RNG state, the obstacles, the weather, or the signal state. Two runs can differ in hidden state and still hash the same at a given step, and a difference can show up only later.
2. The hash is computed only once, at the end, so the baseline cannot say which step first diverged.
3. The hash function lives in a test file. Replay code in the game cannot call it without moving it to a non-test module.

**Vehicle simulation.** `VehicleSimulation::step(&mut self, dt: f32)` (`crates/opts-sim/src/vehicle/step.rs:50`) is called from `vehicle_physics_step_system` in `FixedUpdate` (`crates/opts-bevy/src/vehicle_sim/sync.rs:17`). The simulation uses `f32` in its brake, fuel and wheel code (`brakes.rs:69`, `fuel.rs:156`, `wheels.rs:46`) and `f64` in the trailer (`trailer.rs:138`). No §6 test covers it (§9). Its input is sampled elsewhere: `vehicle_input_system` is in `Update` (`crates/opts-bevy/src/vehicle_sim/input.rs:20`) and reads the frame delta. The pedal values therefore reach the fixed step through the controller between frames, so the input that a fixed step sees is not the same as the key state at a given frame. I did not read the whole input path, so this point needs checking before a vehicle log is designed.

**Threads.** `crates/opts-traffic/src` has no rayon use (a search found none). The traffic step therefore runs on one worker today.

**Non-test randomness.** A search of non-test code in `crates` for `rand::`, `thread_rng`, `from_entropy` and `rand::random` found nothing, which agrees with §3 of the page. The passenger simulation has its own generator (`crates/opts-sim-passenger-model/src/rng.rs`); I did not examine its draws.

**A conflict to resolve.** The baseline's `GOLDEN` comment says that "every change must keep it". ADR 0070 item 2 allows an output change that the owner accepts, and records it in the page and the change. The versioning section below needs one rule for both.

## Options

### A. Input log only

The file records a header and then the inputs of each step.

- **Header:** format version, step version (see Versioning), build id (the commit), seed, step `dt`, a reference to the lane graph (a content hash of its source), the initial state (the spawns and setters applied before step 0), and the step count.
- **Body:** for each step index, the external calls in their order, with their arguments.
- **Check:** rerun the log and compare the §6 hash at the end.
- **Size:** small; the input is per call, not per agent per step.
- **Weakness:** the check sees only the hash. A divergence in hidden state shows up at the end or not at all, and nothing localises it. Seeking to a step costs a rerun from step 0.

### B. Per-step state snapshot

The file stores the full state after every step (or every step of a chosen set).

- **Check:** from snapshot `k`, run one step and compare with snapshot `k+1`.
- **Size:** large. As an estimate, not measured: at 200 agents and 64 Hz, ten minutes of simulated time is 38,400 steps, which is 7.7 million agent records. At an assumed 300 bytes each, that is about 2.3 GB before compression.
- **Weakness:** the file is tied to the struct layout of the agent, so every field change is a file-format change. It also says nothing about how the state was produced, so it does not check determinism unless each step is rerun.
- **Not recommended** as the main format.

### C. Hybrid: input log with keyframes (recommended)

The file is the input log of option A, with a full-state keyframe every `K` steps. A keyframe stores the full state and the §6 hash of the agent list.

- **Replay:** start from the nearest keyframe for seek, or from step 0. Rerun the log and compare each keyframe with the recomputed state.
- **Check:** the first keyframe that differs shows where the run diverged, within `K` steps.
- **Size:** one keyframe per `K` steps. With `K = 64` (one second of simulated time at 64 Hz), the keyframe cost is 1/64 of option B. The size is an estimate and needs measuring before acceptance.
- **Strength:** the input log is the source of truth (page §3 and §8: state is a function of steps and inputs). The keyframes are derived data, so they can be checked and rebuilt.

## Recommendation (proposed): option C

1. **Input log is the truth.** Page §1 says state is a function of the fixed steps and the inputs. A log of inputs and the seed records exactly that. Option B records the output and not the cause, so it cannot tell a rerun from a copy.
2. **Keyframes make the check local.** A keyframe every second shows the step where a run first diverged, at a fraction of the size of option B.
3. **The keyframe check is wider than the §6 hash.** Keyframes store the full state, and their check compares it. The §6 hash is still written and checked, so that the gate of ADR 0070 item 5 does not change. The owner must decide whether the §6 hash itself is widened (see the decision list).

## The check against §6

**What is compared.** At each keyframe and at the end of the run, the replay compares the recomputed state with the stored state and their §6 hashes. Equality is exact. No tolerance is used (page §4 and §6).

**Which fields.** The §6 hash feeds six fields. The keyframe format should store and compare every step-relevant field listed in the Context, including the agent planning and timer fields, the world time and clock, the RNG state, the obstacles, the weather and the signal state. The field list is part of the hash specification, and its version is in the header.

**Where.** The current machine, as ADR 0070 answer 4 says. The page's §7 says bit equality holds for the same build on the same machine. A log records the build id. A log recorded on another machine or build is reported as "not verifiable here", not as a pass or a fail.

**Worker counts.** The traffic step is single-threaded today (no rayon in `opts-traffic/src`), so the only count to test now is one worker. When N2 (OPTS-166) lands, the replay check runs at 1, 2, 4 and 8 workers, and every count must give the same keyframe hashes (page §6). The same applies to the scalar and SIMD paths when C5 (OPTS-178) lands.

**Pass rule.** A replay passes when every keyframe and the final hash are equal to the recorded ones. A missing keyframe or a step-count mismatch is a failure.

**Where the check runs.** As a test in the workspace test gate (`cargo test --workspace --all-features --no-fail-fast`). The test code is a separate change and is not part of this record.

## Versioning

A file has two version numbers.

- **Format version:** the layout of the file. A reader refuses a version it does not know.
- **Step version:** an integer that identifies the output rules of the step and the field list of the state hash. It is set to the current value in each log header.

**When an output change is accepted** (ADR 0070 item 2), the same change must:

1. increase the step version;
2. update the pinned `GOLDEN` in `determinism_baseline.rs` and the page §6, with the owner's or the reviewer's sign-off recorded in the commit body;
3. list in the commit body which recorded logs become "not verifiable under this build".

**Old logs.** A log with a step version other than the one in the running build is reported as "not verifiable under this build". It is never reported as a pass or a fail. An old log can be verified again by building the commit it names in its header (its build id). The log files are kept with their headers, and no expected hash is kept outside them.

**Hash changes.** A change to the hash field list is a step-version change too, because it changes what a keyframe means.

## First scope

**Recommended: the traffic step only.** Reasons:

- the baseline test already covers it (page §6), and the test has a pinned golden;
- its state is in one crate, and its only random draw is in one place (`routing.rs:90`);
- it has no rayon use and no frame-rate input (its inputs are the setter calls listed above).

**Vehicle simulation** (page §9) needs, before any vehicle log can be designed:

1. a bit-equality test for `VehicleSimulation::step`, which does not exist;
2. a decision on the `f32` path (page §4 requires `f64` for the traffic crate, and the vehicle step is `f32`; ADR 0070 item 4 would apply to any reordered path in it);
3. per-fixed-step input capture, because the input system runs in `Update` and reads the frame delta (see Context);
4. the articulation and passenger code, whose randomness and state were not examined here, and the open question Q-ART-10 (cross-platform identity, not claimed).

**Saved sessions** (the title of OPTS-191) are not in the first scope. A session holds vehicle, passenger and traffic state together. A replay of a session can be claimed only when all of its parts pass. A traffic replay is a traffic run, not a session replay, and the feature text must say so.

## Consequences

- If accepted: page §8 points to this record; no feature may claim replay support until the format is implemented and its check passes (OPTS-191 acceptance).
- The §6 hash moves from the test file to a non-test module, with its field list in code. This is a code change for the implementation milestone, not this record.
- The step version constant is added with the implementation.
- The conflict between the `GOLDEN` comment and ADR 0070 item 2 needs one rule, which the owner picks (question 4).
- Until the decision is accepted, no code and no page claims replay support.

## What the owner or reviewer must decide

1. **Option:** A, B or C. The recommendation is C.
2. **Keyframes:** the interval `K` (proposed 64 steps) and whether keyframes store the full state (recommended) or only the §6 hash.
3. **Hash coverage:** whether the §6 gate stays the six-field hash (the check then relies on the keyframes for hidden state), or is widened to the full step-relevant state. Widening changes the gate that ADR 0070 item 5 names.
4. **Versioning:** whether the step version is bumped by every output change under ADR 0070 item 2, and whether old logs must stay verifiable (by building the commit in their header) or may be dropped when a version changes.
5. **First scope:** traffic only (recommended), or vehicle simulation as well after the §9 tests. Also whether a "saved session" replay is in scope now or later.
6. **Map content:** how the log records the lane graph (a content hash of the map files, as proposed) and what happens when the map content changes.
7. **Randomness:** which of the two statements is right for the seed: "route branches only" (the code) or "route branches and lane changes" (the doc comment on `TrafficWorld::new`).
8. **Sign-off:** whether the owner or a delegated reviewer accepts this record (ADR 0070 answer 6 gives rule changes to a reviewer).

## Could not verify

- No build, test or replay was run. This is a documentation change. The record's claims are from reading the code.
- The lane graph source in the game (map content path) was not traced.
- The vehicle input path in `Update` was read only at its start, not in full.
- The passenger and articulation code were not examined for random draws or state.
- The size estimates for option B and the keyframe cost of option C are estimates, not measurements.
- The absence of rayon in `opts-traffic/src` and of unseeded randomness in non-test code comes from text search, not from a call-graph check.
